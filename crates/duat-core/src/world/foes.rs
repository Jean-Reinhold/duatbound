//! Foes: their state, wounds, minds and deaths.

use glam::Vec2;

use super::arms::{Blow, turn_toward};
use super::hazards::{Threat, ThreatKind};
use super::shots::{BoltLook, Shot};
use super::{BurstKind, DT, Event, Healing, HitKind, Loot, World, player};
use crate::content::difficulties::DifficultyDef;
use crate::content::foes::{FoeDef, FoeKind, MAX_RADIUS};
use crate::content::heroes::Gift;
use crate::content::hours::{damage_scale, life_scale};
use crate::content::jars::Jar;
use crate::content::relics::Power;
use crate::content::weapons::{Inflict, ShotLook};

/// What a foe is doing. The renderer picks the pose from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Roam,
    /// Shows the player that an attack is coming.
    Windup,
    Act,
    Rest,
    /// Under the sand, inside a jar, or scattered to dust.
    Hidden,
}

#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub id: u32,
    pub kind: FoeKind,
    /// Gilded foes are larger, tougher, and carry a chest.
    pub gilded: bool,
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub radius: f32,
    pub mood: Mood,
    /// Seconds in the current mood.
    pub clock: f32,
    /// Direction or place of the current attack.
    pub aim: Vec2,
    /// Minus one or one.
    pub facing: f32,
    /// One right after a hit, then down to zero.
    pub flash: f32,
    pub age: f32,
    /// Shades: zero in the light, one in the dark.
    pub veil: f32,
    /// How high a leaping boss is, from zero to one.
    pub height: f32,
    /// Bosses below half life.
    pub raged: bool,
    /// Index of a coil behind the head of Apep.
    pub link: u8,
    pub burn_for: f32,
    pub poison: f32,
    pub slow_for: f32,
    pub held_for: f32,
    /// Seconds of the song of a priest.
    pub sung_for: f32,
    pub(super) damage: f32,
    pub(super) speed: f32,
    /// Attack that a boss chose, and how often it repeated it.
    pub(super) plan: u8,
    pub(super) count: u8,
    /// Its death already had all its effects.
    at_rest: bool,
    knock: Vec2,
    burn_rate: f32,
    poison_for: f32,
    slow: f32,
    tick: f32,
}

impl Foe {
    pub(super) fn new(
        id: u32,
        kind: FoeKind,
        at: Vec2,
        gilded: bool,
        hour: u8,
        difficulty: &DifficultyDef,
    ) -> Self {
        let def = kind.def();
        let life =
            def.life * life_scale(hour) * difficulty.foe_life * if gilded { 7.0 } else { 1.0 };
        Self {
            id,
            kind,
            gilded,
            pos: at,
            prev: at,
            vel: Vec2::ZERO,
            life,
            max_life: life,
            radius: def.radius * if gilded { 1.35 } else { 1.0 },
            mood: if kind == FoeKind::JarMimic { Mood::Hidden } else { Mood::Roam },
            clock: 0.0,
            aim: Vec2::X,
            facing: 1.0,
            flash: 0.0,
            age: 0.0,
            veil: 0.0,
            height: 0.0,
            raged: false,
            link: 0,
            burn_for: 0.0,
            poison: 0.0,
            slow_for: 0.0,
            held_for: 0.0,
            sung_for: 0.0,
            damage: def.damage
                * damage_scale(hour)
                * difficulty.foe_damage
                * if gilded { 1.4 } else { 1.0 },
            speed: def.speed * difficulty.foe_speed * if gilded { 1.06 } else { 1.0 },
            plan: 0,
            count: 0,
            at_rest: false,
            knock: Vec2::ZERO,
            burn_rate: 0.0,
            poison_for: 0.0,
            slow: 1.0,
            tick: 0.0,
        }
    }

