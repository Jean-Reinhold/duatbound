//! The Colossus of Sokar leaps, beats the ground, and calls broken shabtis.

use glam::Vec2;

use crate::content::foes::FoeKind;
use crate::world::World;
use crate::world::foes::{Foe, Mood};

impl World {
    pub(in crate::world) fn think_colossus(&mut self, foe: &mut Foe, dir: Vec2) {
        const LEAP: u8 = 0;
        const FISTS: u8 = 1;
        const CALL: u8 = 2;
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                foe.steer(dir * foe.speed, 5.0);
                if foe.clock > self.patience(foe, 1.5) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = if foe.count.is_multiple_of(4) {
                        CALL
                    } else {
                        self.rng.pick(&[LEAP, FISTS])
                    };
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                if foe.clock < 0.6 {
                    return;
                }
                match foe.plan {
                    LEAP => {
                        self.mark_leap(foe, 118.0);
                        foe.go(Mood::Act);
                    }
                    FISTS => {
                        self.drop_fists(foe, dir);
                        foe.go(Mood::Rest);
                    }
                    _ => {
                        for _ in 0..if foe.raged { 5 } else { 3 } {
                            let at = foe.pos + self.rng.ring(90.0, 170.0);
                            let at = self.clamp(at, 30.0);
                            self.mark(FoeKind::Shabti, at, false);
                        }
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                if foe.leap() {
                    let gaps = if foe.raged { 2 } else { 3 };
                    self.send_ring(foe.pos, foe.damage, gaps);
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest | Mood::Hidden => {
                foe.steer(Vec2::ZERO, 10.0);
                if foe.clock > self.patience(foe, 0.95) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }

    /// A line of blows that runs from the Colossus past the mummy.
    fn drop_fists(&mut self, foe: &Foe, dir: Vec2) {
        let lines: &[f32] = if foe.raged { &[-0.42, 0.0, 0.42] } else { &[0.0] };
        for &turn in lines {
            let dir = dir.rotate(Vec2::from_angle(turn));
            for index in 0..6 {
                let along = 88.0 + index as f32 * 78.0;
                let at = self.clamp(foe.pos + dir * along, 0.0);
                self.slam(at, 50.0, 0.5 + index as f32 * 0.12, foe.damage);
            }
        }
    }
}
