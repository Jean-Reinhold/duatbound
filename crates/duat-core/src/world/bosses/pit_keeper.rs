//! The Keeper of the Pits of the eleventh hour. She throws burning knives,
//! leaps, and opens crosses of fire.

use std::f32::consts::{FRAC_PI_4, TAU};

use glam::Vec2;

use super::Rhythm;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

const KNIVES: u8 = 0;
const LEAP: u8 = 1;
const CROSS: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 0.9,
    warning: 0.5,
    rest: 0.8,
    range: (90.0, 190.0),
    attacks: &[KNIVES, LEAP, CROSS],
};

impl World {
    pub(in crate::world) fn think_pit_keeper(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::pit_keeper_attack);
    }

    fn pit_keeper_attack(&mut self, foe: &mut Foe, dir: Vec2) -> bool {
        match foe.plan {
            KNIVES => {
                foe.steer(dir.perp() * foe.side() * foe.speed * 0.8, 8.0);
                foe.face(dir);
                if foe.beat(0.3) {
                    foe.aim = dir;
                    // Four, then five: the place that was safe is not safe again.
                    self.fan(foe, BoltLook::Flame, 4 + foe.link % 2, 0.95, 270.0);
                }
                foe.link >= if foe.raged { 6 } else { 4 }
            }
            LEAP => {
                let landed = self.leap_at_mummy(foe, 92.0, if foe.raged { 2 } else { 1 });
                if landed {
                    let turn = self.rng.angle();
                    self.radiate(foe, BoltLook::Flame, 10, turn, 200.0);
                }
                landed
            }
            _ => {
                debug_assert_eq!(foe.plan, CROSS);
                foe.steer(Vec2::ZERO, 12.0);
                if foe.beat(0.12) {
                    let tilt = if foe.count.is_multiple_of(2) { 0.0 } else { FRAC_PI_4 };
                    let arms = if foe.raged { 6 } else { 4 };
                    let along = 70.0 + 84.0 * f32::from(foe.link - 1);
                    for arm in 0..arms {
                        let way = Vec2::from_angle(tilt + arm as f32 * TAU / arms as f32);
                        self.ignite(foe.pos + way * along, 46.0, 0.75, foe.damage);
                    }
                }
                foe.link >= 6
            }
        }
    }
}
