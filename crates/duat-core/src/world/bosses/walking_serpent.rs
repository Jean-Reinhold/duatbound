//! The Walking Serpent of the sunken road. It sweeps the arena with poison,
//! bites from afar, and calls asps.

use glam::Vec2;

use super::Rhythm;
use crate::content::foes::FoeKind;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

const SPRAY: u8 = 0;
pub(super) const BITE: u8 = 1;
const NEST: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.2,
    warning: 0.6,
    rest: 0.9,
    range: (90.0, 160.0),
    attacks: &[SPRAY, BITE, NEST, BITE],
};

/// Drops in one sweep, and half its width in radians.
const DROPS: u8 = 18;
const WIDTH: f32 = 1.0;

impl World {
    pub(in crate::world) fn think_serpent(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::serpent_attack);
    }

    fn serpent_attack(&mut self, foe: &mut Foe, _: Vec2) -> bool {
        match foe.plan {
            SPRAY => {
                foe.steer(Vec2::ZERO, 12.0);
                if foe.beat(0.07) {
                    let drop = foe.link - 1;
                    let along = f32::from(drop % DROPS) / f32::from(DROPS - 1) * 2.0 - 1.0;
                    // In rage, a second sweep comes back.
                    let back = if drop < DROPS { 1.0 } else { -1.0 };
                    let turn = Vec2::from_angle(along * back * foe.side() * WIDTH);
                    let aim = foe.aim;
                    foe.aim = aim.rotate(turn);
                    self.fan(foe, BoltLook::Poison, 1, 0.0, 260.0);
                    foe.aim = aim;
                }
                foe.link >= if foe.raged { 2 * DROPS } else { DROPS }
            }
            BITE => self.charge(foe, 640.0, 0.36, if foe.raged { 3 } else { 2 }),
            _ => {
                debug_assert_eq!(foe.plan, NEST);
                self.call_escort(foe, FoeKind::Asp, if foe.raged { 4 } else { 3 });
                true
            }
        }
    }
}