    pub fn def(&self) -> &'static FoeDef {
        self.kind.def()
    }

    /// Weapons aim only at foes they can see.
    pub fn can_be_seen(&self) -> bool {
        self.life > 0.0 && self.mood != Mood::Hidden && self.veil < 0.5
    }

    /// Foes under the sand cannot be hit. A jar can.
    pub fn can_be_hit(&self) -> bool {
        self.life > 0.0 && (self.mood != Mood::Hidden || self.kind == FoeKind::JarMimic)
    }

    pub(super) fn go(&mut self, mood: Mood) {
        self.mood = mood;
        self.clock = 0.0;
    }

    /// Turns to a side without walking there.
    pub(super) fn face(&mut self, dir: Vec2) {
        self.facing = if dir.x < 0.0 { -1.0 } else { 1.0 };
    }

    /// A steady value from zero to one that differs between foes.
    fn quirk(&self) -> f32 {
        (self.id as f32 * 0.618_034).fract()
    }

    /// Eases the velocity toward the wanted one.
    pub(super) fn steer(&mut self, wanted: Vec2, grip: f32) {
        self.vel = self.vel.lerp(wanted, 1.0 - (-grip * DT).exp());
    }

    /// The side on which this foe walks around the player.
    pub(super) fn side(&self) -> f32 {
        if self.id.is_multiple_of(2) { 1.0 } else { -1.0 }
    }

    /// Stands still, then rushes in the direction it chose when it stopped.
    fn rush(&mut self, windup: f32, speed: f32, seconds: f32, rest: f32) {
        match self.mood {
            Mood::Windup => {
                self.steer(Vec2::ZERO, 14.0);
                self.face(self.aim);
                if self.clock >= windup {
                    self.go(Mood::Act);
                }
            }
            Mood::Act => {
                self.vel = self.aim * speed;
                if self.clock >= seconds {
                    self.go(Mood::Rest);
                }
            }
            Mood::Rest => {
                self.steer(Vec2::ZERO, 7.0);
                if self.clock >= rest {
                    self.go(Mood::Roam);
                }
            }
            Mood::Roam | Mood::Hidden => {}
        }
    }

    /// Walks to a comfortable distance and sidesteps there.
    pub(super) fn keep_range(&mut self, dir: Vec2, distance: f32, near: f32, far: f32) {
        let wanted = if distance > far {
            dir
        } else if distance < near {
            -dir
        } else {
            dir.perp() * self.side() * 0.45
        };
        self.steer(wanted * self.speed, 6.0);
    }

    fn is_common(&self) -> bool {
        !self.gilded && !self.def().boss
    }
}

impl World {
    pub(super) fn strike(&mut self, index: usize, blow: &Blow) {
        let mut index = index;
        let mut share = 1.0;
        let at = self.foes[index].pos;
        if self.foes[index].kind == FoeKind::ApepCoil {
            self.foes[index].flash = 1.0;
            let Some(head) = self.foes.iter().position(|foe| foe.kind == FoeKind::Apep) else {
                return;
            };
            index = head;
            share = 0.35;
        }
        if !self.foes[index].can_be_hit() {
            return;
        }
        let critical = blow.crit > 0.0 && self.rng.chance(blow.crit);
        let foe = &self.foes[index];
        let mut damage = blow.damage * share;
        if critical {
            damage *= blow.crit_factor;
        }
        if self.load.has(Power::Dominion) && (foe.slow_for > 0.0 || foe.held_for > 0.0) {
            damage *= 1.3;
        }
        if self.load.has(Power::BossBane) && !foe.is_common() {
            damage *= 1.25;
        }
        let kind = if critical { HitKind::Critical } else { HitKind::Blow };
        let twice =
            blow.slot.is_some() && self.load.jar(Jar::Qebehsenuef, 2) && self.rng.chance(1.0 / 8.0);
        for _ in 0..=u8::from(twice) {
            self.wound(index, damage, kind, at, blow.slot);
        }
        self.afflict(index, blow, damage);

        if blow.slot.is_some() {
            if blow.life_steal > 0.0 && self.steals_left >= 1.0 {
                self.steals_left -= 1.0;
                self.heal(blow.life_steal, Healing::LifeSteal);
            }
            if critical && self.load.jar(Jar::Duamutef, 1) && self.clocks.feast >= 3.0 {
                self.clocks.feast = 0.0;
                self.heal(1.0, Healing::Critical);
            }
        }
    }

