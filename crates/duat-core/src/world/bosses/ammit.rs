//! Ammit hunts a mummy with too much Sin. She charges, or breathes in and bites.

use glam::Vec2;

use crate::content::foes::FoeKind;
use crate::world::foes::{Foe, Mood};
use crate::world::hazards::{Threat, ThreatKind};
use crate::world::{DT, World};

const CHARGE: u8 = 0;
const INHALE: u8 = 1;

impl World {
    pub(in crate::world) fn think_ammit(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                foe.steer(dir * foe.speed, 6.0);
                if foe.clock > self.patience(foe, 1.3) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = if foe.count.is_multiple_of(2) { INHALE } else { CHARGE };
                    foe.link = 0;
                    foe.aim = dir;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 14.0);
                foe.face(dir);
                // The first charge gives more warning than the next two.
                let wait = if foe.plan == CHARGE && foe.link > 0 { 0.36 } else { 0.55 };
                if foe.clock < wait * 0.6 {
                    foe.aim = dir;
                }
                if foe.clock >= wait {
                    foe.go(Mood::Act);
                }
            }
            Mood::Act if foe.plan == CHARGE => {
                foe.vel = foe.aim * 560.0;
                if foe.clock >= 0.5 {
                    foe.link += 1;
                    let charges = if foe.raged { 4 } else { 3 };
                    if foe.link < charges {
                        foe.aim = dir;
                        foe.go(Mood::Windup);
                        self.warn(foe);
                    } else {
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                // She breathes in, and the mummy slides toward her mouth.
                foe.vel = Vec2::ZERO;
                foe.face(dir);
                if distance < 420.0 && !self.player.is_dashing() {
                    let pull = if foe.raged { 150.0 } else { 125.0 };
                    self.player.pos -= dir * pull * DT;
                }
                if foe.clock >= 1.15 {
                    self.threaten(Threat {
                        kind: ThreatKind::Jaws,
                        at: foe.pos,
                        radius: 122.0,
                        age: 0.0,
                        delay: 0.45,
                        damage: foe.damage * 1.5,
                    });
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest | Mood::Hidden => {
                foe.steer(Vec2::ZERO, 8.0);
                if foe.clock > self.patience(foe, 1.1) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }
}

impl Foe {
    /// Ammit is about to run, and not to breathe in.
    pub fn is_charging(&self) -> bool {
        self.kind == FoeKind::Ammit && self.plan == CHARGE
    }
}
