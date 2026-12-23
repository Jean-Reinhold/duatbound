//! Khamsin, the red wind of the seventh hour. It runs around the mummy and
//! throws stones, or it falls apart and gathers again in one of several places.

use std::f32::consts::TAU;

use glam::Vec2;

use super::Rhythm;
use crate::world::World;
use crate::world::foes::{Foe, Mood};
use crate::world::hazards::{Threat, ThreatKind};
use crate::world::shots::BoltLook;

const STONES: u8 = 0;
const SCATTER: u8 = 1;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.0,
    warning: 0.55,
    rest: 0.9,
    range: (110.0, 190.0),
    attacks: &[STONES, SCATTER],
};

/// Seconds until the places are marked, and from there until the wind is back.
const GONE: f32 = 0.4;
const GATHERS: f32 = 0.85;

impl World {
    pub(in crate::world) fn think_khamsin(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::khamsin_attack);
    }

    fn khamsin_attack(&mut self, foe: &mut Foe, dir: Vec2) -> bool {
        if foe.plan == STONES {
            let distance = foe.pos.distance(self.player.pos);
            let closing = ((distance - 260.0) / 80.0).clamp(-1.0, 1.0);
            let wanted = (dir * closing + dir.perp() * foe.side()).normalize_or_zero();
            foe.steer(wanted * foe.speed * 2.3, 6.0);
            if foe.beat(0.27) {
                foe.aim = dir;
                self.fan(foe, BoltLook::Shard, if foe.raged { 3 } else { 2 }, 0.3, 215.0);
            }
            return foe.link >= 10;
        }
        debug_assert_eq!(foe.plan, SCATTER);
        foe.mood = Mood::Hidden;
        foe.vel = Vec2::ZERO;
        if foe.link == 0 && foe.clock >= GONE {
            foe.link = 1;
            self.mark_gathering(foe);
        }
        if foe.clock < GONE + GATHERS {
            return false;
        }
        foe.pos = foe.aim;
        foe.prev = foe.pos;
        let turn = self.rng.angle();
        self.radiate(foe, BoltLook::Shard, if foe.raged { 14 } else { 10 }, turn, 190.0);
        true
    }

    /// Marks places around the mummy. The wind gathers in the first one, and the
    /// middle between them is calm.
    fn mark_gathering(&mut self, foe: &mut Foe) {
        let places = if foe.raged { 4 } else { 3 };
        let turn = self.rng.angle();
        for index in 0..places {
            let way = Vec2::from_angle(turn + index as f32 * TAU / places as f32);
            let at = self.clamp(self.player.pos + way * 128.0, 50.0);
            if index == 0 {
                foe.aim = at;
            }
            self.threaten(Threat {
                kind: ThreatKind::Emerge,
                at,
                radius: 100.0,
                age: 0.0,
                delay: GATHERS,
                damage: foe.damage * 1.1,
            });
        }
    }
}