    /// Knockback, fire, poison, slowness and ropes of one hit.
    fn afflict(&mut self, index: usize, blow: &Blow, damage: f32) {
        let charmer = self.load.gift() == Gift::Charmer && blow.slot.is_some();
        let tooth = self.load.has(Power::PoisonTouch) && blow.slot.is_some();
        let bitten =
            f32::from(u8::from(charmer)) + f32::from(u8::from(tooth && self.rng.chance(0.25)));
        let snared =
            blow.slot.is_some() && self.load.has(Power::Snare) && self.rng.chance(1.0 / 12.0);
        let long = if self.load.has(Power::LongFire) { 2.0 } else { 1.0 };

        let foe = &mut self.foes[index];
        // The shove is a speed that friction eats within a fraction of a second.
        foe.knock += blow.dir * blow.knock * 3.0 / foe.def().mass;
        if bitten > 0.0 {
            foe.poison = (foe.poison + bitten).min(MAX_POISON);
            foe.poison_for = 4.0;
        }
        if snared && foe.is_common() {
            foe.held_for = 1.0;
        }
        match blow.inflict {
            Some(Inflict::Burn(share)) => {
                foe.burn_rate = foe.burn_rate.max(damage * share / 2.0);
                foe.burn_for = foe.burn_for.max(2.0 * long);
            }
            Some(Inflict::Poison(stacks)) => {
                foe.poison = (foe.poison + stacks).min(MAX_POISON);
                foe.poison_for = 4.0;
            }
            Some(Inflict::Slow(factor, seconds)) => {
                let factor = if foe.def().boss { factor.midpoint(1.0) } else { factor };
                foe.slow = if foe.slow_for > 0.0 { foe.slow.min(factor) } else { factor };
                foe.slow_for = foe.slow_for.max(seconds);
            }
            None => {}
        }
    }

    fn wound(&mut self, index: usize, amount: f32, kind: HitKind, at: Vec2, slot: Option<u8>) {
        let devour = self.load.jar(Jar::Duamutef, 2);
        let foe = &mut self.foes[index];
        if foe.life <= 0.0 {
            return;
        }
        let dealt = amount.min(foe.life);
        foe.life -= amount;
        foe.flash = 1.0;
        if devour && foe.is_common() && foe.life < foe.max_life * 0.15 {
            foe.life = 0.0;
        }
        if let Some(slot) = slot {
            self.gains.damage[usize::from(slot)] += dealt;
        }
        if amount >= 0.5 {
            self.events.push(Event::Struck { at, amount, kind });
        }
    }

    pub(super) fn drive_foes(&mut self) {
        for index in 0..self.foes.len() {
            self.suffer(index);
            let mut foe = self.foes[index];
            if foe.life <= 0.0 {
                continue;
            }
            foe.age += DT;
            foe.clock += DT;
            foe.flash = (foe.flash - DT * 7.0).max(0.0);
            foe.sung_for = (foe.sung_for - DT).max(0.0);
            foe.held_for = (foe.held_for - DT).max(0.0);
            foe.slow_for = (foe.slow_for - DT).max(0.0);
            self.veil(&mut foe);
            if foe.held_for > 0.0 {
                foe.vel = Vec2::ZERO;
            } else {
                self.think(&mut foe);
            }
            self.shift(index, &mut foe);
            // Stored first, because a touch can set off a burst that hurts this foe.
            self.foes[index] = foe;
            self.touch(&foe);
        }
        if self.foes.iter().any(|foe| foe.kind == FoeKind::Apep) {
            self.drag_coils();
        }
    }

    /// Fire and poison.
    fn suffer(&mut self, index: usize) {
        let magic = self.magic();
        let foe = &mut self.foes[index];
        if foe.burn_for <= 0.0 && foe.poison <= 0.0 {
            return;
        }
        foe.burn_for -= DT;
        foe.poison_for -= DT;
        if foe.burn_for <= 0.0 {
            foe.burn_rate = 0.0;
        }
        if foe.poison_for <= 0.0 {
            foe.poison = 0.0;
        }
        foe.tick += DT;
        if foe.tick < 0.5 {
            return;
        }
        foe.tick = 0.0;
        let (fire, poison, at) = (foe.burn_rate * 0.5, foe.poison * POISON_BITE * magic, foe.pos);
        if fire > 0.0 {
            self.wound(index, fire, HitKind::Fire, at, None);
        }
        if poison > 0.0 {
            self.wound(index, poison, HitKind::Poison, at, None);
        }
    }

    /// Shades show themselves only in the light.
    fn veil(&self, foe: &mut Foe) {
        if foe.kind != FoeKind::Shade {
            return;
        }
        let near = foe.pos.distance(self.player.pos) < 128.0;
        let barque =
            self.barque.glow > 0.3 && foe.pos.distance(self.barque.pos) < self.barque.radius;
        let shown = near || barque || foe.flash > 0.0 || foe.burn_for > 0.0;
        let goal = if shown { 0.0 } else { 1.0 };
        foe.veil += (goal - foe.veil) * (1.0 - (-6.0 * DT).exp());
    }

