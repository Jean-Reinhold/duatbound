//! The Smiling Drowned of the tenth hour. Rain follows the mummy, a whirl pulls
//! it closer, and hungry guests arrive.

use glam::Vec2;

use super::Rhythm;
use crate::content::foes::FoeKind;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;
use crate::world::{DT, World};

const RAIN: u8 = 0;
const WHIRL: u8 = 1;
const GUESTS: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.1,
    warning: 0.65,
    rest: 1.0,
    range: (80.0, 150.0),
    attacks: &[RAIN, WHIRL, GUESTS],
};

impl World {
    pub(in crate::world) fn think_drowned(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::drowned_attack);
    }

    fn drowned_attack(&mut self, foe: &mut Foe, dir: Vec2) -> bool {
        foe.steer(Vec2::ZERO, 8.0);
        match foe.plan {
            RAIN => {
                if foe.beat(0.2) {
                    let at = self.player.pos + self.player.vel * 0.25;
                    self.slam(self.clamp(at, 10.0), 56.0, 0.8, foe.damage);
                }
                foe.link >= if foe.raged { 14 } else { 9 }
            }
            WHIRL => {
                let near = foe.pos.distance(self.player.pos) < 460.0;
                if near && !self.player.is_dashing() {
                    self.player.pos -= dir * if foe.raged { 130.0 } else { 105.0 } * DT;
                }
                if foe.beat(0.5) {
                    let turn = f32::from(foe.link) * 0.39;
                    self.radiate(foe, BoltLook::Drop, 8, turn, 170.0);
                }
                let over = foe.clock >= 1.9;
                if over {
                    self.slam(foe.pos, 130.0, 0.5, foe.damage * 1.3);
                }
                over
            }
            _ => {
                debug_assert_eq!(foe.plan, GUESTS);
                self.call_escort(foe, FoeKind::Crocodile, if foe.raged { 3 } else { 2 });
                true
            }
        }
    }
}
