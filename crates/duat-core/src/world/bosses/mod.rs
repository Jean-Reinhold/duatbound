//! The bosses. Each has its own file with its attacks. This one holds what they
//! share. All of them get faster below half life.

mod ammit;
mod apep;
mod black_sun;
mod colossus;
mod double;
mod drowned;
mod gate_baboon;
mod khamsin;
mod last_oarsman;
mod pit_keeper;
mod queen;
mod red_hippo;
mod walking_serpent;

use std::f32::consts::{PI, TAU};

use glam::Vec2;

use super::foes::{Foe, Mood};
use super::hazards::{Threat, ThreatKind};
use super::shots::BoltLook;
use super::{DT, Event, World};
use crate::content::foes::FoeKind;

/// Age at which a boss loses its patience, however healthy it is.
const RAGE_SECONDS: f32 = 45.0;

/// Seconds a boss spends in the air when it leaps.
const LEAP_SECONDS: f32 = 0.85;

/// How a boss spends the time around its attacks.
struct Rhythm {
    /// Seconds it walks before the next attack.
    walk: f32,
    /// Seconds of warning before an attack.
    warning: f32,
    /// Seconds it stands still after an attack.
    rest: f32,
    /// It walks closer from beyond the second distance, and away from within the first.
    range: (f32, f32),
    /// Its attacks in their order, again and again.
    attacks: &'static [u8],
}

/// Runs one step of an attack. The last argument points to the mummy. Returns
/// true when the attack is over.
type Attack = fn(&mut World, &mut Foe, Vec2) -> bool;

impl World {
    /// Walks, warns, attacks and rests.
    fn dance(&mut self, foe: &mut Foe, rhythm: &Rhythm, dir: Vec2, distance: f32, attack: Attack) {
        self.stir(foe);
        match foe.mood {
            Mood::Roam => {
                foe.keep_range(dir, distance, rhythm.range.0, rhythm.range.1);
                if foe.clock > self.patience(foe, rhythm.walk) {
                    let turn = usize::from(foe.count) % rhythm.attacks.len();
                    foe.plan = rhythm.attacks[turn];
                    foe.count = foe.count.wrapping_add(1);
                    foe.link = 0;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                // An attack that goes on with another one warns only briefly.
                let warning = rhythm.warning * if foe.link > 0 { 0.6 } else { 1.0 };
                // The aim is final early, so that there is time to leave.
                if foe.clock < warning * 0.6 {
                    foe.aim = dir;
                    foe.face(dir);
                }
                if foe.clock >= warning {
                    foe.go(Mood::Act);
                }
            }
            Mood::Act | Mood::Hidden => {
                if attack(self, foe, dir) {
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest => {
                foe.steer(Vec2::ZERO, 8.0);
                if foe.clock > self.patience(foe, rhythm.rest) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }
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

    /// Leaps on the mummy several times in a row. Returns true after the last one.
    fn leap_at_mummy(&mut self, foe: &mut Foe, radius: f32, times: u8) -> bool {
        if foe.height == 0.0 {
            self.mark_leap(foe, radius);
        }
        if foe.leap() {
            foe.link += 1;
            foe.clock = 0.0;
        }
        foe.link >= times
    }

    /// Runs along its aim, several times in a row. Returns true after the last one.
    fn charge(&mut self, foe: &mut Foe, speed: f32, seconds: f32, times: u8) -> bool {
        foe.vel = foe.aim * speed;
        if foe.clock < seconds {
            return false;
        }
        foe.link += 1;
        if foe.link < times {
            foe.go(Mood::Windup);
            self.warn(foe);
        }
        foe.link >= times
    }

    /// Bolts in all directions, evenly spread. The first one flies at `turn`.
    fn radiate(&mut self, foe: &Foe, look: BoltLook, count: u8, turn: f32, speed: f32) {
        self.events.push(Event::FoeShot { kind: foe.kind, at: foe.pos });
        for index in 0..count {
            let aim = turn + f32::from(index) * TAU / f32::from(count);
            self.shoot(look, foe.pos, aim, speed, foe.damage);
        }
    }

    /// Fire that bursts out of a marked circle and stays for a while.
    fn ignite(&mut self, at: Vec2, radius: f32, delay: f32, damage: f32) {
        let at = self.clamp(at, 20.0);
        self.threaten(Threat { kind: ThreatKind::Fire, at, radius, age: 0.0, delay, damage });
    }

    /// Calls common foes to the side of a boss.
    fn call_escort(&mut self, foe: &Foe, kind: FoeKind, count: u8) {
        for _ in 0..count {
            let at = foe.pos + self.rng.ring(70.0, 150.0);
            let at = self.clamp(at, 30.0);
            self.mark(kind, at, false);
        }
    }
}

impl Foe {
    /// The boss gets ready to run in a straight line, and not for anything else.
    pub fn is_charging(&self) -> bool {
        matches!(
            (self.kind, self.plan),
            (FoeKind::Ammit, ammit::CHARGE)
                | (FoeKind::RedHippo, red_hippo::CHARGE)
                | (FoeKind::Double, double::DASH)
                | (FoeKind::WalkingSerpent, walking_serpent::BITE)
        )
    }

    /// True once for every beat of an attack. `link` counts the beats.
    fn beat(&mut self, gap: f32) -> bool {
        let due = self.clock >= f32::from(self.link) * gap;
        self.link += u8::from(due);
        due
    }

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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::content::heroes::HeroId;
    use crate::content::weapons::WeaponId;
    use crate::rng::Rng;
    use crate::run::Run;
    use crate::stats::Stat;
    use crate::world::Input;

    /// An empty arena with one boss and a mummy that cannot die.
    fn duel(kind: FoeKind) -> World {
        let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, 1);
        run.learned[Stat::Health] = 1e6;
        run.learned[Stat::Strength] = -100.0;
        let mut world = World::new(6, 0, run.loadout(), false, Rng::new(kind as u64));
        world.spawner = super::super::spawner::Spawner::asleep();
        world.summon(kind);
        world
    }

    #[test]
    fn every_boss_uses_all_its_attacks_and_can_be_fought() {
        let bosses = FoeKind::ALL.iter().filter(|kind| kind.def().boss);
        for &kind in bosses.filter(|kind| **kind != FoeKind::ApepCoil) {
            let mut world = duel(kind);
            let mut plans = BTreeSet::new();
            let mut open = 0;
            let steps = 60 * 44;
            for _ in 0..steps {
                world.step(Input::default());
                let Some(boss) = world.boss() else { continue };
                assert!(boss.pos.is_finite(), "{kind:?} left the world");
                let far = boss.pos.abs() - world.half;
                assert!(far.max_element() < 320.0, "{kind:?} left the arena: {}", boss.pos);
                plans.insert(boss.plan);
                open += u32::from(boss.can_be_seen());
            }
            assert!(plans.len() >= 2, "{kind:?} only has the attacks {plans:?}");
            assert!(world.gains.health_lost > 0.0, "{kind:?} never hits a mummy that sleeps");
            assert!(open > steps / 2, "{kind:?} can be seen in {open} of {steps} steps");
        }
    }
}
