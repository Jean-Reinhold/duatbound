//! The Red Hippopotamus of the second hour. It charges, and it stamps river
//! water out of the ground.

use std::f32::consts::TAU;

use glam::Vec2;

use super::Rhythm;
use crate::world::World;
use crate::world::foes::Foe;
use crate::world::shots::BoltLook;

pub(super) const CHARGE: u8 = 0;
const STAMP: u8 = 1;

const RHYTHM: Rhythm =
    Rhythm { walk: 1.3, warning: 0.7, rest: 1.1, range: (0.0, 60.0), attacks: &[CHARGE, STAMP] };

impl World {
    pub(in crate::world) fn think_hippo(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::hippo_attack);
    }

    fn hippo_attack(&mut self, foe: &mut Foe, _: Vec2) -> bool {
        if foe.plan == CHARGE {
            return self.charge(foe, 540.0, 0.8, if foe.raged { 3 } else { 2 });
        }
        foe.steer(Vec2::ZERO, 12.0);
        if foe.beat(0.55) {
            // Every ring of drops fills the gaps of the last one.
            let turn = f32::from(foe.link) * TAU / 24.0;
            self.radiate(foe, BoltLook::Drop, 12, turn, 185.0);
        }
        foe.link >= if foe.raged { 4 } else { 3 }
    }
}
