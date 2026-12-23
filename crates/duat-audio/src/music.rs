//! The music: sixteen bars that loop, in five layers.
//!
//! The piece is written for this game. Its mode is Hijaz on D: D, E flat,
//! F sharp, G, A, B flat, C. The oud asks in the first four bars, answers in
//! the next four, climbs in the third group and comes home in the last.

use crate::synth::{Filter, Mix, Noise, RATE, air, glide, pitch, pluck, samples, sine, strike};

pub const BARS: usize = 16;

/// 100 beats per minute.
const BEAT: f32 = 0.6;

/// Bars that a note can ring into. The loop starts with their echo.
const TAIL: usize = 2;

pub fn bar_samples() -> usize {
    samples(BEAT * 4.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stem {
    /// A low pad that can play alone.
    Drone,
    /// The melody.
    Oud,
    /// Light hand percussion.
    Frame,
    /// Low drums for combat.
    Drums,
    /// A reed flute for bosses.
    Ney,
}

impl Stem {
    pub const ALL: [Self; 5] = [Self::Drone, Self::Oud, Self::Frame, Self::Drums, Self::Ney];
}

/// Renders one bar at a time, so that a game can spread the work over frames.
pub struct StemRenderer {
    stem: Stem,
    /// The next bar. Starts before zero to collect the echo of the last bars.
    bar: usize,
    ahead: Vec<f32>,
}

impl StemRenderer {
    pub fn new(stem: Stem) -> Self {
        let mut renderer = Self { stem, bar: 0, ahead: vec![0.0; bar_samples() * (TAIL + 1)] };
        for bar in BARS - TAIL..BARS {
            renderer.play(bar);
            renderer.shift();
        }
        renderer
    }

    /// The next bar of the loop, or none after the last one.
    pub fn next_bar(&mut self) -> Option<Vec<f32>> {
        if self.bar == BARS {
            return None;
        }
        self.play(self.bar);
        self.bar += 1;
        Some(self.shift())
    }

    /// Takes the finished bar and moves the rest forward.
    fn shift(&mut self) -> Vec<f32> {
        let rest = self.ahead.split_off(bar_samples());
        let mut done = std::mem::replace(&mut self.ahead, rest);
        self.ahead.resize(bar_samples() * (TAIL + 1), 0.0);
        let gain = match self.stem {
            Stem::Drone => 0.105,
            Stem::Oud => 0.34,
            Stem::Frame => 0.17,
            Stem::Drums => 0.33,
            Stem::Ney => 0.125,
        };
        for sample in &mut done {
            *sample *= gain;
        }
        done
    }

    fn add(&mut self, beat: f32, loudness: f32, part: &[f32]) {
        let start = samples(beat * BEAT);
        for (sample, add) in self.ahead[start..].iter_mut().zip(part) {
            *sample += add * loudness;
        }
    }

    fn play(&mut self, bar: usize) {
        match self.stem {
            Stem::Drone => self.play_drone(bar),
            Stem::Oud => self.play_oud(bar),
            Stem::Frame => self.play_frame(bar),
            Stem::Drums => self.play_drums(bar),
            Stem::Ney => self.play_ney(bar),
        }
    }

    fn play_drone(&mut self, bar: usize) {
        // Every tone and every wave of loudness fits the loop a whole number of
        // times, so the last sample leads into the first.
        let loop_seconds = BEAT * 4.0 * BARS as f32;
        let whole = |hertz: f32| (hertz * loop_seconds).round() / loop_seconds;
        let start = bar * bar_samples();
        let voices = [
            (73.42, 1.0, 1.0),
            (73.60, 0.8, 2.0),
            (110.0, 0.62, 3.0),
            (110.3, 0.5, 1.0),
            (146.83, 0.42, 2.0),
            (220.0, 0.15, 5.0),
        ];
        for (hertz, loudness, waves) in voices {
            let hertz = whole(hertz);
            // The phase at the start of the bar, in double precision.
            let turns = f64::from(hertz) * start as f64 / f64::from(RATE);
            let mut phase = turns.fract() as f32;
            let step = hertz / RATE;
            let wave_step = waves / (loop_seconds * RATE);
            let mut wave =
                (f64::from(waves) * start as f64 / f64::from(loop_seconds * RATE)).fract() as f32;
            for sample in &mut self.ahead[..bar_samples()] {
                let breath = 0.72 + 0.28 * sine(wave);
                let tone =
                    sine(phase) + 0.34 * breath * sine(phase * 2.0) + 0.13 * sine(phase * 3.0);
                *sample += tone * loudness * breath;
                phase = (phase + step).fract();
                wave = (wave + wave_step).fract();
            }
        }
    }

    fn play_oud(&mut self, bar: usize) {
        for (index, &(beat, note, touch)) in MELODY[bar].iter().enumerate() {
            let seed = (bar * 31 + index) as u32 + 7;
            let hertz = pitch(f32::from(note));
            // An oud has two strings for every note, never quite in tune.
            let first = pluck(1.9, hertz, 0.30 + 0.34 * touch, seed);
            let second = pluck(1.9, hertz * 1.0022, 0.30 + 0.30 * touch, seed + 100);
            self.add(beat, touch * 0.62, &first);
            self.add(beat + 0.015, touch * 0.48, &second);
        }
        let low = pluck(2.6, pitch(f32::from(ROOTS[bar])), 0.26, bar as u32 + 900);
        self.add(0.0, 0.62, &low);
        if bar % 2 == 1 {
            self.add(2.5, 0.34, &low);
        }
    }

    fn play_frame(&mut self, bar: usize) {
        // Fingers on the jingles, sixteen to the bar, louder on the beat.
        for step in 0..16_u32 {
            let beat = step as f32 / 4.0;
            let accent = [0.55, 0.16, 0.30, 0.20][step as usize % 4];
            let shake = air(0.055, 4300.0, 3600.0, 0.8, 0.05, 40 + step % 5);
            self.add(beat, accent, &shake);
        }
        // The maqsum rhythm: dum tak, tak dum, tak.
        for (beat, loudness) in [(0.5, 0.75), (1.5, 0.85), (3.0, 0.9)] {
            self.add(beat, loudness, &tak(61));
        }
        for beat in [0.0, 2.0] {
            self.add(beat, 0.62, &glide(0.22, 210.0, 118.0, 17.0));
        }
        if bar % 4 == 3 {
            for (index, beat) in [3.25, 3.5, 3.75].into_iter().enumerate() {
                self.add(beat, 0.4 + 0.18 * index as f32, &tak(70));
            }
        }
    }

    fn play_drums(&mut self, bar: usize) {
        let dum = Mix::default()
            .add(0.0, 1.0, &glide(0.42, 128.0, 52.0, 9.0))
            .add(0.0, 0.22, &air(0.03, 900.0, 500.0, 1.0, 0.02, 5))
            .done(1.0);
        for (beat, loudness) in [(0.0, 1.0), (0.75, 0.42), (2.0, 0.92), (2.75, 0.36)] {
            self.add(beat, loudness, &dum);
        }
        if bar % 2 == 1 {
            self.add(1.5, 0.62, &dum);
        }
        for (beat, loudness) in [(1.0, 0.42), (3.0, 0.5), (3.5, 0.24)] {
            self.add(beat, loudness, &tak(80));
        }
        // A run of blows leads into every group of four bars.
        if bar % 4 == 3 {
            for index in 0..4 {
                self.add(3.0 + index as f32 * 0.25, 0.4 + 0.15 * index as f32, &dum);
            }
        }
    }

    fn play_ney(&mut self, bar: usize) {
        for &(beat, note, beats) in BREATHS[bar] {
            let tone = ney(pitch(f32::from(note)), beats * BEAT + 0.12, bar as u32 + 300);
            self.add(beat, 1.0, &tone);
        }
    }
}

/// The dry stroke at the rim of a hand drum.
fn tak(seed: u32) -> Vec<f32> {
    Mix::default()
        .add(
            0.0,
            0.7,
            &strike(0.12, 410.0, &[(1.0, 1.0, 50.0), (1.9, 0.6, 62.0), (3.1, 0.3, 80.0)]),
        )
        .add(0.0, 0.5, &air(0.05, 2500.0, 1600.0, 1.0, 0.03, seed))
        .done(0.8)
}

/// A reed flute: a soft tone that starts below its pitch, with breath in it.
fn ney(hertz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let count = samples(seconds);
    let mut noise = Noise::new(seed);
    let mut filter = Filter::default();
    let mut phase = 0.0_f32;
    (0..count)
        .map(|index| {
            let time = index as f32 / RATE;
            let left = seconds - time;
            let scoop = 1.0 - 0.045 * (-time * 13.0).exp();
            let waver = 1.0 + 0.0075 * (time * 1.6).min(1.0) * sine(time * 5.1);
            phase = (phase + hertz * scoop * waver / RATE).fract();
            let loud = (time * 9.0).min(1.0) * (left * 8.0).min(1.0);
            let loud = loud * (0.86 + 0.14 * sine(time * 5.1 + 0.2));
            let tone = sine(phase) + 0.30 * sine(phase * 2.0) + 0.13 * sine(phase * 3.0);
            let breath = filter.step(noise.next(), hertz * 2.0, 0.35).1;
            (tone + breath * 1.1) * loud
        })
        .collect()
}

/// Beat, MIDI note, and strength of the touch.
type Pluck = (f32, u8, f32);

const MELODY: [&[Pluck]; BARS] = [
    // The question.
    &[(0.0, 62, 0.95), (1.5, 63, 0.6), (2.0, 66, 0.9), (3.5, 67, 0.55)],
    &[(0.0, 69, 1.0), (1.5, 67, 0.55), (2.0, 66, 0.75), (2.5, 63, 0.55), (3.0, 66, 0.65)],
    &[(0.0, 63, 0.85), (1.0, 62, 0.9), (2.5, 57, 0.5), (3.0, 60, 0.5), (3.5, 62, 0.55)],
    &[(0.0, 62, 0.9), (2.0, 62, 0.3), (2.25, 62, 0.38), (2.5, 62, 0.46), (3.0, 50, 0.6)],
    // The answer.
    &[(0.0, 69, 0.9), (1.0, 70, 0.7), (1.5, 69, 0.5), (2.0, 67, 0.8), (3.5, 69, 0.5)],
    &[
        (0.0, 70, 0.9),
        (1.5, 72, 0.6),
        (2.0, 70, 0.6),
        (2.5, 69, 0.6),
        (3.0, 67, 0.6),
        (3.5, 66, 0.5),
    ],
    &[(0.0, 67, 0.9), (1.5, 66, 0.5), (2.0, 63, 0.9), (3.0, 66, 0.55)],
    &[(0.0, 62, 1.0), (2.5, 57, 0.45), (3.0, 62, 0.5)],
    // The climb.
    &[
        (0.0, 74, 1.0),
        (1.5, 72, 0.5),
        (2.0, 70, 0.7),
        (2.5, 69, 0.5),
        (3.0, 70, 0.5),
        (3.5, 72, 0.55),
    ],
    &[(0.0, 74, 0.9), (1.0, 75, 0.85), (1.5, 74, 0.5), (2.0, 72, 0.7), (3.0, 69, 0.7)],
    &[
        (0.0, 70, 0.9),
        (0.5, 69, 0.5),
        (1.0, 67, 0.6),
        (1.5, 66, 0.6),
        (2.0, 67, 0.8),
        (3.5, 63, 0.5),
    ],
    &[(0.0, 66, 1.0), (2.5, 66, 0.35), (3.0, 67, 0.45), (3.5, 69, 0.55)],
    // The way home.
    &[
        (0.0, 70, 0.9),
        (1.5, 69, 0.5),
        (2.0, 67, 0.7),
        (2.5, 69, 0.5),
        (3.0, 67, 0.5),
        (3.5, 66, 0.5),
    ],
    &[
        (0.0, 67, 0.8),
        (1.0, 66, 0.7),
        (1.5, 63, 0.6),
        (2.0, 66, 0.8),
        (3.0, 63, 0.5),
        (3.5, 62, 0.5),
    ],
    &[(0.0, 63, 1.0), (1.0, 60, 0.6), (2.0, 62, 0.9), (3.5, 63, 0.4)],
    &[(0.0, 62, 1.0), (1.5, 57, 0.4), (2.0, 50, 0.65)],
];

/// The low string under each bar.
const ROOTS: [u8; BARS] = [38, 38, 36, 38, 43, 43, 39, 38, 38, 36, 43, 38, 43, 36, 36, 38];

/// Beat, MIDI note and length in beats.
type Breath = (f32, u8, f32);

const BREATHS: [&[Breath]; BARS] = [
    &[(0.0, 74, 4.0)],
    &[(0.0, 72, 2.0), (2.0, 70, 2.0)],
    &[(0.0, 69, 4.0)],
    &[],
    &[(0.0, 67, 2.0), (2.0, 69, 2.0)],
    &[(0.0, 70, 4.0)],
    &[(0.0, 69, 3.0), (3.0, 67, 1.0)],
    &[(0.0, 66, 3.5)],
    &[(0.0, 74, 2.0), (2.0, 75, 2.0)],
    &[(0.0, 78, 3.0), (3.0, 75, 1.0)],
    &[(0.0, 74, 4.0)],
    &[(0.0, 72, 2.0), (2.0, 69, 2.0)],
    &[(0.0, 70, 3.0), (3.0, 72, 1.0)],
    &[(0.0, 74, 4.0)],
    &[(0.0, 75, 3.0), (3.0, 72, 1.0)],
    &[(0.0, 74, 3.0)],
];
