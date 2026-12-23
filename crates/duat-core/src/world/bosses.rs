//! The four great foes. Each repeats a short set of attacks and gets faster
//! below half life.

use std::f32::consts::{PI, TAU};

use glam::Vec2;

use super::arms::turn_toward;
use super::foes::{Foe, Mood};
use super::hazards::{Threat, ThreatKind};
use super::shots::BoltLook;
use super::{DT, Event, World};
use crate::content::foes::FoeKind;

pub const COILS: u8 = 17;

/// Distance between two coils along the path of the head.
const COIL_GAP: f32 = 33.0;
/// Distance between two stored points of the path.
const TRAIL_GAP: f32 = 6.0;

impl World {
    /// Seconds a boss waits, shorter on higher difficulties and in rage.
    fn patience(&self, foe: &Foe, seconds: f32) -> f32 {
        seconds * self.difficulty.boss_patience * if foe.raged { 0.7 } else { 1.0 }
    }

    fn rage_at_half(&mut self, foe: &mut Foe) {
        if !foe.raged && foe.life < foe.max_life * 0.5 {
            foe.raged = true;
            self.events.push(Event::BossRages(foe.kind));
        }
    }

    fn face(foe: &mut Foe, dir: Vec2) {
        foe.facing = if dir.x < 0.0 { -1.0 } else { 1.0 };
    }

