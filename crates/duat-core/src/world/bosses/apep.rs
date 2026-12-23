//! Apep, the serpent of the last hour. Its coils follow the path of its head.

use glam::Vec2;

use crate::content::foes::FoeKind;
use crate::world::arms::turn_toward;
use crate::world::foes::{Foe, Mood};
use crate::world::shots::BoltLook;
use crate::world::{DT, Event, World};

const COILS: u8 = 17;
/// Distance between two coils along the path of the head.
const COIL_GAP: f32 = 33.0;
/// Distance between two stored points of the path.
const TRAIL_GAP: f32 = 6.0;

const SPIT: u8 = 1;

impl World {
    pub(in crate::world) fn think_apep(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        const HUNT: u8 = 0;
        const COIL: u8 = 2;
        const SWALLOW: u8 = 3;
        const ORDER: [u8; 6] = [HUNT, SPIT, COIL, HUNT, SWALLOW, SPIT];
        self.stir(foe);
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

    pub(in crate::world) fn raise_coils(&mut self, at: Vec2) {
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
    pub(in crate::world) fn drag_coils(&mut self) {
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

impl Foe {
    /// Apep spits, so its mouth is open.
    pub fn is_spitting(&self) -> bool {
        self.kind == FoeKind::Apep && self.plan == SPIT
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
        world.seconds = 0.0;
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
