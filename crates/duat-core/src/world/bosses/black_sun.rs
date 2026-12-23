//! The Black Sun of the sixth hour. It turns a wheel of flames, lets embers
//! rain, and sends rings.

use glam::Vec2;

use super::Rhythm;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

const WHEEL: u8 = 0;
const RAIN: u8 = 1;
const RINGS: u8 = 2;

const RHYTHM: Rhythm = Rhythm {
    walk: 1.1,
    warning: 0.7,
    rest: 1.0,
    range: (110.0, 190.0),
    attacks: &[WHEEL, RAIN, RINGS],
};

impl World {
    pub(in crate::world) fn think_black_sun(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::black_sun_attack);
    }

    fn black_sun_attack(&mut self, foe: &mut Foe, _: Vec2) -> bool {
        foe.steer(Vec2::ZERO, 6.0);
        match foe.plan {
            WHEEL => {
                if foe.beat(0.13) {
                    let turn = foe.aim.to_angle() + f32::from(foe.link) * 0.21 * foe.side();
                    self.radiate(foe, BoltLook::Flame, if foe.raged { 4 } else { 3 }, turn, 180.0);
                }
                foe.link >= if foe.raged { 26 } else { 20 }
            }
            RAIN => {
                if foe.beat(0.14) {
                    // The first ember falls where the mummy stands.
                    let far = if foe.link == 1 { 0.0 } else { 230.0 };
                    let at = self.player.pos + self.rng.ring(0.0, far);
                    self.ignite(at, 60.0, 1.0, foe.damage);
                }
                foe.link >= if foe.raged { 11 } else { 7 }
            }
            _ => {
                debug_assert_eq!(foe.plan, RINGS);
                if foe.beat(0.65) {
                    self.send_ring(foe.pos, foe.damage, if foe.raged { 2 } else { 3 });
                }
                foe.link >= if foe.raged { 3 } else { 2 }
            }
        }
    }
}
