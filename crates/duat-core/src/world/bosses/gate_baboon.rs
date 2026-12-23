//! The Gate Baboon of the first hour. It leaps, and its howl calls scarabs.

use glam::Vec2;

use super::Rhythm;
use crate::content::foes::FoeKind;
use crate::world::World;
use crate::world::foes::Foe;

const LEAP: u8 = 0;
const HOWL: u8 = 1;

const RHYTHM: Rhythm =
    Rhythm { walk: 1.7, warning: 0.65, rest: 1.4, range: (0.0, 60.0), attacks: &[LEAP, HOWL] };

impl World {
    pub(in crate::world) fn think_baboon(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.dance(foe, &RHYTHM, dir, distance, Self::baboon_attack);
    }

    fn baboon_attack(&mut self, foe: &mut Foe, _: Vec2) -> bool {
        if foe.plan == LEAP {
            return self.leap_at_mummy(foe, 96.0, if foe.raged { 2 } else { 1 });
        }
        self.send_ring(foe.pos, foe.damage, 4);
        self.call_escort(foe, FoeKind::Scarab, if foe.raged { 4 } else { 2 });
        true
    }
}