    pub(super) fn think_colossus(&mut self, foe: &mut Foe, dir: Vec2) {
        const LEAP: u8 = 0;
        const FISTS: u8 = 1;
        const CALL: u8 = 2;
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                foe.steer(dir * foe.speed, 5.0);
                if foe.clock > self.patience(foe, 1.5) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = if foe.count.is_multiple_of(4) {
                        CALL
                    } else {
                        self.rng.pick(&[LEAP, FISTS])
                    };
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                Self::face(foe, dir);
                if foe.clock < 0.6 {
                    return;
                }
                match foe.plan {
                    LEAP => {
                        foe.aim = self.clamp(self.player.pos + self.player.vel * 0.3, 60.0);
                        self.threaten(Threat {
                            kind: ThreatKind::Slam,
                            at: foe.aim,
                            radius: 118.0,
                            age: 0.0,
                            delay: LEAP_SECONDS,
                            damage: foe.damage * 1.3,
                        });
                        foe.go(Mood::Act);
                    }
                    FISTS => {
                        self.drop_fists(foe, dir);
                        foe.go(Mood::Rest);
                    }
                    _ => {
                        for _ in 0..if foe.raged { 5 } else { 3 } {
                            let at = foe.pos + self.rng.ring(90.0, 170.0);
                            let at = self.clamp(at, 30.0);
                            self.mark(FoeKind::Shabti, at, false);
                        }
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                let left = (LEAP_SECONDS - foe.clock).max(DT);
                foe.vel = (foe.aim - foe.pos) / left.max(0.05);
                if foe.clock >= LEAP_SECONDS {
                    foe.vel = Vec2::ZERO;
                    let gaps = if foe.raged { 2 } else { 3 };
                    self.send_ring(foe.pos, foe.damage, gaps);
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest | Mood::Hidden => {
                foe.steer(Vec2::ZERO, 10.0);
                if foe.clock > self.patience(foe, 0.95) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }

    /// A line of blows that runs from the Colossus past the mummy.
    fn drop_fists(&mut self, foe: &Foe, dir: Vec2) {
        let lines: &[f32] = if foe.raged { &[-0.42, 0.0, 0.42] } else { &[0.0] };
        for &turn in lines {
            let dir = dir.rotate(Vec2::from_angle(turn));
            for index in 0..6 {
                let along = 88.0 + index as f32 * 78.0;
                self.threaten(Threat {
                    kind: ThreatKind::Slam,
                    at: self.clamp(foe.pos + dir * along, 0.0),
                    radius: 50.0,
                    age: 0.0,
                    delay: 0.5 + index as f32 * 0.12,
                    damage: foe.damage,
                });
            }
        }
    }

    pub(super) fn think_queen(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        const VOLLEY: u8 = 0;
        const BURROW: u8 = 1;
        const BROOD: u8 = 2;
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                let closing = ((distance - 235.0) / 80.0).clamp(-1.0, 1.0);
                let side = if foe.count.is_multiple_of(2) { 1.0 } else { -1.0 };
                let wanted = (dir * closing + dir.perp() * side).normalize_or_zero();
                foe.steer(wanted * foe.speed, 6.0);
                if foe.clock > self.patience(foe, 1.4) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = foe.count % 3;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                Self::face(foe, dir);
                if foe.clock < 0.5 {
                    return;
                }
                match foe.plan {
                    VOLLEY => {
                        foe.link = 0;
                        foe.go(Mood::Act);
                    }
                    BURROW => {
                        foe.link = 0;
                        foe.go(Mood::Hidden);
                    }
                    _ => {
                        debug_assert_eq!(foe.plan, BROOD);
                        for _ in 0..if foe.raged { 5 } else { 3 } {
                            let at = foe.pos + self.rng.ring(60.0, 130.0);
                            let at = self.clamp(at, 30.0);
                            self.mark(FoeKind::Scorpion, at, false);
                        }
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                // `link` counts the fans of this volley.
                foe.steer(Vec2::ZERO, 12.0);
                Self::face(foe, dir);
                let fans = if foe.raged { 4 } else { 3 };
                if foe.clock >= f32::from(foe.link) * 0.34 {
                    foe.aim = dir;
                    let count = 6 + foe.link % 2;
                    self.fan(foe, BoltLook::Poison, count, 1.35, 215.0);
                    foe.link += 1;
                    if foe.link >= fans {
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Hidden => {
                foe.vel = Vec2::ZERO;
                if foe.link == 0 && foe.clock >= 0.7 {
                    foe.link = 1;
                    foe.aim = self.clamp(self.player.pos + self.player.vel * 0.25, 50.0);
                    self.threaten(Threat {
                        kind: ThreatKind::Emerge,
                        at: foe.aim,
                        radius: 98.0,
                        age: 0.0,
                        delay: 0.62,
                        damage: foe.damage * 1.2,
                    });
                }
                if foe.clock >= 1.32 {
                    foe.pos = foe.aim;
                    foe.prev = foe.pos;
                    let count = if foe.raged { 16 } else { 10 };
                    self.fan(foe, BoltLook::Poison, count, TAU, 175.0);
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest => {
                foe.steer(Vec2::ZERO, 10.0);
                if foe.clock > self.patience(foe, 0.8) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }

    pub(super) fn think_ammit(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        const CHARGE: u8 = AMMIT_CHARGE;
        const INHALE: u8 = 1;
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                foe.steer(dir * foe.speed, 6.0);
                if foe.clock > self.patience(foe, 1.3) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = if foe.count.is_multiple_of(2) { INHALE } else { CHARGE };
                    foe.link = 0;
                    foe.aim = dir;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 14.0);
                Self::face(foe, dir);
                // The first charge gives more warning than the next two.
                let wait = if foe.plan == CHARGE && foe.link > 0 { 0.36 } else { 0.55 };
                if foe.clock < wait * 0.6 {
                    foe.aim = dir;
                }
                if foe.clock >= wait {
                    foe.go(Mood::Act);
                }
            }
            Mood::Act if foe.plan == CHARGE => {
                foe.vel = foe.aim * 560.0;
                if foe.clock >= 0.5 {
                    foe.link += 1;
                    let charges = if foe.raged { 4 } else { 3 };
                    if foe.link < charges {
                        foe.aim = dir;
                        foe.go(Mood::Windup);
                        self.warn(foe);
                    } else {
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                // She breathes in, and the mummy slides toward her mouth.
                foe.vel = Vec2::ZERO;
                Self::face(foe, dir);
                if distance < 420.0 && !self.player.is_dashing() {
                    let pull = if foe.raged { 150.0 } else { 125.0 };
                    self.player.pos -= dir * pull * DT;
                }
                if foe.clock >= 1.15 {
                    self.threaten(Threat {
                        kind: ThreatKind::Jaws,
                        at: foe.pos,
                        radius: 122.0,
                        age: 0.0,
                        delay: 0.45,
                        damage: foe.damage * 1.5,
                    });
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest | Mood::Hidden => {
                foe.steer(Vec2::ZERO, 8.0);
                if foe.clock > self.patience(foe, 1.1) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }

    pub(super) fn think_apep(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        const HUNT: u8 = 0;
        const SPIT: u8 = APEP_SPIT;
        const COIL: u8 = 2;
        const SWALLOW: u8 = 3;
        const ORDER: [u8; 6] = [HUNT, SPIT, COIL, HUNT, SWALLOW, SPIT];
        self.rage_at_half(foe);
        if foe.age <= DT * 1.5 {
            foe.aim = dir;
        }
        let seconds = match foe.plan {
            HUNT => 4.0,
            SPIT => 2.6,
            COIL => 4.6,
            _ => 1.2,
        };
        if foe.clock > seconds {
            foe.count = foe.count.wrapping_add(1);
            foe.plan = ORDER[usize::from(foe.count) % ORDER.len()];
            foe.link = 0;
            foe.go(Mood::Roam);
            self.warn(foe);
            if foe.plan == SWALLOW {
                self.eclipse = 5.0;
                self.events.push(Event::Eclipse);
                for _ in 0..if foe.raged { 5 } else { 3 } {
                    let at = self.place(200.0, 420.0);
                    self.mark(FoeKind::Shade, at, false);
                }
            }
        }

        let rage = if foe.raged { 1.18 } else { 1.0 };
        let (wanted, speed, turn) = match foe.plan {
            COIL => {
                // Runs a circle around the mummy that closes in.
                let radius = 300.0 - 34.0 * foe.clock;
                let inward = ((distance - radius) / 60.0).clamp(-1.0, 1.0);
                let wanted = (-dir.perp() + dir * inward).normalize_or(dir);
                (wanted, foe.speed * 1.85, 3.6)
            }
            SPIT => (dir, foe.speed * 0.7, 1.5),
            _ => {
                let sway = Vec2::from_angle((foe.age * 2.6).sin() * 0.65);
                (dir.rotate(sway), foe.speed, 1.9)
            }
        };
        let angle = turn_toward(foe.aim.to_angle(), wanted.to_angle(), turn * rage * DT);
        foe.aim = Vec2::from_angle(angle);
        foe.vel = foe.aim * speed * rage;

        if foe.plan == SPIT && foe.clock >= 0.5 + f32::from(foe.link) * 0.6 {
            foe.link += 1;
            let aim = std::mem::replace(&mut foe.aim, dir);
            let count = if foe.raged { 7 } else { 5 };
            self.fan(foe, BoltLook::Poison, count, 0.95, 230.0);
            foe.aim = aim;
        }
        if foe.raged {
            self.clocks.pits += DT;
            if self.clocks.pits > 1.0 {
                self.clocks.pits = 0.0;
                self.open_pit(30.0, 260.0);
            }
        }
        self.leave_trail(foe.pos);
    }

    /// Stores the path of the head in points that are exactly `TRAIL_GAP` apart,
    /// whatever its speed. The coils count on that distance.
    fn leave_trail(&mut self, at: Vec2) {
        let mut last = self.trail.front().copied().unwrap_or(at);
        if self.trail.is_empty() {
            self.trail.push_front(at);
        }
        while last.distance(at) >= TRAIL_GAP {
            last += (at - last).normalize_or(Vec2::X) * TRAIL_GAP;
            self.trail.push_front(last);
        }
        let most = (f32::from(COILS + 2) * COIL_GAP / TRAIL_GAP) as usize;
        self.trail.truncate(most);
    }

    pub(super) fn raise_coils(&mut self, at: Vec2) {
        self.trail.clear();
        for link in 0..COILS {
            let id = self.fresh_id();
            let mut coil = Foe::new(id, FoeKind::ApepCoil, at, false, self.hour, self.difficulty);
            coil.link = link;
            // The body tapers.
            let taper = f32::from(link) / f32::from(COILS);
            coil.radius *= 1.0 - 0.55 * taper * taper;
            self.foes.push(coil);
        }
    }

    /// Puts every coil on the path that the head took.
    pub(super) fn drag_coils(&mut self) {
        let Some(head) = self.foes.iter().find(|foe| foe.kind == FoeKind::Apep) else { return };
        let (head_at, head_life, head_max) = (head.pos, head.life, head.max_life);
        let Some(&front) = self.trail.front() else { return };
        // The head is a little ahead of the newest point.
        let lead = head_at.distance(front);
        let trail = &self.trail;
        // A place on the path. Beyond its end, the tail is still under the sand.
        let place = |behind: f32| {
            let along = (behind - lead).max(0.0) / TRAIL_GAP;
            let last = trail.len() - 1;
            let from = trail[(along as usize).min(last)];
            let to = trail[(along as usize + 1).min(last)];
            from.lerp(to, along.fract())
        };
        for foe in self.foes.iter_mut().filter(|foe| foe.kind == FoeKind::ApepCoil) {
            let behind = f32::from(foe.link + 1) * COIL_GAP;
            foe.pos = place(behind);
            foe.aim = (place(behind - COIL_GAP * 0.5) - foe.pos).normalize_or(foe.aim);
            foe.facing = if foe.aim.x < 0.0 { -1.0 } else { 1.0 };
            // The bar and the wounds belong to the head.
            foe.life = head_life.max(1.0);
            foe.max_life = head_max;
        }
    }
}

/// Plans that the renderer asks about.
const AMMIT_CHARGE: u8 = 0;
const APEP_SPIT: u8 = 1;

/// Seconds the Colossus spends in the air.
const LEAP_SECONDS: f32 = 0.85;

impl Foe {
    /// Ammit is about to run, and not to breathe in.
    pub fn is_charging(&self) -> bool {
        self.kind == FoeKind::Ammit && self.plan == AMMIT_CHARGE
    }

    /// Apep spits, so its mouth is open.
    pub fn is_spitting(&self) -> bool {
        self.kind == FoeKind::Apep && self.plan == APEP_SPIT
    }

    /// Height of the leap of the Colossus from zero to one, for the renderer.
    pub fn leap(&self) -> f32 {
        if self.kind == FoeKind::Colossus && self.mood == Mood::Act {
            (self.clock / LEAP_SECONDS * PI).sin().max(0.0)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::heroes::HeroId;
    use crate::content::weapons::WeaponId;
    use crate::run::Run;
    use crate::stats::Stat;
    use crate::world::Input;

    #[test]
    fn the_coils_of_apep_stay_together_at_every_speed() {
        let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, 5);
        run.learned[Stat::Health] = 90_000.0;
        run.hour = 12;
        run.world = None;
        run.resume();
        let world = run.world.as_mut().unwrap();
        let mut checked = 0;
        for step in 0..60 * 45 {
            world.step(Input { steer: Vec2::from_angle(step as f32 * 0.01), dash: false });
            // After six seconds the whole body is out of the sand.
            if step < 60 * 8 {
                continue;
            }
            let mut body: Vec<_> = world
                .foes
                .iter()
                .filter(|foe| foe.kind == FoeKind::ApepCoil)
                .map(|foe| (foe.link, foe.pos))
                .collect();
            body.sort_by_key(|(link, _)| *link);
            assert_eq!(body.len(), usize::from(COILS));
            for pair in body.windows(2) {
                let gap = pair[0].1.distance(pair[1].1);
                assert!(gap < COIL_GAP + 2.0, "a gap of {gap} at step {step}");
                checked += 1;
            }
        }
        assert!(checked > 0);
    }
}
