//! The Last Oarsman of the ninth hour. His oar falls in a line, sweeps a
//! circle, and pushes waves over the arena.

use glam::Vec2;

use super::Rhythm;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

const FALL: u8 = 0;
const ROW: u8 = 1;
const SWEEP: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.1,
    warning: 0.6,
    rest: 0.9,
    range: (0.0, 110.0),
    attacks: &[FALL, ROW, SWEEP],
};

/// Seconds from the mark of the oar to its blow, and between two of them.
const FALLS: f32 = 0.62;
const LIFTS: f32 = 0.5;

impl World {
    pub(in crate::world) fn think_oarsman(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::oarsman_attack);
    }

    fn oarsman_attack(&mut self, foe: &mut Foe, dir: Vec2) -> bool {
        foe.steer(Vec2::ZERO, 12.0);
        match foe.plan {
            FALL => {
                let blows = if foe.raged { 4 } else { 2 };
                if foe.link < blows && foe.beat(LIFTS) {
                    foe.face(dir);
                    for index in 0..7 {
                        let at = foe.pos + dir * (62.0 + 62.0 * index as f32);
                        self.slam(self.clamp(at, 0.0), 44.0, FALLS, foe.damage * 1.2);
                    }
                }
                foe.clock >= f32::from(blows - 1) * LIFTS + FALLS
            }
            ROW => {
                if foe.beat(0.75) {
                    foe.aim = dir;
                    foe.face(dir);
                    self.send_wave(foe);
                }
                foe.link >= if foe.raged { 4 } else { 2 }
            }
            _ => {
                debug_assert_eq!(foe.plan, SWEEP);
                if foe.link == 0 {
                    foe.link = 1;
                    self.slam(foe.pos, 175.0, 0.8, foe.damage * 1.3);
                }
                let over = foe.clock >= 0.8;
                if over && foe.raged {
                    self.send_ring(foe.pos, foe.damage, 3);
                }
                over
            }
        }
    }

    /// A wall of drops that gets wider while it rolls. The mummy slips through
    /// the gap, which is somewhere else in every wave.
    fn send_wave(&mut self, foe: &Foe) {
        let gap = self.rng.range(-0.55, 0.55);
        for index in 0..17 {
            let side = index as f32 / 8.0 - 1.0;
            if (side - gap).abs() > 0.17 {
                let way = foe.aim * 200.0 + foe.aim.perp() * side * 230.0;
                self.shoot(BoltLook::Drop, foe.pos, way.to_angle(), way.length(), foe.damage);
            }
        }
    }
}