    /// Moves a foe by its own will, by blows, and out of the way of others.
    fn shift(&mut self, index: usize, foe: &mut Foe) {
        let def = foe.def();
        let slow = if foe.slow_for > 0.0 { foe.slow } else { 1.0 };
        let sung = if foe.sung_for > 0.0 { 1.35 } else { 1.0 };
        let mut pace = slow * sung;
        let mut push = Vec2::ZERO;
        if !def.flies {
            if self.in_stream(foe.pos) {
                pace *= if foe.kind == FoeKind::Crocodile { 1.3 } else { 0.72 };
                push = self.stream_push(foe.pos);
            }
        } else if !def.boss {
            push = self.wind * 0.6;
        }
        foe.pos += (foe.vel * pace + foe.knock + push) * DT;
        foe.knock *= (-9.0 * DT).exp();
        if foe.vel.x.abs() > 6.0 && foe.mood != Mood::Windup {
            foe.facing = foe.vel.x.signum();
        }
        // Only the serpent is longer than the arena.
        if matches!(foe.kind, FoeKind::Apep | FoeKind::ApepCoil) {
            return;
        }
        if foe.mood != Mood::Act && foe.mood != Mood::Hidden {
            let mut aside = Vec2::ZERO;
            for other in self.grid.near(foe.pos, foe.radius + MAX_RADIUS) {
                if other == index {
                    continue;
                }
                let other = &self.foes[other];
                if other.def().flies != def.flies || other.mood == Mood::Hidden {
                    continue;
                }
                let away = foe.pos - other.pos;
                let room = (foe.radius + other.radius) * 0.85;
                let distance = away.length();
                if distance < room && distance > 0.01 {
                    let weight = other.def().mass / (other.def().mass + def.mass);
                    aside += away / distance * (room - distance) * weight;
                }
            }
            foe.pos += aside.clamp_length_max(3.0);
        }
        foe.pos = self.clamp(foe.pos, foe.radius * 0.7);
    }

    fn touch(&mut self, foe: &Foe) {
        let idle = foe.mood == Mood::Hidden || foe.held_for > 0.0;
        if idle || foe.height > 0.0 || foe.age < 0.25 {
            return;
        }
        let reach = foe.radius * 0.82 + player::RADIUS * 0.75;
        if foe.pos.distance_squared(self.player.pos) < reach * reach {
            self.hurt(foe.damage, foe.pos);
        }
    }

    fn think(&mut self, foe: &mut Foe) {
        let to = self.player.pos - foe.pos;
        let distance = to.length().max(1.0);
        let dir = to / distance;
        match foe.kind {
            FoeKind::Scarab | FoeKind::Shabti | FoeKind::Shade => {
                let wobble = Vec2::from_angle((foe.age * 3.0 + foe.quirk() * 9.0).sin() * 0.25);
                let pace = foe.speed * (0.9 + 0.2 * foe.quirk());
                foe.steer(dir.rotate(wobble) * pace, 8.0);
            }
            FoeKind::Locust => {
                let sway = (foe.age * 4.6 + foe.quirk() * 20.0).sin() * 0.95;
                foe.steer(dir.rotate(Vec2::from_angle(sway)) * foe.speed, 5.0);
            }
            FoeKind::BaBird => {
                // Turns slowly, so it overshoots and comes back in a loop.
                let heading = if foe.vel == Vec2::ZERO { dir } else { foe.vel };
                let angle = turn_toward(heading.to_angle(), dir.to_angle(), 2.3 * DT);
                foe.vel = Vec2::from_angle(angle) * foe.speed;
            }
            FoeKind::Asp => self.think_asp(foe, dir, distance),
            FoeKind::Jackal => self.think_jackal(foe, dir, distance),
            FoeKind::Scorpion => self.think_scorpion(foe, dir, distance),
            FoeKind::IbisScribe => self.think_scribe(foe, dir, distance),
            FoeKind::Crocodile => self.think_crocodile(foe, dir, distance),
            FoeKind::JarMimic => self.think_jar(foe, dir, distance),
            FoeKind::Guardian => self.think_guardian(foe, dir, distance),
            FoeKind::ApepPriest => self.think_priest(foe, dir, distance),
            FoeKind::SandWraith => self.think_wraith(foe, dir),
            FoeKind::Uraeus => self.think_uraeus(foe, dir, distance),
            FoeKind::GateBaboon => self.think_baboon(foe, dir, distance),
            FoeKind::RedHippo => self.think_hippo(foe, dir, distance),
            FoeKind::Double => self.think_double(foe, dir, distance),
            FoeKind::WalkingSerpent => self.think_serpent(foe, dir, distance),
            FoeKind::Colossus => self.think_colossus(foe, dir),
            FoeKind::BlackSun => self.think_black_sun(foe, dir, distance),
            FoeKind::Khamsin => self.think_khamsin(foe, dir, distance),
            FoeKind::ScorpionQueen => self.think_queen(foe, dir, distance),
            FoeKind::LastOarsman => self.think_oarsman(foe, dir, distance),
            FoeKind::Drowned => self.think_drowned(foe, dir, distance),
            FoeKind::PitKeeper => self.think_pit_keeper(foe, dir, distance),
            FoeKind::Ammit => self.think_ammit(foe, dir, distance),
            FoeKind::Apep => self.think_apep(foe, dir, distance),
            FoeKind::ApepCoil => {}
        }
    }

