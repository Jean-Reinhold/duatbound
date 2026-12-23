//! Short-lived effects. The simulation reports what happened, this module
//! decides what it looks like.

use std::f32::consts::{PI, TAU};

use duat_core::content::foes::FoeKind;
use duat_core::content::weapons::{Pattern, WeaponId};
use duat_core::rng::Rng;
use duat_core::world::{BurstKind, Event, HitKind, Loot, World};
use glam::Vec2;

use super::look::{self, CARNELIAN, EMBER, FAIENCE, GOLD, LINEN, POISON, SAND, STORM, SUN, VIOLET};
use super::{Layers, View, shape};
use crate::atlas::{LOOT_SCRAP, SIGNS_DIGIT, Sprite};
use crate::gl::{Color, Quad};

const MOST_PARTICLES: usize = 1400;
const MOST_NUMBERS: usize = 90;

/// Choices from the settings that change effects.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    /// Factor on camera shake.
    pub shake: f32,
    pub numbers: bool,
    /// No bright flashes over the whole view.
    pub calm: bool,
}

#[derive(Clone, Copy)]
struct Particle {
    pos: Vec2,
    vel: Vec2,
    age: f32,
    span: f32,
    size: f32,
    color: Color,
    /// Share of the speed kept after one second.
    drag: f32,
    fall: f32,
    glow: bool,
}

struct Number {
    pos: Vec2,
    age: f32,
    value: i32,
    sign: Option<usize>,
    scale: f32,
    color: Color,
    drift: f32,
}

struct Flash {
    at: Vec2,
    radius: f32,
    color: Color,
    power: f32,
    age: f32,
    span: f32,
}

struct Lightning {
    points: Vec<Vec2>,
    age: f32,
}

struct Ray {
    from: Vec2,
    to: Vec2,
    width: f32,
    age: f32,
}

struct Pulse {
    at: Vec2,
    radius: f32,
    color: Color,
    age: f32,
    span: f32,
    /// Follows the mummy.
    held: bool,
}

/// The ka of a slain foe, on its way to the mummy.
struct Wisp {
    pos: Vec2,
    vel: Vec2,
    age: f32,
}

/// A foe that falls apart into sand.
struct Husk {
    sprite: Sprite,
    at: Vec2,
    scale: Vec2,
    age: f32,
    color: Color,
}

/// A strip of torn linen in the air.
struct Shred {
    pos: Vec2,
    vel: Vec2,
    turn: f32,
    age: f32,
}

