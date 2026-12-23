//! The bosses. Each has its own file with its attacks. This one holds what they
//! share. All of them get faster below half life.

mod ammit;
mod apep;
mod colossus;
mod queen;

use std::f32::consts::PI;

use glam::Vec2;

use super::foes::Foe;
use super::hazards::{Threat, ThreatKind};
use super::{DT, Event, World};

/// Age at which a boss loses its patience, however healthy it is.
const RAGE_SECONDS: f32 = 45.0;

/// Seconds a boss spends in the air when it leaps.
const LEAP_SECONDS: f32 = 0.85;

impl World {
    /// Seconds a boss waits, shorter on higher difficulties and in rage.
    fn patience(&self, foe: &Foe, seconds: f32) -> f32 {
        seconds * self.difficulty.boss_patience * if foe.raged { 0.7 } else { 1.0 }
    }

    /// A boss rages below half life, or when the fight takes too long.
    fn stir(&mut self, foe: &mut Foe) {
        if !foe.raged && (foe.life < foe.max_life * 0.5 || foe.age > RAGE_SECONDS) {
            foe.raged = true;
            self.events.push(Event::BossRages(foe.kind));
        }
    }

    /// A blow on a marked circle.
    fn slam(&mut self, at: Vec2, radius: f32, delay: f32, damage: f32) {
        self.threaten(Threat { kind: ThreatKind::Slam, at, radius, age: 0.0, delay, damage });
    }

    /// Aims a leap a little ahead of the mummy and marks the place.
    fn mark_leap(&mut self, foe: &mut Foe, radius: f32) {
        foe.aim = self.clamp(self.player.pos + self.player.vel * 0.3, 60.0);
        self.slam(foe.aim, radius, LEAP_SECONDS, foe.damage * 1.3);
    }
}

impl Foe {
    /// Flies to the place it aims at. Returns true when it lands.
    fn leap(&mut self) -> bool {
        let left = (LEAP_SECONDS - self.clock).max(DT);
        self.vel = (self.aim - self.pos) / left.max(0.05);
        self.height = (self.clock / LEAP_SECONDS * PI).sin().max(0.0);
        if self.clock < LEAP_SECONDS {
            return false;
        }
        self.vel = Vec2::ZERO;
        self.height = 0.0;
        true
    }
}