    pub(super) fn warn(&mut self, foe: &Foe) {
        self.events.push(Event::Warned { kind: foe.kind, at: foe.pos });
    }

    fn think_asp(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        if foe.mood != Mood::Roam {
            foe.rush(0.45, 370.0, 0.36, 0.7);
            return;
        }
        let sway = Vec2::from_angle((foe.age * 7.0 + foe.quirk() * 9.0).sin() * 0.6);
        foe.steer(dir.rotate(sway) * foe.speed, 8.0);
        if distance < 175.0 && foe.clock > 0.8 {
            foe.aim = dir;
            foe.go(Mood::Windup);
            self.warn(foe);
        }
    }

    fn think_jackal(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        if foe.mood != Mood::Roam {
            foe.rush(0.38, 430.0, 0.5, 0.55);
            return;
        }
        let closing = ((distance - 185.0) / 90.0).clamp(-1.0, 1.0);
        let wanted = (dir * closing + dir.perp() * foe.side() * 0.9).normalize_or_zero();
        foe.steer(wanted * foe.speed, 6.0);
        if distance < 250.0 && foe.clock > 1.2 + 1.6 * foe.quirk() {
            foe.aim = dir;
            foe.go(Mood::Windup);
            self.warn(foe);
        }
    }

    /// Looses an even fan of bolts around the aim of the foe.
    pub(super) fn fan(&mut self, foe: &Foe, look: BoltLook, count: u8, spread: f32, speed: f32) {
        self.events.push(Event::FoeShot { kind: foe.kind, at: foe.pos });
        let middle = foe.aim.to_angle();
        for index in 0..count {
            let share = if count > 1 { f32::from(index) / f32::from(count - 1) - 0.5 } else { 0.0 };
            self.shoot(look, foe.pos, middle + share * spread, speed, foe.damage);
        }
    }

    fn think_scorpion(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                if foe.clock >= 0.42 {
                    foe.aim = dir;
                    let count = if self.hour >= 8 { 3 } else { 1 };
                    self.fan(foe, BoltLook::Sting, count, 0.5, 225.0);
                    foe.go(Mood::Roam);
                }
            }
            _ => {
                foe.keep_range(dir, distance, 150.0, 235.0);
                if distance < 330.0 && foe.clock > 2.2 + foe.quirk() {
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
        }
    }

    fn think_scribe(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                if foe.clock >= 0.6 {
                    foe.aim = dir;
                    self.fan(foe, BoltLook::Glyph, 3, 0.62, 180.0);
                    foe.go(Mood::Roam);
                }
            }
            _ => {
                foe.keep_range(dir, distance, 220.0, 310.0);
                if distance < 390.0 && foe.clock > 2.4 + foe.quirk() {
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
        }
    }

    fn think_crocodile(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        if foe.mood != Mood::Roam {
            foe.rush(0.78, 460.0, 0.72, 1.05);
            return;
        }
        foe.steer(dir * foe.speed, 5.0);
        if distance < 310.0 && foe.clock > 1.4 {
            foe.aim = dir;
            foe.go(Mood::Windup);
            self.warn(foe);
        }
    }