pub struct Effects {
    rng: Rng,
    particles: Vec<Particle>,
    next: usize,
    numbers: Vec<Number>,
    flashes: Vec<Flash>,
    lightning: Vec<Lightning>,
    rays: Vec<Ray>,
    pulses: Vec<Pulse>,
    wisps: Vec<Wisp>,
    husks: Vec<Husk>,
    shreds: Vec<Shred>,
    /// Zero to one. The camera shakes with its square.
    trauma: f32,
    /// Zero to one after a wound.
    pub hurt: f32,
    clock: f32,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            rng: Rng::new(0x5EED),
            particles: Vec::with_capacity(MOST_PARTICLES),
            next: 0,
            numbers: Vec::new(),
            flashes: Vec::new(),
            lightning: Vec::new(),
            rays: Vec::new(),
            pulses: Vec::new(),
            wisps: Vec::new(),
            husks: Vec::new(),
            shreds: Vec::new(),
            trauma: 0.0,
            hurt: 0.0,
            clock: 0.0,
        }
    }

    fn shake(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }

    /// Offset of the camera.
    pub fn shaken(&self, taste: &Taste) -> Vec2 {
        let power = self.trauma * self.trauma * 17.0 * taste.shake;
        let t = self.clock * 31.0;
        Vec2::new((t * 1.3).sin() + (t * 2.9).sin(), (t * 1.7).cos() + (t * 3.1).sin())
            * power
            * 0.5
    }

    fn add(&mut self, particle: Particle) {
        if self.particles.len() < MOST_PARTICLES {
            self.particles.push(particle);
        } else {
            // The oldest ones are nearly gone anyway.
            self.next = (self.next + 1) % MOST_PARTICLES;
            self.particles[self.next] = particle;
        }
    }

    /// Throws particles outward from a point.
    fn spray(&mut self, at: Vec2, count: usize, speed: f32, size: f32, color: Color, glow: bool) {
        for _ in 0..count {
            let vel = Vec2::from_angle(self.rng.angle()) * speed * self.rng.range(0.25, 1.0);
            let particle = Particle {
                pos: at + self.rng.ring(0.0, 7.0),
                vel: vel * Vec2::new(1.0, 0.8),
                age: 0.0,
                span: self.rng.range(0.28, 0.7),
                size: size * self.rng.range(0.6, 1.3),
                color: color.scale(self.rng.range(0.82, 1.12)),
                drag: 0.03,
                fall: if glow { -30.0 } else { 70.0 },
                glow,
            };
            self.add(particle);
        }
    }

    fn flash(&mut self, at: Vec2, radius: f32, color: Color, power: f32, span: f32) {
        self.flashes.push(Flash { at, radius, color, power, age: 0.0, span });
    }

    fn pulse(&mut self, at: Vec2, radius: f32, color: Color, span: f32, held: bool) {
        self.pulses.push(Pulse { at, radius, color, age: 0.0, span, held });
    }

    fn number(&mut self, at: Vec2, amount: f32, scale: f32, color: Color, sign: Option<usize>) {
        if self.numbers.len() >= MOST_NUMBERS {
            self.numbers.remove(0);
        }
        let pos = at + Vec2::new(self.rng.range(-9.0, 9.0), -26.0);
        let drift = self.rng.range(-16.0, 16.0);
        let value = amount.round().max(1.0) as i32;
        self.numbers.push(Number { pos, age: 0.0, value, sign, scale, color, drift });
    }

    /// Dust from quick feet, embers from fires, and motes in the air.
    pub fn trail(&mut self, at: Vec2, color: Color, size: f32, glow: bool) {
        let particle = Particle {
            pos: at + self.rng.ring(0.0, 5.0),
            vel: Vec2::new(self.rng.range(-14.0, 14.0), self.rng.range(-26.0, -4.0)),
            age: 0.0,
            span: self.rng.range(0.35, 0.8),
            size,
            color,
            drag: 0.2,
            fall: if glow { -40.0 } else { 0.0 },
            glow,
        };
        self.add(particle);
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.rng.chance(probability)
    }

    pub fn absorb(&mut self, event: &Event, world: &World, taste: &Taste) {
        let player = world.player.pos;
        match *event {
            Event::Fired { weapon, at, aim } => self.muzzle(weapon, at, aim),
            Event::Pulse { weapon, at, radius } => {
                let color = look::god(weapon.def().god);
                self.pulse(at, radius, color, 0.36, true);
                self.flash(at, radius * 1.5, color, 0.35, 0.25);
            }
            Event::Arc { from, to } => {
                let points = self.jagged(from, to);
                self.lightning.push(Lightning { points, age: 0.0 });
                self.flash(to, 130.0, STORM, 0.8, 0.18);
                self.spray(to, 5, 210.0, 3.2, STORM, true);
            }
            Event::Ray { from, to, width } => {
                self.rays.push(Ray { from, to, width, age: 0.0 });
                self.flash(from.midpoint(to), 190.0, SUN, 0.6, 0.22);
            }
            Event::Struck { at, amount, kind } => self.struck(at, amount, kind, taste),
            Event::Slain { kind, at, radius, gilded } => {
                self.crumble(kind, at, radius, world);
                self.wisps.push(Wisp { pos: at, vel: self.rng.ring(60.0, 160.0), age: 0.0 });
                if gilded {
                    self.shake(0.35);
                    self.spray(at, 34, 330.0, 5.0, GOLD, true);
                    self.pulse(at, 150.0, GOLD, 0.5, false);
                    self.flash(at, 330.0, GOLD, 1.0, 0.5);
                }
            }
            Event::Crumbled { kind, at, radius } => self.crumble(kind, at, radius, world),
            Event::Burst { kind, at, radius } => self.burst(kind, at, radius),
            Event::FoeShot { at, .. } => self.flash(at, 100.0, CARNELIAN, 0.5, 0.2),
            Event::Warned { at, .. } => self.pulse(at, 40.0, CARNELIAN, 0.28, false),
            Event::Hurt { amount, from } => {
                self.hurt = 1.0;
                self.shake(0.42);
                self.number(player, amount, 0.62, CARNELIAN, Some(SIGN_MINUS));
                let away = (player - from).normalize_or(Vec2::X);
                for _ in 0..7 {
                    let turn = Vec2::from_angle(self.rng.range(-0.9, 0.9));
                    let vel = away.rotate(turn) * self.rng.range(90.0, 260.0);
                    let turn = self.rng.angle();
                    self.shreds.push(Shred { pos: player, vel, turn, age: 0.0 });
                }
            }
            Event::Dodged => {
                self.pulse(player, 46.0, FAIENCE, 0.3, true);
                self.spray(player, 9, 190.0, 3.4, FAIENCE, true);
            }
            Event::Blocked => {
                self.pulse(player, 74.0, STORM, 0.4, true);
                self.flash(player, 220.0, STORM, 0.8, 0.3);
            }
            Event::Rewrapped { amount } => {
                self.number(player, amount, 0.56, LINEN, Some(SIGN_PLUS));
                self.pulse(player, 60.0, LINEN, 0.36, true);
                self.spray(player, 8, 120.0, 3.4, LINEN, true);
            }
            Event::Dashed { from, to } => {
                for step in 0..9 {
                    let at = from.lerp(to, step as f32 / 8.0);
                    self.spray(at, 5, 90.0, 6.5, SAND, false);
                }
            }
            Event::Risen => {
                self.shake(0.7);
                self.flash(player, 620.0, SUN, 1.4, 0.9);
                self.pulse(player, 260.0, SUN, 0.8, true);
                self.spray(player, 46, 420.0, 5.0, SUN, true);
            }
            Event::Fell => {
                self.shake(0.8);
                self.spray(player, 60, 260.0, 7.0, SAND, false);
                for _ in 0..16 {
                    let vel = self.rng.ring(60.0, 300.0);
                    let turn = self.rng.angle();
                    self.shreds.push(Shred { pos: player, vel, turn, age: 0.0 });
                }
            }
            Event::Picked { loot, .. } => {
                let (count, color) = match loot {
                    Loot::Gold(_) => (2, SUN),
                    Loot::Bread => (8, SUN),
                    Loot::Chest => (24, GOLD),
                };
                self.spray(player - Vec2::new(0.0, 14.0), count, 130.0, 2.8, color, true);
            }
            Event::BarqueComes => self.flash(world.barque.pos, 500.0, SUN, 0.9, 1.2),
            Event::Eclipse => self.shake(0.6),
            Event::BossComes(_) => self.shake(0.5),
            Event::BossRages(_) => {
                self.shake(0.8);
                if let Some(boss) = world.boss() {
                    self.flash(boss.pos, 480.0, CARNELIAN, 1.2, 0.7);
                    self.pulse(boss.pos, 300.0, CARNELIAN, 0.7, false);
                }
            }
            Event::BossFalls { at, .. } => {
                self.shake(1.0);
                self.flash(at, 900.0, SUN, 1.6, 1.4);
                self.pulse(at, 420.0, SUN, 1.1, false);
                self.spray(at, 110, 520.0, 7.0, SAND, false);
                self.spray(at, 60, 460.0, 5.0, SUN, true);
            }
            Event::HourEnds => {
                self.flash(player, 900.0, SUN, 0.8, 1.4);
                self.pulse(player, 640.0, SUN, 1.2, true);
            }
            Event::LessonStep => {
                self.pulse(player, 90.0, FAIENCE, 0.4, true);
                self.spray(player, 10, 170.0, 3.2, FAIENCE, true);
            }
            Event::LessonDone => {
                self.pulse(player, 190.0, SUN, 0.7, true);
                self.flash(player, 360.0, SUN, 0.7, 0.6);
                self.spray(player, 26, 300.0, 4.2, GOLD, true);
            }
        }
    }

    fn muzzle(&mut self, weapon: WeaponId, at: Vec2, aim: f32) {
        let def = weapon.def();
        if !matches!(def.pattern, Pattern::Volley { .. } | Pattern::Beam { .. }) {
            return;
        }
        let color = look::god(def.god);
        let dir = Vec2::from_angle(aim);
        self.flash(at + dir * 18.0, 90.0, color, 0.35, 0.12);
        for _ in 0..3 {
            let turn = Vec2::from_angle(self.rng.range(-0.5, 0.5));
            let particle = Particle {
                pos: at + dir * 20.0,
                vel: dir.rotate(turn) * self.rng.range(60.0, 190.0),
                age: 0.0,
                span: 0.22,
                size: 2.6,
                color,
                drag: 0.02,
                fall: 0.0,
                glow: true,
            };
            self.add(particle);
        }
    }

    fn struck(&mut self, at: Vec2, amount: f32, kind: HitKind, taste: &Taste) {
        let (scale, color) = match kind {
            HitKind::Blow => (0.40, LINEN),
            HitKind::Critical => (0.62, GOLD),
            HitKind::Fire => (0.32, EMBER),
            HitKind::Poison => (0.32, POISON),
        };
        if taste.numbers {
            self.number(at, amount, scale, color, None);
        }
        match kind {
            HitKind::Critical => {
                self.spray(at, 8, 280.0, 3.6, GOLD, true);
                self.shake(0.05);
            }
            HitKind::Blow => self.spray(at, 3, 170.0, 3.2, SAND, false),
            HitKind::Fire | HitKind::Poison => {}
        }
    }

    fn crumble(&mut self, kind: FoeKind, at: Vec2, radius: f32, world: &World) {
        let drawing = look::foe(kind);
        let scale = drawing.size / drawing.sprite.height * radius / kind.def().radius;
        let facing = if world.player.pos.x < at.x { -1.0 } else { 1.0 };
        let middle = at - Vec2::new(0.0, drawing.lift + radius * 0.6);
        self.husks.push(Husk {
            sprite: drawing.sprite,
            at: middle,
            scale: Vec2::new(scale * facing, scale),
            age: 0.0,
            color: SAND.mix(drawing.glow, 0.25),
        });
        let count = (radius * 0.7) as usize;
        self.spray(middle, count, 130.0 + radius * 3.0, 3.0 + radius * 0.11, SAND, false);
    }

    fn burst(&mut self, kind: BurstKind, at: Vec2, radius: f32) {
        let (color, dust, trauma) = match kind {
            BurstKind::Jar => (FAIENCE, SAND, 0.16),
            BurstKind::Beer => (CARNELIAN, CARNELIAN, 0.06),
            BurstKind::Grave => (LINEN, SAND, 0.08),
            BurstKind::Poison => (POISON, POISON, 0.05),
            BurstKind::Star => (STORM, STORM, 0.25),
            BurstKind::Sand => (SAND, SAND, 0.2),
            BurstKind::Slam => (EMBER, SAND, 0.34),
            BurstKind::Fire => (EMBER, EMBER, 0.14),
            BurstKind::Emerge => (CARNELIAN, SAND, 0.4),
            BurstKind::Jaws => (CARNELIAN, CARNELIAN, 0.4),
        };
        self.shake(trauma);
        self.pulse(at, radius * 1.12, color, 0.42, false);
        self.flash(at, radius * 2.6, color, 0.9, 0.32);
        let count = (radius * 0.16) as usize + 5;
        self.spray(at, count, radius * 3.4, 6.0, dust, false);
        self.spray(at, count / 2, radius * 4.2, 4.0, color, true);
    }

    fn jagged(&mut self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let along = to - from;
        let side = along.perp().normalize_or_zero();
        let count = (along.length() / 22.0).clamp(3.0, 18.0) as usize;
        (0..=count)
            .map(|index| {
                let t = index as f32 / count as f32;
                let bend = (t * PI).sin() * 15.0;
                from + along * t + side * self.rng.range(-bend, bend)
            })
            .collect()
    }

    pub fn update(&mut self, dt: f32, world: &World) {
        self.clock += dt;
        self.trauma = (self.trauma - dt * 1.5).max(0.0);
        self.hurt = (self.hurt - dt * 1.9).max(0.0);
        for particle in &mut self.particles {
            particle.age += dt;
            particle.vel *= particle.drag.powf(dt);
            particle.vel.y += particle.fall * dt;
            particle.pos += (particle.vel + world.wind * 0.5) * dt;
        }
        self.particles.retain(|particle| particle.age < particle.span);
        self.next = 0;
        for number in &mut self.numbers {
            number.age += dt;
            number.pos += Vec2::new(number.drift, -46.0 * (1.0 - number.age)) * dt;
        }
        self.numbers.retain(|number| number.age < NUMBER_SECONDS);
        for flash in &mut self.flashes {
            flash.age += dt;
        }
        self.flashes.retain(|flash| flash.age < flash.span);
        for bolt in &mut self.lightning {
            bolt.age += dt;
        }
        self.lightning.retain(|bolt| bolt.age < LIGHTNING_SECONDS);
        for ray in &mut self.rays {
            ray.age += dt;
        }
        self.rays.retain(|ray| ray.age < RAY_SECONDS);
        for pulse in &mut self.pulses {
            pulse.age += dt;
            if pulse.held {
                pulse.at = world.player.pos;
            }
        }
        self.pulses.retain(|pulse| pulse.age < pulse.span);
        for husk in &mut self.husks {
            husk.age += dt;
        }
        self.husks.retain(|husk| husk.age < HUSK_SECONDS);
        for shred in &mut self.shreds {
            shred.age += dt;
            shred.vel *= 0.06_f32.powf(dt);
            shred.pos += shred.vel * dt + Vec2::new(0.0, 22.0 * dt);
            shred.turn += dt * 5.0;
        }
        self.shreds.retain(|shred| shred.age < SHRED_SECONDS);
        let player = world.player.pos;
        for wisp in &mut self.wisps {
            wisp.age += dt;
            let home = (player - wisp.pos).normalize_or_zero();
            wisp.vel = wisp.vel.lerp(home * (240.0 + 700.0 * wisp.age), 1.0 - (-5.0 * dt).exp());
            wisp.pos += wisp.vel * dt;
        }
        self.wisps.retain(|wisp| wisp.pos.distance(player) > 18.0 && wisp.age < 2.5);
    }

    pub fn draw_bodies(&self, layers: &mut Layers, view: &View) {
        for husk in &self.husks {
            let t = husk.age / HUSK_SECONDS;
            let quad = Quad {
                at: husk.at + Vec2::new(0.0, 26.0 * t * t),
                scale: husk.scale * Vec2::new(1.0 + 0.35 * t, 1.0 - 0.75 * t),
                color: husk.color.alpha(1.0 - t),
                solid: 0.55 + 0.45 * t,
                flash: (0.5 - t * 2.0).max(0.0),
                ..Quad::at(husk.at, 1.0)
            };
            layers.bodies.sprite(husk.sprite, 0, quad);
        }
        for shred in &self.shreds {
            let fade = 1.0 - shred.age / SHRED_SECONDS;
            let quad = Quad {
                turn: shred.turn,
                color: Color::WHITE.alpha(fade * 2.0),
                ..Quad::at(shred.pos, 22.0 / LOOT_SCRAP.height)
            };
            layers.bodies.sprite(LOOT_SCRAP, 0, quad);
        }
        for particle in self.particles.iter().filter(|particle| !particle.glow) {
            if view.sees(particle.pos, 10.0) {
                let fade = 1.0 - particle.age / particle.span;
                let half = Vec2::splat(particle.size * (0.6 + 0.6 * fade));
                let color = particle.color.alpha(fade * 0.9);
                layers.dust.shape(particle.pos, half, 0.0, color, [shape::DISC, 0.45, 0.0, 0.0]);
            }
        }
    }

    pub fn draw_lights(&self, layers: &mut Layers, taste: &Taste) {
        let most: f32 = if taste.calm { 0.35 } else { 2.0 };
        for flash in &self.flashes {
            let fade = 1.0 - flash.age / flash.span;
            layers.light(flash.at, flash.radius, flash.color, (flash.power * fade).min(most));
        }
        for wisp in &self.wisps {
            layers.light(wisp.pos, 70.0, FAIENCE, 0.4);
        }
    }

    pub fn draw_air(&self, layers: &mut Layers, view: &View) {
        for pulse in &self.pulses {
            let t = pulse.age / pulse.span;
            let half = Vec2::splat(pulse.radius * (0.25 + 0.75 * (1.0 - (1.0 - t).powi(3))));
            layers.air.shape(pulse.at, half, 0.0, pulse.color, [shape::PULSE, t, 0.0, 0.0]);
        }
        for ray in &self.rays {
            let t = ray.age / RAY_SECONDS;
            let along = ray.to - ray.from;
            let half = Vec2::new(along.length() * 0.5, ray.width * (1.7 - t));
            let middle = ray.from.midpoint(ray.to);
            layers.air.shape(middle, half, along.to_angle(), SUN, [shape::RAY, t, 0.0, 0.0]);
        }
        for particle in self.particles.iter().filter(|particle| particle.glow) {
            if view.sees(particle.pos, 10.0) {
                let fade = 1.0 - particle.age / particle.span;
                let half = Vec2::splat(particle.size * 1.9 * (0.4 + 0.6 * fade));
                let color = particle.color.alpha(fade);
                layers.air.shape(particle.pos, half, 0.0, color, [shape::LIGHT, 0.0, 0.0, 0.0]);
            }
        }
        for wisp in &self.wisps {
            let tail = wisp.vel.normalize_or_zero() * 7.0;
            for step in 0..5 {
                let at = wisp.pos - tail * step as f32;
                let half = Vec2::splat(10.0 - 1.6 * step as f32);
                let color = FAIENCE.alpha(0.9 - 0.16 * step as f32);
                layers.air.shape(at, half, 0.0, color, [shape::LIGHT, 0.0, 0.0, 0.0]);
            }
        }
        for bolt in &self.lightning {
            let fade = 1.0 - bolt.age / LIGHTNING_SECONDS;
            layers.sparks.band(&bolt.points, |_| 5.5, STORM.alpha(0.4 * fade), 1.0);
            layers.sparks.band(&bolt.points, |_| 1.9, Color::WHITE.alpha(fade), 0.6);
        }
    }

    pub fn draw_numbers(&self, layers: &mut Layers) {
        for number in &self.numbers {
            let t = number.age / NUMBER_SECONDS;
            // Pops up, settles, and fades.
            let pop = 1.0 + 0.7 * (1.0 - (t * 7.0).min(1.0));
            let scale = number.scale * pop;
            let color = number.color.alpha(((1.0 - t) * 3.0).min(1.0));
            let mut frames = [0_usize; 12];
            let mut count = 0;
            let mut rest = number.value;
            while count < 10 && (rest > 0 || count == 0) {
                frames[count] = (rest % 10) as usize;
                rest /= 10;
                count += 1;
            }
            if let Some(sign) = number.sign {
                frames[count] = sign;
                count += 1;
            }
            let width = 25.0 * scale;
            for (place, &frame) in frames[..count].iter().rev().enumerate() {
                let x = (place as f32 - (count as f32 - 1.0) / 2.0) * width;
                let at = number.pos + Vec2::new(x, 0.0);
                layers.text.sprite(SIGNS_DIGIT, frame, Quad { color, ..Quad::at(at, scale) });
            }
        }
    }

    /// Slow motes that give the air some depth.
    pub fn drift(&mut self, view: &View, color: Color, dt: f32) {
        if self.rng.chance(dt * 16.0) {
            let place = Vec2::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
            let particle = Particle {
                pos: view.center + place * view.half,
                vel: Vec2::from_angle(self.rng.range(0.0, TAU)) * 14.0,
                age: 0.0,
                span: self.rng.range(1.4, 3.0),
                size: self.rng.range(1.0, 2.2),
                color: color.alpha(0.55),
                drag: 0.8,
                fall: -5.0,
                glow: true,
            };
            self.add(particle);
        }
    }

    /// Violet smoke around foes that hear the song of a priest.
    pub fn song(&mut self, at: Vec2) {
        self.trail(at, VIOLET, 5.0, true);
    }
}

const SIGN_PLUS: usize = 10;
const SIGN_MINUS: usize = 11;

const NUMBER_SECONDS: f32 = 0.75;
const LIGHTNING_SECONDS: f32 = 0.17;
const RAY_SECONDS: f32 = 0.24;
const HUSK_SECONDS: f32 = 0.42;
const SHRED_SECONDS: f32 = 0.9;
