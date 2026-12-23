//! The Veiled Queen spits fans of poison, digs, and calls her children.

use std::f32::consts::TAU;

use glam::Vec2;

use crate::content::foes::FoeKind;
use crate::world::World;
use crate::world::foes::{Foe, Mood};
use crate::world::hazards::{Threat, ThreatKind};
use crate::world::shots::BoltLook;

impl World {
    pub(in crate::world) fn think_queen(&mut self, foe: &mut Foe, dir: Vec2, distance: f32) {
        const VOLLEY: u8 = 0;
        const BURROW: u8 = 1;
        const BROOD: u8 = 2;
        self.rage_at_half(foe);
        match foe.mood {
            Mood::Roam => {
                let closing = ((distance - 235.0) / 80.0).clamp(-1.0, 1.0);
                let side = if foe.count.is_multiple_of(2) { 1.0 } else { -1.0 };
                let wanted = (dir * closing + dir.perp() * side).normalize_or_zero();
                foe.steer(wanted * foe.speed, 6.0);
                if foe.clock > self.patience(foe, 1.4) {
                    foe.count = foe.count.wrapping_add(1);
                    foe.plan = foe.count % 3;
                    foe.go(Mood::Windup);
                    self.warn(foe);
                }
            }
            Mood::Windup => {
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                if foe.clock < 0.5 {
                    return;
                }
                match foe.plan {
                    VOLLEY => {
                        foe.link = 0;
                        foe.go(Mood::Act);
                    }
                    BURROW => {
                        foe.link = 0;
                        foe.go(Mood::Hidden);
                    }
                    _ => {
                        debug_assert_eq!(foe.plan, BROOD);
                        for _ in 0..if foe.raged { 5 } else { 3 } {
                            let at = foe.pos + self.rng.ring(60.0, 130.0);
                            let at = self.clamp(at, 30.0);
                            self.mark(FoeKind::Scorpion, at, false);
                        }
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Act => {
                // `link` counts the fans of this volley.
                foe.steer(Vec2::ZERO, 12.0);
                foe.face(dir);
                let fans = if foe.raged { 4 } else { 3 };
                if foe.clock >= f32::from(foe.link) * 0.34 {
                    foe.aim = dir;
                    let count = 6 + foe.link % 2;
                    self.fan(foe, BoltLook::Poison, count, 1.35, 215.0);
                    foe.link += 1;
                    if foe.link >= fans {
                        foe.go(Mood::Rest);
                    }
                }
            }
            Mood::Hidden => {
                foe.vel = Vec2::ZERO;
                if foe.link == 0 && foe.clock >= 0.7 {
                    foe.link = 1;
                    foe.aim = self.clamp(self.player.pos + self.player.vel * 0.25, 50.0);
                    self.threaten(Threat {
                        kind: ThreatKind::Emerge,
                        at: foe.aim,
                        radius: 98.0,
                        age: 0.0,
                        delay: 0.62,
                        damage: foe.damage * 1.2,
                    });
                }
                if foe.clock >= 1.32 {
                    foe.pos = foe.aim;
                    foe.prev = foe.pos;
                    let count = if foe.raged { 16 } else { 10 };
                    self.fan(foe, BoltLook::Poison, count, TAU, 175.0);
                    foe.go(Mood::Rest);
                }
            }
            Mood::Rest => {
                foe.steer(Vec2::ZERO, 10.0);
                if foe.clock > self.patience(foe, 0.8) {
                    foe.go(Mood::Roam);
                }
            }
        }
    }
}
