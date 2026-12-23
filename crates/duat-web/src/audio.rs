//! Plays the synthesised sounds with the Web Audio API.

use std::collections::HashMap;
use std::collections::VecDeque;

use duat_audio::{BARS, SAMPLE_RATE, Sfx, Stem, StemRenderer, bar_samples, chamber};
use duat_core::content::weapons::WeaponId;
use duat_core::rng::Rng;
use duat_core::world::{BurstKind, Event, HitKind, Loot, World};
use glam::Vec2;
use wasm_bindgen::JsValue;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, ConvolverNode, GainNode,
};

use crate::save::Settings;

/// Where the player is, which decides the layers of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Menu,
    Market,
    Combat,
    Boss,
    Silence,
}

/// Gains of drone, oud, frame drum, drums and ney.
const fn mix(place: Place) -> [f32; 5] {
    match place {
        Place::Menu => [0.80, 0.55, 0.0, 0.0, 0.0],
        Place::Market => [0.55, 0.85, 0.50, 0.0, 0.0],
        Place::Combat => [0.45, 0.45, 0.70, 0.80, 0.0],
        Place::Boss => [0.50, 0.30, 0.75, 1.0, 0.75],
        Place::Silence => [0.35, 0.0, 0.0, 0.0, 0.0],
    }
}

/// A sound may not start again before this many seconds.
const fn rest_of(sound: Sfx) -> f64 {
    match sound {
        Sfx::Hit => 0.045,
        Sfx::Gold | Sfx::FoeDies | Sfx::HitHeavy | Sfx::Critical => 0.05,
        Sfx::Warn | Sfx::FoeShot => 0.12,
        _ => 0.03,
    }
}

struct Music {
    buffer: AudioBuffer,
    renderer: StemRenderer,
    bar: usize,
    gain: GainNode,
}

pub struct Speaker {
    context: AudioContext,
    master: GainNode,
    music: GainNode,
    effects: GainNode,
    echo: ConvolverNode,
    sounds: HashMap<Sfx, AudioBuffer>,
    /// Effects that still have to be rendered.
    waiting: VecDeque<Sfx>,
    stems: Vec<Music>,
    playing: bool,
    last: HashMap<Sfx, f64>,
    rng: Rng,
    place: Place,
    /// Gold picked up in quick succession climbs in pitch.
    ladder: (f64, u32),
}

impl Speaker {
    pub fn new() -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let master = context.create_gain()?;
        let limiter = context.create_dynamics_compressor()?;
        limiter.threshold().set_value(-10.0);
        limiter.ratio().set_value(8.0);
        limiter.attack().set_value(0.003);
        limiter.release().set_value(0.18);
        master.connect_with_audio_node(&limiter)?;
        limiter.connect_with_audio_node(&context.destination())?;
        let music = context.create_gain()?;
        let effects = context.create_gain()?;
        music.connect_with_audio_node(&master)?;
        effects.connect_with_audio_node(&master)?;

        // Everything rings a little in the same stone chamber.
        let echo = context.create_convolver()?;
        let wet = context.create_gain()?;
        wet.gain().set_value(0.22);
        // A convolver only takes a buffer at the rate of its context.
        let rate = context.sample_rate();
        let room = chamber().map(|side| resample(&side, rate / SAMPLE_RATE as f32));
        let buffer = context.create_buffer(2, room[0].len() as u32, rate)?;
        for (channel, samples) in room.iter().enumerate() {
            buffer.copy_to_channel(samples, channel as i32)?;
        }
        echo.set_buffer(Some(&buffer));
        echo.connect_with_audio_node(&wet)?;
        wet.connect_with_audio_node(&master)?;
        music.connect_with_audio_node(&echo)?;

