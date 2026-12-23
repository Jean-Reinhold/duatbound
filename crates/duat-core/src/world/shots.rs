//! Projectiles of the mummy and of the foes.

use glam::Vec2;

use super::arms::{Blow, turn_toward};
use super::{BurstKind, DT, World, player};
use crate::content::foes::MAX_RADIUS;
use crate::content::weapons::ShotLook;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShotMotion {
    Straight,
    /// Turns back to the mummy at this age.
    Returning {
        turn_at: f32,
    },
    /// Flies over everything and bursts at `to`.
    Falling {
        from: Vec2,
        to: Vec2,
        span: f32,
        blast: f32,
        pool: bool,
    },
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub look: ShotLook,
    pub motion: ShotMotion,
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub age: f32,
    pub(super) life: f32,
    pub(super) pierce: i16,
    /// Turn rate toward the nearest foe, in radians per second.
    pub(super) homing: f32,
    blow: Blow,
    hits: Vec<u32>,
    aim: f32,
}

impl Shot {
    pub(super) fn bare(look: ShotLook, from: Vec2, aim: f32, speed: f32, damage: f32) -> Self {
        Self {
            look,
            motion: ShotMotion::Straight,
            pos: from,
            prev: from,
            vel: Vec2::from_angle(aim) * speed,
            radius: 8.0,
            age: 0.0,
            life: 1.0,
            pierce: 0,
            homing: 0.0,
            blow: Blow::plain(damage, 30.0),
            hits: Vec::new(),
            aim,
        }
    }

    pub(super) fn armed(look: ShotLook, from: Vec2, aim: f32, speed: f32, blow: Blow) -> Self {
        Self { blow, ..Self::bare(look, from, aim, speed, 0.0) }
    }

    /// Angle at which the shot left its weapon. It never changes.
    pub fn launched(&self) -> f32 {
        self.aim.abs()
    }

    /// Height above the ground while the shot falls, from zero to one.
    pub fn height(&self) -> f32 {
        match self.motion {
            ShotMotion::Falling { span, .. } => {
                (self.age / span * std::f32::consts::PI).sin().max(0.0)
            }
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoltLook {
    Sting,
    Glyph,
    Shard,
    Poison,
    Ink,
    Drop,
    Flame,
}

/// A projectile of a foe.
#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    pub look: BoltLook,
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub age: f32,
    damage: f32,
}

const BOLT_SECONDS: f32 = 5.0;

impl World {
    pub(super) fn move_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| self.move_shot(shot));
        // Powers can add shots while the old ones move.
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    /// Returns false when the shot is spent.
    fn move_shot(&mut self, shot: &mut Shot) -> bool {
        shot.age += DT;
        match shot.motion {
            ShotMotion::Falling { from, to, span, blast, pool } => {
                shot.pos = from.lerp(to, (shot.age / span).min(1.0));
                if shot.age >= span {
                    self.land(shot, to, blast, pool);
                    return false;
                }
                return true;
            }
            ShotMotion::Returning { turn_at } => {
                let speed = shot.vel.length();
                if shot.age < turn_at {
                    shot.vel *= 1.0 - 1.6 * DT;
                } else {
                    if shot.age - DT < turn_at {
                        shot.hits.clear();
                    }
                    let home = self.player.pos - shot.pos;
                    if home.length() < 24.0 {
                        return false;
                    }
                    let speed = (speed + 900.0 * DT).min(620.0);
                    shot.vel = home.normalize_or_zero() * speed;
                }
            }
            ShotMotion::Straight => {
                if shot.homing > 0.0
                    && let Some(target) = self.nearest_foe(shot.pos, shot.pos, 240.0)
                {
                    let aim = (self.foes[target].pos - shot.pos).to_angle();
                    let turned = turn_toward(shot.vel.to_angle(), aim, shot.homing * DT);
                    shot.vel = Vec2::from_angle(turned) * shot.vel.length();
                }
            }
        }
        shot.pos += shot.vel * DT;
        if shot.age > shot.life || shot.pos.abs().cmpgt(self.half + Vec2::splat(80.0)).any() {
            return false;
        }
        self.touch_foes(shot)
    }

    fn touch_foes(&mut self, shot: &mut Shot) -> bool {
        let touched: Option<Vec<usize>> = {
            let mut near = self
                .grid
                .near(shot.pos, shot.radius + MAX_RADIUS)
                .filter(|&index| {
                    let foe = &self.foes[index];
                    foe.can_be_hit()
                        && foe.pos.distance(shot.pos) <= shot.radius + foe.radius
                        && !shot.hits.contains(&foe.id)
                })
                .peekable();
            // Most steps touch nothing and must not allocate.
            near.peek().is_some().then(|| near.collect())
        };
        for index in touched.into_iter().flatten() {
            shot.hits.push(self.foes[index].id);
            let blow = shot.blow.toward(shot.vel.normalize_or(Vec2::X));
            self.strike(index, &blow);
            if matches!(shot.motion, ShotMotion::Straight) {
                shot.pierce -= 1;
                if shot.pierce < 0 {
                    return false;
                }
            }
        }
        true
    }

    fn land(&mut self, shot: &Shot, at: Vec2, blast: f32, pool: bool) {
        let kind = if pool { BurstKind::Beer } else { BurstKind::Jar };
        self.events.push(super::Event::Burst { kind, at, radius: blast });
        for index in self.foes_within(at, blast) {
            let dir = (self.foes[index].pos - at).normalize_or(Vec2::X);
            self.strike(index, &shot.blow.toward(dir));
        }
        if pool {
            self.pour_beer(at, blast, shot.blow.damage * 0.22);
        }
    }

    pub(super) fn shoot(&mut self, look: BoltLook, from: Vec2, aim: f32, speed: f32, damage: f32) {
        let radius = if look == BoltLook::Glyph { 9.0 } else { 7.0 };
        self.bolts.push(Bolt {
            look,
            pos: from,
            prev: from,
            vel: Vec2::from_angle(aim) * speed,
            radius,
            age: 0.0,
            damage,
        });
    }

    pub(super) fn move_bolts(&mut self) {
        let limit = self.half + Vec2::splat(60.0);
        let mut index = 0;
        while index < self.bolts.len() {
            let bolt = &mut self.bolts[index];
            bolt.age += DT;
            bolt.pos += bolt.vel * DT;
            let gone = bolt.age > BOLT_SECONDS || bolt.pos.abs().cmpgt(limit).any();
            let reach = bolt.radius + player::RADIUS * 0.8;
            let hit = !self.player.is_dashing() && bolt.pos.distance(self.player.pos) < reach;
            if gone || hit {
                let bolt = self.bolts.swap_remove(index);
                if hit {
                    self.hurt(bolt.damage, bolt.pos - bolt.vel * 0.1);
                }
            } else {
                index += 1;
            }
        }
    }
}