    fn think_jar(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Hidden => {
                foe.vel = Vec2::ZERO;
                if distance < 150.0 || foe.age > 5.0 || foe.flash > 0.0 {
                    foe.aim = dir;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Roam => {
                foe.aim = dir;
                foe.go(Mood::Windup);
            }
            Mood::Windup | Mood::Act | Mood::Rest => foe.rush(0.34, 330.0, 0.36, 0.42),
        }
    }

    fn think_guardian(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Windup => {
                foe.vel = Vec2::ZERO;
                if foe.clock >= 0.95 {
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest => {
                foe.vel = Vec2::ZERO;
                if foe.clock >= 1.0 {
                    foe.go(Mood::Roam);
                }
            }
            _ => {
                foe.steer(dir * foe.speed, 5.0);
                if distance < foe.radius + 82.0 && foe.clock > 0.7 {
                    foe.go(Mood::Windup);
                    foe.face(dir);
                    self.warn(foe);
                    self.threaten(Threat {
                        kind: ThreatKind::Slam,
                        at: foe.pos + dir * 34.0,
                        radius: 72.0 + foe.radius,
                        age: 0.0,
                        delay: 0.95,
                        damage: foe.damage * 1.2,
                    });
                }
            }
        }
    }

    fn think_priest(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                if foe.clock >= 0.9 {
                    foe.go(Mood::Roam);
                    for other in &mut self.foes {
                        if other.id != foe.id && other.pos.distance(foe.pos) < 250.0 {
                            other.sung_for = 4.0;
                        }
                    }
                    for _ in 0..2 {
                        let at = foe.pos + self.rng.ring(40.0, 80.0);
                        let at = self.clamp(at, 26.0);
                        self.mark(FoeKind::Asp, at, false);
                    }
                }
            }
            _ => {
                foe.keep_range(dir, distance, 260.0, 350.0);
                if foe.clock > 4.0 + foe.quirk() {
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
        }
    }

    fn think_wraith(&mut self, foe: &mut Foe, dir: Vec2) {
        match foe.mood {
            Mood::Hidden => {
                foe.vel = Vec2::ZERO;
                if foe.clock >= 0.55 {
                    let at = self.player.pos + self.rng.ring(135.0, 180.0);
                    foe.pos = self.clamp(at, 24.0);
                    foe.prev = foe.pos;
                    foe.aim = (self.player.pos - foe.pos).normalize_or(Vec2::X);
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Roam => {
                foe.steer(dir * foe.speed, 4.0);
                if foe.clock > 1.9 + foe.quirk() {
                    foe.go(Mood::Hidden);
                }
            }
            Mood::Windup | Mood::Act | Mood::Rest => foe.rush(0.45, 430.0, 0.38, 0.35),
        }
    }

    fn think_uraeus(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        match foe.mood {
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                if foe.clock >= 0.5 {
                    foe.go(Mood::Roam);
                    let ahead = self.player.pos + self.player.vel * 0.45;
                    let at = self.clamp(ahead, 20.0);
                    self.events.push(Event::FoeShot { kind: foe.kind, at: foe.pos });
                    self.threaten(Threat {
                        kind: ThreatKind::Fire,
                        at,
                        radius: 54.0,
                        age: 0.0,
                        delay: 0.95,
                        damage: foe.damage,
                    });
                }
            }
            _ => {
                foe.keep_range(dir, distance, 190.0, 290.0);
                if distance < 380.0 && foe.clock > 2.3 + foe.quirk() {
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
        }
    }

    /// The dead keep their place until all of them are at rest: the grid knows
    /// foes by index, and a death can set off a burst that needs the grid.
    pub(super) fn bury_the_slain(&mut self) {
        while let Some(index) = self.foes.iter().position(|foe| foe.life <= 0.0 && !foe.at_rest) {
            self.foes[index].at_rest = true;
            let foe = self.foes[index];
            self.lay_to_rest(&foe);
            if self.phase != super::Phase::Fight {
                return;
            }
        }
        self.foes.retain(|foe| foe.life > 0.0);
    }

    fn lay_to_rest(&mut self, foe: &Foe) {
        let def = foe.def();
        let boss = def.boss;
        self.gains.slain += 1;
        match self.gains.foes.iter_mut().find(|(kind, _)| *kind == foe.kind) {
            Some((_, count)) => *count += 1,
            None => self.gains.foes.push((foe.kind, 1)),
        }
        // Later foes teach more, so that levels keep coming.
        let lesson = 1.0 + 0.06 * (f32::from(self.hour) - 1.0);
        self.gains.ka += def.ka * lesson * self.worth(foe) * if foe.gilded { 6.0 } else { 1.0 };
        self.drop_spoils(foe);
        if boss {
            self.events.push(Event::BossFalls { kind: foe.kind, at: foe.pos });
            if foe.kind == FoeKind::Ammit {
                self.gains.ammit_slain = true;
                self.drop_loot(Loot::Chest, foe.pos);
            } else {
                if foe.kind != FoeKind::Apep {
                    self.drop_loot(Loot::Chest, foe.pos);
                }
                self.end_hour();
            }
            return;
        }
        self.events.push(Event::Slain {
            kind: foe.kind,
            at: foe.pos,
            radius: foe.radius,
            gilded: foe.gilded,
        });
        if foe.kind == FoeKind::JarMimic {
            self.scatter_shards(foe.pos, foe.damage * 0.8);
        }
        self.reap(foe);
    }

    /// Where more foes come, each of them gives less. A crowd is a danger and not
    /// an income.
    fn worth(&self, foe: &Foe) -> f32 {
        if foe.def().boss { 1.0 } else { 1.0 / self.difficulty.spawn_rate }
    }

    fn drop_spoils(&mut self, foe: &Foe) {
        let fortune = self.load.stats.luck_factor();
        let thief = if self.load.gift() == Gift::Thief { 1.25 } else { 1.0 };
        let gilded = if foe.gilded { 5.0 } else { 1.0 };
        let expected = foe.def().gold * fortune * thief * gilded * self.worth(foe);
        let extra = self.rng.chance(expected.fract());
        self.drop_gold(expected as i32 + i32::from(extra), foe.pos);
        if foe.gilded || self.rng.chance(0.0025 * fortune) {
            self.drop_loot(Loot::Chest, foe.pos);
        }
        if self.rng.chance(0.008 * fortune.sqrt()) {
            self.drop_loot(Loot::Bread, foe.pos);
        }
    }

    /// Powers that act when a foe dies.
    fn reap(&mut self, foe: &Foe) {
        if self.load.has(Power::GraveBurst) && self.rng.chance(1.0 / 6.0) {
            let damage = (foe.max_life * 0.3).max(6.0) * self.strength().sqrt();
            self.burst(BurstKind::Grave, foe.pos, 78.0 * self.range(), damage, 120.0);
        }
        if foe.poison > 0.0 {
            if self.load.has(Power::PoisonBurst) {
                let at = foe.pos;
                let radius = 88.0 * self.range();
                self.events.push(Event::Burst { kind: BurstKind::Poison, at, radius });
                let mut blow = Blow::plain((4.0 + f32::from(self.hour)) * self.magic(), 40.0);
                blow.inflict = Some(Inflict::Poison(3.0));
                for index in self.foes_within(at, radius) {
                    self.strike(index, &blow);
                }
            }
            if self.load.gift() == Gift::Charmer
                && let Some(next) = self.nearest_foe(foe.pos, foe.pos, 200.0)
            {
                let next = &mut self.foes[next];
                next.poison = (next.poison + foe.poison).min(MAX_POISON);
                next.poison_for = 4.0;
            }
        }
        if self.load.has(Power::KhepriSwarm) && self.rng.chance(1.0 / 7.0) {
            let damage = (9.0 + 2.4 * f32::from(self.hour)) * self.strength();
            let aim = self.rng.angle();
            let mut shot = Shot::bare(ShotLook::Scarab, foe.pos, aim, 330.0, damage);
            shot.homing = 9.0;
            shot.life = 2.2;
            shot.pierce = 2;
            self.shots.push(shot);
        }
        if self.load.has(Power::FallenStar) && self.gains.slain.is_multiple_of(20) {
            let at = match self.random_foe(self.player.pos, 420.0) {
                Some(index) => self.foes[index].pos,
                None => foe.pos,
            };
            let damage = (26.0 + 6.0 * f32::from(self.hour)) * self.magic();
            self.burst(BurstKind::Star, at, 150.0 * self.range(), damage, 200.0);
        }
    }
}

const MAX_POISON: f32 = 12.0;

/// Damage of one stack every half second, before Magic.
const POISON_BITE: f32 = 0.7;