        let length = (bar_samples() * BARS) as u32;
        let mut stems = Vec::new();
        for stem in Stem::ALL {
            let gain = context.create_gain()?;
            gain.gain().set_value(0.0);
            gain.connect_with_audio_node(&music)?;
            stems.push(Music {
                buffer: context.create_buffer(1, length, SAMPLE_RATE as f32)?,
                renderer: StemRenderer::new(stem),
                bar: 0,
                gain,
            });
        }
        Ok(Self {
            context,
            master,
            music,
            effects,
            echo,
            sounds: HashMap::new(),
            waiting: Sfx::ALL.iter().copied().collect(),
            stems,
            playing: false,
            last: HashMap::new(),
            rng: Rng::new(0xA0D10),
            place: Place::Menu,
            ladder: (0.0, 0),
        })
    }

    /// Browsers start audio only after the player touched the page.
    pub fn wake(&self) {
        if self.context.state() == AudioContextState::Suspended {
            let _ = self.context.resume();
        }
    }

    pub fn sleep(&self) {
        let _ = self.context.suspend();
    }

    pub fn tune(&self, settings: &Settings) {
        let now = self.context.current_time();
        let set = |node: &GainNode, value: f32| {
            let _ = node.gain().set_target_at_time(value, now, 0.03);
        };
        set(&self.master, if settings.muted { 0.0 } else { 0.9 });
        set(&self.music, settings.music * settings.music * 0.8);
        set(&self.effects, settings.effects * settings.effects);
    }

    /// Renders one more piece of sound. Call once a frame until it is done.
    pub fn work(&mut self) -> Result<(), JsValue> {
        if let Some(sound) = self.waiting.pop_front() {
            self.render(sound)?;
            return Ok(());
        }
        if self.playing {
            return Ok(());
        }
        // The layer that has the fewest bars is next, so all finish together.
        let Some(next) = self.stems.iter_mut().min_by_key(|stem| stem.bar) else { return Ok(()) };
        if let Some(samples) = next.renderer.next_bar() {
            let start = (next.bar * bar_samples()) as u32;
            next.buffer.copy_to_channel_with_start_in_channel(&samples, 0, start)?;
            next.bar += 1;
            return Ok(());
        }
        self.start_music()
    }

    fn render(&mut self, sound: Sfx) -> Result<AudioBuffer, JsValue> {
        let samples = sound.render();
        let buffer = self.context.create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32)?;
        buffer.copy_to_channel(&samples, 0)?;
        self.sounds.insert(sound, buffer.clone());
        Ok(buffer)
    }

    fn start_music(&mut self) -> Result<(), JsValue> {
        self.playing = true;
        let start = self.context.current_time() + 0.1;
        for stem in &self.stems {
            let source = self.source(&stem.buffer)?;
            source.set_loop(true);
            source.connect_with_audio_node(&stem.gain)?;
            source.start_with_when(start)?;
        }
        self.blend(1.5);
        Ok(())
    }

    fn source(&self, buffer: &AudioBuffer) -> Result<AudioBufferSourceNode, JsValue> {
        let source = self.context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        Ok(source)
    }

    pub fn go(&mut self, place: Place) {
        if self.place != place {
            self.place = place;
            self.blend(0.7);
        }
    }

    fn blend(&self, seconds: f64) {
        let now = self.context.current_time();
        for (stem, gain) in self.stems.iter().zip(mix(self.place)) {
            let _ = stem.gain.gain().set_target_at_time(gain, now, seconds);
        }
    }

    pub fn play(&mut self, sound: Sfx) {
        self.play_at(sound, 1.0, 1.0, 0.0);
    }

    /// `pan` runs from -1 on the left to 1 on the right.
    fn play_at(&mut self, sound: Sfx, volume: f32, pitch: f32, pan: f32) {
        let now = self.context.current_time();
        if self.context.state() != AudioContextState::Running
            || self.last.get(&sound).is_some_and(|last| now - last < rest_of(sound))
        {
            return;
        }
        self.last.insert(sound, now);
        // A missing sound is only a missing sound.
        let _ = self.start(sound, volume, pitch, pan);
    }

    fn start(&mut self, sound: Sfx, volume: f32, pitch: f32, pan: f32) -> Result<(), JsValue> {
        let buffer = match self.sounds.get(&sound) {
            Some(buffer) => buffer.clone(),
            None => self.render(sound)?,
        };
        let source = self.source(&buffer)?;
        source.playback_rate().set_value(pitch * self.rng.range(0.94, 1.06));
        let gain = self.context.create_gain()?;
        gain.gain().set_value(volume);
        let panner = self.context.create_stereo_panner()?;
        panner.pan().set_value(pan.clamp(-0.7, 0.7));
        source.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&panner)?;
        panner.connect_with_audio_node(&self.effects)?;
        if volume > 0.6 {
            panner.connect_with_audio_node(&self.echo)?;
        }
        source.start()
    }

    /// Plays the events of one step.
    pub fn absorb(&mut self, world: &World) {
        let ear = world.player.pos;
        for event in &world.events {
            let Some((sound, volume, at)) = self.sound_of(event) else { continue };
            let away = at.map_or(Vec2::ZERO, |at| at - ear);
            let near = (1.0 - away.length() / 900.0).clamp(0.15, 1.0);
            self.play_at(sound, volume * near, 1.0, away.x / 600.0);
        }
    }

    fn sound_of(&mut self, event: &Event) -> Option<(Sfx, f32, Option<Vec2>)> {
        Some(match *event {
            Event::Fired { weapon, at, .. } => (weapon_sound(weapon)?, 0.34, Some(at)),
            Event::Pulse { .. } | Event::Arc { .. } | Event::Ray { .. } => return None,
            Event::Struck { at, kind, amount } => match kind {
                HitKind::Critical => (Sfx::Critical, 0.42, Some(at)),
                HitKind::Blow if amount > 40.0 => (Sfx::HitHeavy, 0.34, Some(at)),
                HitKind::Blow => (Sfx::Hit, 0.30, Some(at)),
                HitKind::Fire | HitKind::Poison => return None,
            },
            Event::Slain { at, gilded: true, .. } => (Sfx::GildedDies, 0.8, Some(at)),
            Event::Slain { at, radius, .. } if radius > 24.0 => (Sfx::FoeDiesBig, 0.6, Some(at)),
            Event::Slain { at, .. } => (Sfx::FoeDies, 0.40, Some(at)),
            Event::Crumbled { .. } => return None,
            Event::Burst { kind, at, .. } => (burst_sound(kind), 0.62, Some(at)),
            Event::FoeShot { at, .. } => (Sfx::FoeShot, 0.40, Some(at)),
            Event::Warned { at, .. } => (Sfx::Warn, 0.30, Some(at)),
            Event::Hurt { .. } => (Sfx::Hurt, 0.95, None),
            Event::Dodged => (Sfx::Dodge, 0.6, None),
            Event::Blocked => (Sfx::Block, 0.8, None),
            Event::Rewrapped { .. } => (Sfx::Rewrap, 0.85, None),
            Event::Dashed { .. } => (Sfx::Dash, 0.7, None),
            Event::Risen => (Sfx::Risen, 1.0, None),
            Event::Fell => (Sfx::Fall, 1.0, None),
            Event::Picked { loot, .. } => match loot {
                Loot::Gold(value) => {
                    self.climb(if value > 1 { Sfx::GoldBig } else { Sfx::Gold });
                    return None;
                }
                Loot::Bread => (Sfx::Bread, 0.7, None),
                Loot::Chest => (Sfx::Chest, 0.9, None),
            },
            Event::BarqueComes => (Sfx::Barque, 0.75, None),
            Event::Eclipse => (Sfx::Eclipse, 0.95, None),
            Event::BossComes(_) => (Sfx::BossComes, 1.0, None),
            Event::BossRages(_) => (Sfx::BossRages, 1.0, None),
            Event::BossFalls { .. } => (Sfx::BossFalls, 1.0, None),
            Event::HourEnds => (Sfx::HourEnds, 0.9, None),
            Event::LessonStep => (Sfx::UiBuy, 0.5, None),
            Event::LessonDone => (Sfx::Upgrade, 0.8, None),
        })
    }

    fn climb(&mut self, sound: Sfx) {
        // Steps of the D Hijaz mode of the music.
        const STEPS: [f32; 8] = [0.0, 1.0, 4.0, 5.0, 7.0, 8.0, 10.0, 12.0];
        let now = self.context.current_time();
        let (last, step) = self.ladder;
        let step = if now - last < 0.7 { step + 1 } else { 0 };
        self.ladder = (now, step);
        let semitones = STEPS[(step / 2).min(7) as usize];
        self.play_at(sound, 0.36, 2.0_f32.powf(semitones / 12.0), 0.0);
    }
}

