//! Turns the state of the world into layers of sprites, shapes and lights.

use std::f32::consts::{PI, TAU};

use duat_core::content::foes::FoeKind;
use duat_core::content::hours::{LAST_HOUR, Omen};
use duat_core::content::weapons::Pattern;
use duat_core::world::{
    Arm, Foe, LIGHT_RADIUS, Lesson, Loot, Mark, Mood as FoeMood, Phase, Player, Ring, Servant,
    ThreatKind, World, ZoneKind,
};
use glam::Vec2;

use super::cloth::{self, Cloth};
use super::decor::Decor;
use super::fx::Effects;
use super::look::{self, CARNELIAN, EMBER, FAIENCE, GOLD, INK, POISON, SAND, STORM, SUN, Turning};
use super::{Layers, Mood, Taste, View, shape};
use crate::atlas::{BOSSES_APEP_TAIL, LOOT_SCRAP, PROPS_BARQUE};
use crate::gl::{Color, Quad};

pub struct Scene {
    fx: Effects,
    cloth: Cloth,
    decor: Decor,
    camera: Vec2,
    time: f32,
    /// Phase of the step of the mummy.
    stride: f32,
    fallen: f32,
}

/// Something that stands on the floor, sorted by its foot.
enum Figure<'a> {
    Player,
    Foe(&'a Foe),
    Servant(&'a Servant),
}

impl Scene {
    pub fn new(world: &World) -> Self {
        let seed = u64::from(world.hour) * 7919 + 17;
        Self {
            fx: Effects::new(),
            cloth: Cloth::new(world.player.pos),
            decor: Decor::new(world.def().realm, world.half, seed),
            camera: world.player.pos,
            time: 0.0,
            stride: 0.0,
            fallen: 0.0,
        }
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    /// Reads the events of a simulation step.
    pub fn absorb(&mut self, world: &World, taste: &Taste) {
        for event in &world.events {
            self.fx.absorb(event, world, taste);
        }
    }

    /// Fills the layers. `blend` is the time since the last step, in steps.
    pub fn draw(
        &mut self,
        world: &World,
        blend: f32,
        dt: f32,
        view: &mut View,
        layers: &mut Layers,
        taste: &Taste,
    ) -> Mood {
        self.time += dt;
        let player = world.player.prev.lerp(world.player.pos, blend);
        self.follow(world, player, dt, view, taste);
        self.fx.update(dt, world);
        self.fx.drift(view, self.decor.look.dust, dt);
        let wind = world.wind - world.player.vel * 0.25;
        self.cloth.update(player, world.player.facing, wind, self.time, dt);

        self.decor.draw_ground(&mut layers.litter, view);
        self.draw_ground(world, blend, layers, view);
        self.decor.draw_behind(&mut layers.bodies, view, self.time);
        self.draw_loot(world, blend, layers, view);
        self.draw_figures(world, blend, player, dt, layers, view);
        self.fx.draw_bodies(layers, view);
        self.decor.draw_front(&mut layers.bodies, view, self.time);
        self.draw_barque(world, blend, layers);
        self.draw_flying(world, blend, layers, view);
        self.fx.draw_air(layers, view);
        self.fx.draw_numbers(layers);
        self.draw_lesson(world, player, layers, view);
        self.draw_lights(world, player, layers, taste);
        self.mood(world, dt)
    }

    fn mood(&mut self, world: &World, dt: f32) -> Mood {
        let lost = matches!(world.phase, Phase::Fallen(_)) || world.is_lost();
        self.fallen = (self.fallen + if lost { dt * 0.7 } else { -dt * 2.0 }).clamp(0.0, 1.0);
        let mut ambient = self.decor.look.ambient;
        if world.def().omen == Some(Omen::Darkness) {
            ambient = ambient.map(|value| value * 0.46);
        }
        if world.hour == LAST_HOUR {
            // Dawn comes closer with every wound of Apep.
            let near = match world.boss() {
                Some(boss) => 1.0 - boss.life / boss.max_life,
                None if matches!(world.phase, Phase::Dawning(_) | Phase::Done) => 1.0,
                None => 0.0,
            };
            let dawn = [1.02, 0.78, 0.60];
            for (value, goal) in ambient.iter_mut().zip(dawn) {
                *value += (goal - *value) * near;
            }
        }
        if matches!(world.phase, Phase::Dawning(_)) {
            ambient = ambient.map(|value| value + 0.35);
        }
        let eclipse = (world.eclipse * 1.5).min(1.0);
        ambient = ambient.map(|value| value * (1.0 - 0.72 * eclipse));
        let mut streams = [0.0; 8];
        for (slot, stream) in streams.as_chunks_mut::<4>().0.iter_mut().zip(&world.streams) {
            *slot = [stream.y, stream.half_width, stream.phase, 1.0];
        }
        Mood {
            floor: self.decor.look.floor,
            ambient,
            half: world.half,
            streams,
            hurt: self.fx.hurt,
            fallen: self.fallen,
            eclipse,
        }
    }

    fn follow(&mut self, world: &World, player: Vec2, dt: f32, view: &mut View, taste: &Taste) {
        let goal = player + world.player.vel * 0.10;
        self.camera = self.camera.lerp(goal, 1.0 - (-7.0 * dt).exp());
        // Shows a little of the wall, and centres an arena smaller than the view.
        let room = (world.half + Vec2::new(70.0, 90.0) - view.half).max(Vec2::ZERO);
        view.center = self.camera.clamp(-room, room) + self.fx.shaken(taste);
    }

    // On the floor

    fn draw_ground(&mut self, world: &World, blend: f32, layers: &mut Layers, view: &View) {
        for zone in &world.zones {
            let fade = ((zone.span - zone.age) * 3.0).min(zone.age * 8.0).clamp(0.0, 1.0);
            let (color, fire) = match zone.kind {
                ZoneKind::Fire => (EMBER, 1.0),
                ZoneKind::FoeFire => (CARNELIAN, 1.0),
                ZoneKind::Beer => (Color::rgb(0xb8_2c_2c), 0.0),
            };
            let half = Vec2::new(zone.radius, zone.radius * 0.86) * 1.12;
            layers.ground.shape(zone.at, half, 0.0, color, [shape::POOL, fade, fire, 0.0]);
            if fire > 0.0 {
                layers.light(zone.at, zone.radius * 3.2, color, 0.42 * fade);
                if self.fx.chance(0.10) {
                    self.fx.trail(zone.at, EMBER, 3.0, true);
                }
            }
        }
        for mark in &world.marks {
            draw_mark(mark, layers);
        }
        for threat in &world.threats {
            let t = threat.age / threat.delay;
            let color = match threat.kind {
                ThreatKind::Slam => CARNELIAN,
                ThreatKind::Fire => EMBER,
                ThreatKind::Emerge => POISON,
                ThreatKind::Jaws => Color::rgb(0xff_3a_3a),
            };
            let half = Vec2::splat(threat.radius);
            layers.ground.shape(threat.at, half, 0.0, color, [shape::THREAT, t, 0.0, 0.0]);
        }
        for ring in &world.rings {
            draw_ring(ring, layers);
        }
        draw_sunlight(world, blend, layers);
        for foe in &world.foes {
            draw_charge(foe, layers);
        }
        // Shadows ground everything that walks or flies.
        let shadow = |layers: &mut Layers, at: Vec2, radius: f32, alpha: f32| {
            if view.sees(at, radius) {
                let half = Vec2::new(radius, radius * 0.42);
                layers.ground.shape(at, half, 0.0, INK.alpha(alpha), [shape::DISC, 0.3, 0.0, 0.0]);
            }
        };
        for foe in &world.foes {
            if foe.mood == FoeMood::Hidden && foe.kind != FoeKind::JarMimic {
                continue;
            }
            let at = foe.prev.lerp(foe.pos, blend) + Vec2::new(0.0, foe.radius * 0.78);
            shadow(layers, at, foe.radius * (1.3 - 0.4 * foe.height), 0.55 * (1.0 - foe.veil));
        }
        for servant in &world.servants {
            let at = servant.prev.lerp(servant.pos, blend) + Vec2::new(0.0, 12.0);
            shadow(layers, at, 17.0, 0.4);
        }
        if !world.is_lost() {
            let at = world.player.prev.lerp(world.player.pos, blend) + Vec2::new(0.0, 14.0);
            shadow(layers, at, 23.0, 0.6);
            // A faint ring at the feet, so that the player finds the mummy at once.
            let (_, color) = look::hero_eye(world.load.hero);
            let ring = [shape::PULSE, 0.55, 0.0, 0.0];
            layers.ground.shape(at, Vec2::new(34.0, 16.0), 0.0, color, ring);
        }
    }

    fn draw_loot(&mut self, world: &World, blend: f32, layers: &mut Layers, view: &View) {
        for scrap in &world.scraps {
            let at = scrap.prev.lerp(scrap.pos, blend);
            let left = scrap.span - scrap.age;
            // Blinks before it is lost.
            let blink = if left < 1.3 { 0.45 + 0.55 * (left * 16.0).sin().abs() } else { 1.0 };
            let bob = (scrap.age * 5.0).sin() * 2.5;
            let size = 27.0 + scrap.amount.min(10.0);
            let half = Vec2::splat(25.0 + 3.0 * (scrap.age * 5.0).sin());
            let glow = Color::rgb(0xff_f4_d8).alpha(0.75 * blink);
            layers.ground.shape(at, half, 0.0, glow, [shape::PULSE, 0.2, 0.0, 0.0]);
            let quad = Quad {
                color: Color::WHITE.alpha(blink),
                flash: 0.25,
                turn: (scrap.age * 2.0).sin() * 0.25,
                ..Quad::at(at + Vec2::new(0.0, bob - 4.0), size / LOOT_SCRAP.height)
            };
            layers.bodies.sprite(LOOT_SCRAP, 0, quad);
            layers.light(at, 80.0, look::LINEN, 0.55 * blink);
        }
        for pickup in &world.pickups {
            let at = pickup.prev.lerp(pickup.pos, blend);
            if !view.sees(at, 40.0) {
                continue;
            }
            let (sprite, size, color) = look::loot(pickup.loot);
            let drop = (1.0 - pickup.age * 4.0).max(0.0);
            let bob = (pickup.age * 4.0 + at.x).sin() * 1.6;
            let quad = Quad::at(at + Vec2::new(0.0, bob - drop * 24.0), size / sprite.height);
            layers.bodies.sprite(sprite, 0, quad);
            let (radius, power) = match pickup.loot {
                Loot::Gold(_) => (34.0, 0.4),
                Loot::Bread => (60.0, 0.5),
                Loot::Chest => (120.0, 0.9),
            };
            layers.light(at, radius, color, power);
            if pickup.loot == Loot::Chest && self.fx.chance(0.15) {
                self.fx.trail(at, GOLD, 2.6, true);
            }
        }
    }

    // Figures

    fn draw_figures(
        &mut self,
        world: &World,
        blend: f32,
        player: Vec2,
        dt: f32,
        layers: &mut Layers,
        view: &View,
    ) {
        let mut figures: Vec<(f32, Figure)> =
            Vec::with_capacity(world.foes.len() + world.servants.len() + 1);
        for foe in &world.foes {
            let at = foe.prev.lerp(foe.pos, blend);
            if view.sees(at, foe.radius * 3.0 + 40.0) {
                // The body of Apep lies under everything, its tail lowest.
                let under = match foe.kind {
                    FoeKind::Apep => -4000.0,
                    FoeKind::ApepCoil => -5000.0 - f32::from(foe.link),
                    _ => 0.0,
                };
                figures.push((at.y + foe.radius * 0.8 + under, Figure::Foe(foe)));
            }
        }
        for servant in &world.servants {
            figures.push((servant.pos.y + 12.0, Figure::Servant(servant)));
        }
        if !world.is_lost() {
            figures.push((player.y + 14.0, Figure::Player));
        }
        figures.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        for (_, figure) in figures {
            match figure {
                Figure::Foe(foe) => self.draw_foe(foe, blend, layers),
                Figure::Servant(servant) => draw_servant(servant, blend, self.time, layers),
                Figure::Player => {
                    self.draw_strips(world, blend, player, layers);
                    self.draw_arms(world, blend, player, false, layers);
                    self.draw_player(world, player, dt, layers);
                }
            }
        }
        // Weapons in front of the mummy, and all that strike right now.
        self.draw_arms(world, blend, player, true, layers);
    }

    /// Draws the weapons in front of the mummy, or those behind it.
    fn draw_arms(&self, world: &World, blend: f32, player: Vec2, front: bool, layers: &mut Layers) {
        if world.is_lost() {
            return;
        }
        for arm in &world.arms {
            let ahead = arm.swing.is_some() || arm.pos.y > player.y - 4.0;
            if ahead == front {
                self.draw_arm(world, arm, blend, player, layers);
            }
        }
    }

    fn draw_foe(&mut self, foe: &Foe, blend: f32, layers: &mut Layers) {
        let hidden = foe.mood == FoeMood::Hidden && foe.kind != FoeKind::JarMimic;
        if hidden {
            // Under the sand, only a moving heap shows.
            if foe.kind == FoeKind::ScorpionQueen && self.fx.chance(0.5) {
                self.fx.trail(foe.aim, SAND, 8.0, false);
            }
            // The wind leaves only dust where it was.
            if foe.kind == FoeKind::Khamsin && self.fx.chance(0.7) {
                self.fx.trail(foe.pos, SAND, 9.0, false);
            }
            return;
        }
        if matches!(foe.kind, FoeKind::Apep | FoeKind::ApepCoil) {
            draw_serpent(foe, blend, layers);
            return;
        }
        let drawing = look::foe(foe.kind);
        let scale = drawing.size / drawing.sprite.height * foe.radius / foe.def().radius;
        let ground = foe.prev.lerp(foe.pos, blend);
        let speed = foe.vel.length() / foe.def().speed.max(60.0);
        let step = foe.age * drawing.pace * speed.clamp(0.5, 1.6) + foe.id as f32 * 0.37;
        let frame = pose(foe, step);

        // A foe stretches up before it attacks and flattens while it rushes.
        let breath = (foe.age * 5.0 + foe.id as f32).sin() * 0.02;
        let (wide, tall) = match foe.mood {
            FoeMood::Windup => {
                let t = (foe.clock * 5.0).min(1.0);
                (1.0 + 0.10 * t, 1.0 - 0.13 * t)
            }
            FoeMood::Act => (1.10, 0.92),
            _ => (1.0 - breath, 1.0 + breath),
        };
        let bounce = if drawing.lift > 0.0 {
            (foe.age * 4.0 + foe.id as f32).sin() * 4.0
        } else {
            (step * PI).sin().abs() * 3.0 * speed.min(1.0)
        };
        let rise = (foe.age * 4.0).min(1.0);
        let lift = drawing.lift + bounce + foe.height * 210.0;
        // The foot line is at 116 of 128 pixels.
        let foot = 0.406 * drawing.sprite.height * scale * tall;
        let at = ground + Vec2::new(0.0, foe.radius * 0.78 - foot - lift);
        let shiver = if foe.mood == FoeMood::Windup { (foe.age * 70.0).sin() * 1.3 } else { 0.0 };
        let at = at + Vec2::new(shiver, 0.0);
        let mirror = Vec2::new(scale * foe.facing * wide, scale * tall * rise);
        let seen = 1.0 - 0.93 * foe.veil;

        let tint = if foe.held_for > 0.0 {
            Color::rgb(0xe8_d8_a0)
        } else if foe.poison > 0.0 {
            Color::WHITE.mix(POISON, 0.45)
        } else if foe.slow_for > 0.0 {
            Color::WHITE.mix(STORM, 0.5)
        } else {
            Color::WHITE
        };
        // A boss is hit all the time. A full flash would hide its drawing.
        let boss = foe.def().boss;
        let quad = Quad {
            scale: mirror,
            color: tint.alpha(seen),
            flash: foe.flash * if boss { 0.3 } else { 0.85 },
            ..Quad::at(at, 1.0)
        };
        if boss {
            layers.light(at, foe.radius * 7.0, Color::WHITE.mix(drawing.glow, 0.45), 0.6);
        }
        if foe.gilded {
            // A gold rim, drawn as a larger silhouette behind the foe.
            for turn in 0..6 {
                let offset = Vec2::from_angle(turn as f32 * TAU / 6.0) * 3.2;
                let rim = Quad { at: at + offset, color: GOLD, solid: 1.0, flash: 0.0, ..quad };
                layers.bodies.sprite(drawing.sprite, frame, rim);
            }
            layers.light(at, foe.radius * 5.0, GOLD, 0.6);
            if self.fx.chance(0.12) {
                self.fx.trail(at, GOLD, 2.6, true);
            }
        }
        layers.bodies.sprite(drawing.sprite, frame, quad);

        if foe.mood == FoeMood::Hidden {
            // A jar that waits must look like any other jar.
            return;
        }
        // Eyes stay visible in the dark.
        let middle = Vec2::new(drawing.sprite.width, drawing.sprite.height) / 2.0;
        let eye = at + (drawing.eyes[frame % 2] - middle) * mirror;
        let warn = foe.mood == FoeMood::Windup;
        let size = if warn { 13.0 } else { 7.0 } * (foe.radius / 17.0).sqrt();
        let glow = drawing.glow.alpha(if warn { 1.0 } else { 0.72 });
        // The Drowned smiles with closed eyes until it attacks.
        if foe.kind != FoeKind::Drowned || frame == 1 {
            layers.air.shape(eye, Vec2::splat(size), 0.0, glow, [shape::LIGHT, 0.0, 0.0, 0.0]);
        }

        if foe.burn_for > 0.0 {
            layers.light(at, foe.radius * 4.0, EMBER, 0.5);
            if self.fx.chance(0.22) {
                self.fx.trail(at, EMBER, 4.0, true);
            }
        }
        if foe.poison > 0.0 && self.fx.chance(0.05 + 0.01 * foe.poison) {
            self.fx.trail(at, POISON, 3.2, true);
        }
        if foe.sung_for > 0.0 && self.fx.chance(0.12) {
            self.fx.song(at);
        }
        if foe.gilded && foe.life < foe.max_life {
            draw_bar(at - Vec2::new(0.0, foot + 6.0), 44.0, foe.life / foe.max_life, layers);
        }
    }

    fn draw_player(&mut self, world: &World, at: Vec2, dt: f32, layers: &mut Layers) {
        let player = &world.player;
        let colors = look::hero_linen(world.load.hero);
        if player.is_dashing() {
            self.fx.trail(at, SAND, 7.0, false);
            self.fx.trail(at, SAND, 5.0, false);
            return;
        }
        // Blinks while nothing can hurt it.
        let guarded = player.guard > 0.0 && player.since_hurt < 1.0;
        let blink = if guarded && (self.time * 22.0).sin() > 0.2 { 0.42 } else { 1.0 };
        self.cloth.draw(&mut layers.bodies, colors, blink);

        let sprite = look::hero(world.load.hero);
        let speed = player.vel.length();
        let walking = speed > 24.0;
        self.stride += dt * if walking { 5.0 + speed * 0.014 } else { 0.0 };
        let frame = if walking { self.stride as usize % 2 } else { 0 };
        let (squash, hop) = if walking {
            let beat = (self.stride * PI).sin().abs();
            (0.03 - 0.06 * beat, beat * 4.0)
        } else {
            ((self.time * 2.6).sin() * 0.018, 0.0)
        };
        let scale = look::HERO_SIZE / sprite.height;
        let tall = 1.0 - squash;
        let foot = 0.406 * sprite.height * scale * tall;
        let place = at + Vec2::new(0.0, 15.0 - foot - hop);
        let lean = (player.vel.x / 212.0).clamp(-1.4, 1.4) * 0.07;
        let quad = Quad {
            scale: Vec2::new(scale * player.facing * (1.0 + squash), scale * tall),
            turn: lean,
            color: Color::WHITE.alpha(blink),
            flash: (1.0 - player.since_hurt * 6.0).clamp(0.0, 1.0),
            ..Quad::at(place, 1.0)
        };
        layers.bodies.sprite(sprite, frame, quad);
        let (eye, color) = look::hero_eye(world.load.hero);
        let eye = eye - Vec2::new(sprite.width, sprite.height) / 2.0;
        let eye = place + Vec2::from_angle(lean).rotate(eye * quad.scale);
        let shine = [shape::LIGHT, 0.0, 0.0, 0.0];
        layers.air.shape(eye, Vec2::splat(9.0), 0.0, color.alpha(0.6 * blink), shine);

        if player.breath {
            let half = Vec2::splat(34.0);
            let middle = at - Vec2::new(0.0, 12.0);
            layers.air.shape(middle, half, 0.0, FAIENCE.alpha(0.7), [shape::BREATH, 0.0, 0.0, 0.0]);
        }
        draw_wounds(player, at, layers);
        if world.sunlight() > 0.0 && self.fx.chance(0.25) {
            self.fx.trail(at, SUN, 2.8, true);
        }
        if player.lotus > 0.0 && self.fx.chance(0.2) {
            self.fx.trail(at, STORM, 3.0, true);
        }
        if walking && self.fx.chance(0.16) {
            let dust = self.decor.look.dust.alpha(0.7);
            self.fx.trail(at + Vec2::new(0.0, 14.0), dust, 4.2, false);
        }
    }

    /// The linen between the mummy and its weapons, always behind both.
    fn draw_strips(&self, world: &World, blend: f32, player: Vec2, layers: &mut Layers) {
        let colors = look::hero_linen(world.load.hero);
        let shoulder = player - Vec2::new(0.0, 10.0);
        let alpha = if world.player.is_dashing() { 0.35 } else { 0.95 };
        for arm in &world.arms {
            let (_, size) = look::weapon(arm.weapon);
            if matches!(arm.weapon.def().pattern, Pattern::Orbit { .. }) {
                for at in world.orbit_of(arm, player) {
                    let handle = at - (at - player).normalize_or_zero() * size * 0.34;
                    let layer = &mut layers.bodies;
                    cloth::strip(layer, shoulder, handle, self.time, colors, alpha * 0.75);
                }
                continue;
            }
            let handle = arm_place(arm, blend) - Vec2::from_angle(arm.aim) * size * 0.40;
            cloth::strip(&mut layers.bodies, shoulder, handle, self.time, colors, alpha);
        }
    }

    fn draw_arm(&self, world: &World, arm: &Arm, blend: f32, player: Vec2, layers: &mut Layers) {
        let def = arm.weapon.def();
        let (sprite, size) = look::weapon(arm.weapon);
        let scale = size / sprite.width;
        let hidden = if world.player.is_dashing() { 0.35 } else { 1.0 };

        if matches!(def.pattern, Pattern::Orbit { .. }) {
            for at in world.orbit_of(arm, player) {
                let quad = Quad { turn: self.time * 5.0, ..Quad::at(at, scale) };
                layers.bodies.sprite(sprite, 0, quad);
                let half = Vec2::splat(30.0);
                layers.air.shape(at, half, 0.0, EMBER.alpha(0.6), [shape::LIGHT, 0.0, 0.0, 0.0]);
                layers.light(at, 130.0, SUN, 0.6);
            }
            return;
        }

        let at = arm_place(arm, blend);
        let dir = Vec2::from_angle(arm.aim);
        // A weapon that points left is mirrored, so that it never hangs upside down.
        let upright = if dir.x < 0.0 { -1.0 } else { 1.0 };
        let quad = Quad {
            scale: Vec2::new(scale, scale * upright),
            turn: arm.aim,
            color: Color::WHITE.alpha(hidden),
            flash: if arm.swing.is_some() { 0.18 } else { arm.recoil * 0.25 },
            ..Quad::at(at, 1.0)
        };
        layers.bodies.sprite(sprite, 0, quad);

        if let (Some(swing), Pattern::Sweep { arc, .. }) = (arm.swing, def.pattern) {
            let along = (swing.age / swing.span).clamp(0.0, 1.0);
            let turned = (1.0 - (1.0 - along).powi(2)) * arc;
            let half = Vec2::new(1.0, swing.side) * world.reach_of(arm);
            let color = look::god(def.god).mix(Color::WHITE, 0.35).alpha(0.75 * (1.2 - along));
            let trail = [shape::SWEEP, turned / TAU, 0.0, 0.0];
            layers.air.shape(player, half, arm.aim, color, trail);
            layers.light(at, 120.0, look::god(def.god), 0.35);
        }
    }

    // In the air

    fn draw_barque(&mut self, world: &World, blend: f32, layers: &mut Layers) {
        let barque = &world.barque;
        if !barque.is_here() {
            return;
        }
        let bob = (self.time * 1.7).sin() * 5.0;
        let at = barque.prev.lerp(barque.pos, blend) + Vec2::new(0.0, bob - 74.0);
        let glow = barque.glow.max(0.12);
        let scale = 190.0 / PROPS_BARQUE.width;
        let quad = Quad {
            scale: Vec2::new(scale * barque.heading(), scale),
            turn: (self.time * 1.1).sin() * 0.03,
            color: Color::WHITE.alpha(0.92 * glow),
            flash: 0.06,
            ..Quad::at(at, 1.0)
        };
        layers.sparks.sprite(PROPS_BARQUE, 0, quad);
        let disk = at - Vec2::new(0.0, 32.0 * scale);
        let color = SUN.alpha(0.55 * glow);
        layers.air.shape(disk, Vec2::splat(120.0), 0.0, color, [shape::LIGHT, 0.0, 0.0, 0.0]);
        if self.fx.chance(0.4) {
            self.fx.trail(at + Vec2::new(-60.0 * barque.heading(), 22.0), SUN, 3.0, true);
        }
    }

    fn draw_flying(&mut self, world: &World, blend: f32, layers: &mut Layers, view: &View) {
        for shot in &world.shots {
            let ground = shot.prev.lerp(shot.pos, blend);
            if !view.sees(ground, 60.0) {
                continue;
            }
            let drawing = look::shot(shot.look);
            let height = shot.height() * 90.0;
            let at = ground - Vec2::new(0.0, height);
            // Wide projectiles are drawn as wide as they hit.
            let grown = (shot.radius / 30.0).max(1.0);
            let size = if shot.radius > 22.0 { drawing.size * grown } else { drawing.size };
            let turn = match drawing.turning {
                Turning::Along => shot.vel.to_angle(),
                Turning::Spins(rate) => shot.age * rate * TAU,
                Turning::Upright => 0.0,
            };
            // Each spoken sign keeps its frame while it flies.
            let frame = (shot.radius * 7.0 + shot.launched() * 40.0) as usize;
            let fade = (shot.age * 14.0).min(1.0);
            let quad = Quad {
                turn,
                color: Color::WHITE.alpha(fade),
                glow: drawing.glow,
                flash: 0.08,
                ..Quad::at(at, size / drawing.sprite.height)
            };
            let tail = shot.vel * 0.034;
            if tail.length_squared() > 16.0 {
                let half = Vec2::new(tail.length() * 0.75, size * 0.17);
                let color = drawing.light.alpha(0.5);
                let ray = [shape::RAY, 0.35, 0.0, 0.0];
                layers.air.shape(at - tail * 0.6, half, shot.vel.to_angle(), color, ray);
            }
            layers.sparks.sprite(drawing.sprite, frame, quad);
            layers.light(at, size * 2.6, drawing.light, 0.42);
            if height > 0.0 {
                let half = Vec2::new(12.0, 5.0);
                let shade = [shape::DISC, 0.2, 0.0, 0.0];
                layers.ground.shape(ground, half, 0.0, INK.alpha(0.5), shade);
            }
        }
        for bolt in &world.bolts {
            let at = bolt.prev.lerp(bolt.pos, blend);
            if !view.sees(at, 40.0) {
                continue;
            }
            let (sprite, size, color) = look::bolt(bolt.look);
            let half = Vec2::splat(size * (0.86 + 0.1 * (self.time * 14.0).sin()));
            layers.air.shape(at, half, 0.0, color.alpha(0.75), [shape::LIGHT, 0.0, 0.0, 0.0]);
            let quad = Quad { turn: bolt.vel.to_angle(), ..Quad::at(at, size / sprite.height) };
            layers.sparks.sprite(sprite, 0, quad);
            layers.light(at, 74.0, color, 0.45);
        }
    }

    /// Shows the place that the ferryman talks about.
    fn draw_lesson(&mut self, world: &World, player: Vec2, layers: &mut Layers, view: &View) {
        let (Some(tutor), Some(at)) = (world.tutor(), world.lesson_target()) else { return };
        if tutor.lesson == Lesson::Walk {
            let beat = 1.0 + 0.05 * (self.time * 4.0).sin();
            let half = Vec2::splat(LIGHT_RADIUS * 1.25 * beat);
            layers.ground.shape(at, half, 0.0, SUN, [shape::SUNLIGHT, 0.0, 0.0, 0.0]);
            layers.light(at, 230.0, SUN, 1.1);
            if self.fx.chance(0.3) {
                self.fx.trail(at, SUN, 3.2, true);
            }
        }
        let bob = (self.time * 6.0).sin() * 5.0;
        if view.sees(at, -30.0) {
            draw_arrow(at - Vec2::new(0.0, 44.0 + bob), Vec2::Y, layers);
        } else {
            let dir = (at - player).normalize_or(Vec2::X);
            draw_arrow(player + dir * (104.0 + bob), dir, layers);
        }
    }

    fn draw_lights(&self, world: &World, player: Vec2, layers: &mut Layers, taste: &Taste) {
        let eclipse = world.eclipse.min(1.0);
        if !world.is_lost() {
            let breath = 1.0 + 0.03 * (self.time * 3.0).sin();
            let radius = 300.0 * breath * (1.0 - 0.35 * eclipse);
            let color = Color::rgb(0xff_dc_a4);
            layers.light(player - Vec2::new(0.0, 10.0), radius, color, 0.82);
            if world.sunlight() > 0.0 {
                layers.light(player, 210.0, SUN, 0.35);
            }
        }
        if world.barque.glow > 0.0 {
            let at = world.barque.pos;
            let radius = world.barque.radius * 1.9;
            layers.light(at, radius, SUN, 1.15 * world.barque.glow);
        }
        let lamp = 1.0 - 0.8 * eclipse;
        self.decor.lights(self.time, |at, radius, color, power| {
            layers.light(at, radius, color, power * lamp);
        });
        self.fx.draw_lights(layers, taste);
    }
}

/// Where a weapon is drawn: it jumps back a little when it fires.
fn arm_place(arm: &Arm, blend: f32) -> Vec2 {
    let kick = if arm.swing.is_some() { 0.0 } else { 7.0 * arm.recoil };
    arm.prev.lerp(arm.pos, blend) - Vec2::from_angle(arm.aim) * kick
}

/// Frame of a foe: its step, or its attack.
fn pose(foe: &Foe, step: f32) -> usize {
    let attacking = matches!(foe.mood, FoeMood::Windup | FoeMood::Act);
    // The second frame of these is an open mouth, a raised tail or lifted fists.
    let poses = matches!(foe.kind, FoeKind::Crocodile | FoeKind::JarMimic | FoeKind::Uraeus);
    if poses || foe.def().boss { usize::from(attacking) } else { step as usize % 2 }
}

fn draw_serpent(foe: &Foe, blend: f32, layers: &mut Layers) {
    let at = foe.prev.lerp(foe.pos, blend);
    let drawing = look::foe(foe.kind);
    let upright = if foe.aim.x < 0.0 { -1.0 } else { 1.0 };
    let last = foe.kind == FoeKind::ApepCoil && f32::from(foe.link) > 15.0;
    let sprite = if last { BOSSES_APEP_TAIL } else { drawing.sprite };
    // The body gets thin faster than it gets short, so that the coils still touch.
    let taper = if foe.kind == FoeKind::ApepCoil { foe.radius / foe.def().radius } else { 1.0 };
    let scale = drawing.size / sprite.height;
    let (length, height) = (scale * f32::midpoint(1.0, taper), scale * taper * upright);
    let spitting = foe.is_spitting();
    let quad = Quad {
        scale: Vec2::new(length, height),
        turn: foe.aim.to_angle(),
        flash: foe.flash * 0.6,
        ..Quad::at(at, 1.0)
    };
    layers.bodies.sprite(sprite, usize::from(spitting), quad);
    if foe.kind == FoeKind::Apep {
        let middle = Vec2::new(sprite.width, sprite.height) / 2.0;
        let eye = drawing.eyes[usize::from(spitting)];
        let offset = (eye - middle) * Vec2::new(scale, scale * upright);
        let eye = at + foe.aim.rotate(offset);
        layers.air.shape(eye, Vec2::splat(22.0), 0.0, POISON, [shape::LIGHT, 0.0, 0.0, 0.0]);
        layers.light(at, 260.0, POISON, 0.7);
    } else if foe.link.is_multiple_of(3) {
        layers.light(at, 120.0, POISON, 0.25);
    }
}

fn draw_servant(servant: &Servant, blend: f32, time: f32, layers: &mut Layers) {
    let (sprite, size, pace) = look::beast(servant.beast);
    let at = servant.prev.lerp(servant.pos, blend);
    let moving = servant.vel.length() > 20.0;
    let frame = if moving { (time * pace) as usize } else { 0 };
    let scale = size / sprite.height;
    let lunge = 1.0 + 0.22 * servant.lunge;
    let foot = 0.406 * size;
    let quad = Quad {
        scale: Vec2::new(scale * servant.facing * lunge, scale / lunge),
        color: Color::WHITE.alpha(0.94),
        flash: servant.lunge * 0.3,
        ..Quad::at(at + Vec2::new(0.0, 12.0 - foot), 1.0)
    };
    layers.bodies.sprite(sprite, frame, quad);
    layers.light(at, 90.0, FAIENCE, 0.4);
}

fn draw_mark(mark: &Mark, layers: &mut Layers) {
    let t = mark.age / mark.delay;
    let radius = mark.kind.def().radius * if mark.gilded { 2.3 } else { 1.7 };
    let color = if mark.gilded || mark.kind.def().boss { GOLD } else { CARNELIAN };
    let half = Vec2::new(radius, radius * 0.8);
    layers.ground.shape(mark.at, half, 0.0, color.alpha(0.85), [shape::MARK, t, 0.0, 0.0]);
}

fn draw_ring(ring: &Ring, layers: &mut Layers) {
    let width = 17.0;
    let outer = ring.radius + width;
    let fade = ((ring.limit - ring.radius) / 80.0).min(1.0);
    let fx = [
        shape::WAVE,
        f32::from(ring.gaps) / 255.0,
        Ring::GAP / TAU,
        (width / outer).clamp(0.0, 0.5),
    ];
    let half = Vec2::splat(outer);
    layers.ground.shape(ring.at, half, ring.turn, EMBER.alpha(0.95 * fade), fx);
}

/// The path of a rush, while the foe gets ready for it.
fn draw_charge(foe: &Foe, layers: &mut Layers) {
    let (length, windup) = match foe.kind {
        FoeKind::Crocodile => (340.0, 0.78),
        FoeKind::Jackal => (215.0, 0.38),
        FoeKind::SandWraith => (170.0, 0.45),
        _ if !foe.is_charging() => return,
        FoeKind::Ammit => (300.0, 0.55),
        FoeKind::RedHippo => (432.0, 0.7),
        FoeKind::Double => (206.0, 0.5),
        FoeKind::WalkingSerpent => (230.0, 0.6),
        _ => return,
    };
    // The next charge of a boss warns only briefly.
    let windup = if foe.def().boss && foe.link > 0 { windup * 0.6 } else { windup };
    if foe.mood == FoeMood::Windup {
        let half = Vec2::new(length * 0.5, foe.radius * 0.85);
        let at = foe.pos + foe.aim * length * 0.5;
        let near = (foe.clock / windup).min(1.0);
        let fx = [shape::CHARGE, near, 0.0, 0.0];
        layers.ground.shape(at, half, foe.aim.to_angle(), CARNELIAN, fx);
    }
}

/// Life of the mummy above its head, only while it matters.
fn draw_wounds(player: &Player, at: Vec2, layers: &mut Layers) {
    if player.health < player.max_health * 0.995 && player.since_hurt < 2.5 {
        let share = player.health / player.max_health;
        draw_bar(at - Vec2::new(0.0, 56.0), 40.0, share, layers);
    }
}

fn draw_bar(at: Vec2, width: f32, share: f32, layers: &mut Layers) {
    let (left, right) = (at - Vec2::new(width / 2.0, 0.0), at + Vec2::new(width / 2.0, 0.0));
    let filled = left.lerp(right, share.clamp(0.0, 1.0));
    let edge = Vec2::new(1.5, 0.0);
    layers.text.band(&[left - edge, right + edge], |_| 4.0, INK.alpha(0.85), 0.0);
    let color = if share < 0.35 { CARNELIAN } else { look::LINEN };
    layers.text.band(&[left, filled], |_| 2.3, color, 0.0);
}

/// A gold arrow head with its tip at a point.
fn draw_arrow(tip: Vec2, dir: Vec2, layers: &mut Layers) {
    let rim = dir * 5.0;
    layers.text.band(&[tip + rim, tip - dir * 30.0], |along| 20.0 * along, INK.alpha(0.9), 0.0);
    layers.text.band(&[tip, tip - dir * 26.0], |along| 14.0 * along, SUN, 0.0);
}

/// The pool of light under the sun boat.
fn draw_sunlight(world: &World, blend: f32, layers: &mut Layers) {
    let barque = &world.barque;
    if barque.glow > 0.0 {
        let at = barque.prev.lerp(barque.pos, blend);
        let half = Vec2::splat(barque.radius);
        let color = SUN.alpha(0.8 * barque.glow);
        layers.ground.shape(at, half, 0.0, color, [shape::SUNLIGHT, 0.0, 0.0, 0.0]);
    }
}
