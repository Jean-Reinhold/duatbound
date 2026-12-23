//! The Double waits on the shore of the third hour. It has the face of the
//! mummy, and it dashes like one.

use glam::Vec2;

use super::Rhythm;
use crate::content::foes::FoeKind;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

pub(super) const DASH: u8 = 0;
const INK: u8 = 1;
const SPLIT: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.0,
    warning: 0.5,
    rest: 0.8,
    range: (110.0, 180.0),
    attacks: &[DASH, INK, DASH, SPLIT],
};

impl World {
    pub(in crate::world) fn think_double(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::double_attack);
    }

    fn double_attack(&mut self, foe: &mut Foe, dir: Vec2) -> bool {
        match foe.plan {
            DASH => self.charge(foe, 860.0, 0.24, if foe.raged { 4 } else { 3 }),
            INK => {
                // It walks sideways while it writes.
                foe.steer(dir.perp() * foe.side() * foe.speed, 8.0);
                foe.face(dir);
                if foe.beat(0.36) {
                    foe.aim = dir;
                    self.fan(foe, BoltLook::Ink, 3, 0.5, 250.0);
                }
                foe.link >= if foe.raged { 6 } else { 4 }
            }
            _ => {
                debug_assert_eq!(foe.plan, SPLIT);
                self.call_escort(foe, FoeKind::Shade, if foe.raged { 2 } else { 1 });
                true
            }
        }
    }
}