/// Stretches samples to another rate. Good enough for the noise of an echo.
fn resample(samples: &[f32], factor: f32) -> Vec<f32> {
    let at = |index: usize| samples.get(index).copied().unwrap_or(0.0);
    (0..(samples.len() as f32 * factor) as usize)
        .map(|index| {
            let place = index as f32 / factor;
            let (left, right) = (at(place as usize), at(place as usize + 1));
            left + (right - left) * place.fract()
        })
        .collect()
}

fn weapon_sound(weapon: WeaponId) -> Option<Sfx> {
    Some(match weapon {
        WeaponId::FalconBow | WeaponId::NileHarpoon => Sfx::Bow,
        WeaponId::HuntingStick | WeaponId::SenetSticks | WeaponId::IvoryDarts => Sfx::Throw,
        WeaponId::Khopesh => Sfx::Slash,
        WeaponId::LionessClaws => Sfx::Claw,
        WeaponId::NoonSpear | WeaponId::EmbalmersHook | WeaponId::SkyIronDagger => Sfx::Thrust,
        WeaponId::CrocodileJaws => Sfx::Bite,
        WeaponId::ReedPen => Sfx::Ink,
        WeaponId::BreathScroll => Sfx::Chant,
        WeaponId::Sistrum => Sfx::Rattle,
        WeaponId::GaleFan => Sfx::Gust,
        WeaponId::WedjatEye => Sfx::Beam,
        WeaponId::StormSceptre => Sfx::Spark,
        WeaponId::FloodVase => Sfx::Pour,
        WeaponId::RedBeer | WeaponId::CrackedCanopic => Sfx::Toss,
        WeaponId::EmberCenser => Sfx::Ember,
        // These act without a start.
        WeaponId::SunDisk | WeaponId::JackalWhistle | WeaponId::TempleCats => return None,
    })
}

fn burst_sound(kind: BurstKind) -> Sfx {
    match kind {
        BurstKind::Jar | BurstKind::Grave => Sfx::JarBreak,
        BurstKind::Beer | BurstKind::Poison => Sfx::Splash,
        BurstKind::Star => Sfx::Spark,
        BurstKind::Sand => Sfx::Gust,
        BurstKind::Slam => Sfx::Slam,
        BurstKind::Fire => Sfx::Fire,
        BurstKind::Emerge => Sfx::Emerge,
        BurstKind::Jaws => Sfx::Jaws,
    }
}
