//! Weapons held in linen strips.

use std::f32::consts::{PI, TAU};

use glam::Vec2;

use super::shots::{Shot, ShotMotion};
use super::{DT, Event, Loadout, World, angle_between, distance_to_segment};
use crate::content::foes::MAX_RADIUS;
use crate::content::heroes::Gift;
use crate::content::weapons::{Inflict, Pattern, ShotLook, WeaponDef, WeaponId};
use crate::stats::Stat;

/// Distance of a resting weapon from the mummy, wide enough to keep it visible.
const SEAT: Vec2 = Vec2::new(58.0, 44.0);

/// How far lightning jumps.
const JUMP: f32 = 170.0;

#[derive(Clone, Debug)]
pub struct Arm {
    pub weapon: WeaponId,
    pub rank: u8,
    pub pos: Vec2,
    pub prev: Vec2,
    /// Angle the weapon points to.
    pub aim: f32,
    pub swing: Option<Swing>,
    /// Phase of a weapon that circles.
    pub spin: f32,
    /// One right after an attack, then down to zero.
    pub recoil: f32,
    /// Resting angle around the mummy.
    seat: f32,
    wait: f32,
    side: f32,
    /// Foes this swing already hit, with the seconds until they can be hit again.
    hits: Vec<(u32, f32)>,
}

/// A sweep or a thrust in progress.
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    pub age: f32,
    pub span: f32,
    pub aim: f32,
    /// Direction of a sweep: one or minus one.
    pub side: f32,
}

/// One hit, before the foe has a say in it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blow {
    pub damage: f32,
    /// Chance of a critical strike, from zero to one.
    pub crit: f32,
    pub crit_factor: f32,
    pub knock: f32,
    pub dir: Vec2,
    /// Chance to restore one linen, from zero to one.
    pub life_steal: f32,
    pub inflict: Option<Inflict>,
    /// Weapon slot that gets the credit.
    pub slot: Option<u8>,
}

impl Blow {
    /// Damage from a relic or a burst. It has no weapon and is never critical.
    pub fn plain(damage: f32, knock: f32) -> Self {
        Self {
            damage,
            crit: 0.0,
            crit_factor: 1.0,
            knock,
            dir: Vec2::ZERO,
            life_steal: 0.0,
            inflict: None,
            slot: None,
        }
    }

    pub fn toward(mut self, dir: Vec2) -> Self {
        self.dir = dir;
        self
    }
}

pub(super) fn seat_arms(load: &Loadout) -> Vec<Arm> {
    let count = load.arms.len().max(1) as f32;
    load.arms
        .iter()
        .enumerate()
        .map(|(index, held)| {
            let seat = 0.25 + index as f32 * TAU / count;
            Arm {
                weapon: held.weapon,
                rank: held.rank,
                pos: Vec2::ZERO,
                prev: Vec2::ZERO,
                aim: 0.0,
                swing: None,
                spin: seat,
                recoil: 0.0,
                seat,
                // Weapons do not all strike in the same step.
                wait: 0.25 + index as f32 * 0.11,
                side: 1.0,
                hits: Vec::new(),
            }
        })
        .collect()
}

impl World {
    pub(super) fn drive_arms(&mut self) {
        let mut arms = std::mem::take(&mut self.arms);
        for (slot, arm) in arms.iter_mut().enumerate() {
            self.drive_arm(slot as u8, arm);
        }
        self.arms = arms;
    }

    fn weapon_reach(&self, def: &WeaponDef) -> f32 {
        let bull = self.load.gift() == Gift::Bull && def.is_melee();
        def.range * self.range() * if bull { 1.2 } else { 1.0 }
    }

    pub(super) fn weapon_blow(&self, slot: u8, def: &WeaponDef, rank: u8) -> Blow {
        let stats = &self.load.stats;
        let bull = self.load.gift() == Gift::Bull && def.is_melee();
        Blow {
            damage: def.damage[usize::from(rank)] * stats.power(def.school) * self.fury(),
            crit: ((def.crit + stats[Stat::Critical]) / 100.0).max(0.0),
            crit_factor: def.crit_factor,
            knock: def.knock * if bull { 2.0 } else { 1.0 },
            dir: Vec2::ZERO,
            life_steal: ((def.life_steal + stats[Stat::LifeSteal]) / 100.0).max(0.0),
            inflict: def.inflict,
            slot: Some(slot),
        }
    }

    fn drive_arm(&mut self, slot: u8, arm: &mut Arm) {
        let def = arm.weapon.def();
        let reach = self.weapon_reach(def);
        arm.recoil = (arm.recoil - DT * 5.0).max(0.0);
        arm.wait -= DT * self.attack_speed();

        if let Some(mut swing) = arm.swing {
            swing.age += DT;
            if swing.age < swing.span {
                arm.swing = Some(swing);
                match def.pattern {
                    Pattern::Sweep { arc, .. } => self.sweep(slot, arm, swing, arc, reach),
                    Pattern::Thrust { width, .. } => self.thrust(slot, arm, swing, width, reach),
                    _ => {}
                }
                return;
            }
            arm.swing = None;
        }

        let seat = self.player.pos + Vec2::from_angle(arm.seat) * SEAT - Vec2::new(0.0, 8.0);
        arm.pos = arm.pos.lerp(seat, 1.0 - (-17.0 * DT).exp());

        if let Pattern::Orbit { count, radius, spin } = def.pattern {
            self.orbit(slot, arm, count[usize::from(arm.rank)], radius * self.range(), spin);
            return;
        }
        if matches!(def.pattern, Pattern::Servant { .. }) {
            arm.aim = turn_toward(arm.aim, rest_aim(self.player.facing), 6.0 * DT);
            return;
        }
        let Some(target) = self.nearest_foe(self.player.pos, arm.pos, reach) else {
            arm.aim = turn_toward(arm.aim, rest_aim(self.player.facing), 6.0 * DT);
            return;
        };
        let aim = self.lead(arm.pos, target, def).to_angle();
        arm.aim = turn_toward(arm.aim, aim, 16.0 * DT);
        if arm.wait <= 0.0 {
            arm.aim = aim;
            self.attack(slot, arm, def, target, reach);
        }
    }

    /// Direction to a foe, a little ahead of it for slow projectiles.
    fn lead(&self, from: Vec2, target: usize, def: &WeaponDef) -> Vec2 {
        let foe = &self.foes[target];
        let ahead = match def.pattern {
            Pattern::Volley { speed, .. } | Pattern::Boomerang { speed, .. } => {
                (foe.pos.distance(from) / speed).min(0.6) * 0.7
            }
            _ => 0.0,
        };
        (foe.pos + foe.vel * ahead - from).normalize_or(Vec2::X)
    }

    /// The foe closest to `near` among those within `reach` of `center`.
    pub(super) fn nearest_foe(&self, center: Vec2, near: Vec2, reach: f32) -> Option<usize> {
        self.grid
            .near(center, reach + MAX_RADIUS)
            .filter(|&index| {
                let foe = &self.foes[index];
                foe.can_be_seen() && foe.pos.distance(center) - foe.radius <= reach
            })
            .min_by(|&a, &b| {
                let a = self.foes[a].pos.distance_squared(near);
                let b = self.foes[b].pos.distance_squared(near);
                a.total_cmp(&b)
            })
    }

    /// Any foe within `reach` of `center`, each with the same chance.
    pub(super) fn random_foe(&mut self, center: Vec2, reach: f32) -> Option<usize> {
        let mut chosen = None;
        let mut seen = 0;
        for index in self.grid.near(center, reach + MAX_RADIUS) {
            let foe = &self.foes[index];
            if foe.can_be_seen() && foe.pos.distance(center) - foe.radius <= reach {
                seen += 1;
                if self.rng.below(seen) == 0 {
                    chosen = Some(index);
                }
            }
        }
        chosen
    }

    /// Indices of all foes that touch the circle, for loops that change foes.
    pub(super) fn foes_within(&self, at: Vec2, radius: f32) -> Vec<usize> {
        self.grid
            .near(at, radius + MAX_RADIUS)
            .filter(|&index| {
                let foe = &self.foes[index];
                foe.life > 0.0 && foe.pos.distance(at) <= radius + foe.radius
            })
            .collect()
    }

    fn attack(&mut self, slot: u8, arm: &mut Arm, def: &WeaponDef, target: usize, reach: f32) {
        let rank = usize::from(arm.rank);
        arm.wait = def.cooldown[rank];
        arm.recoil = 1.0;
        self.events.push(Event::Fired { weapon: arm.weapon, at: arm.pos, aim: arm.aim });
        match def.pattern {
            Pattern::Sweep { time, .. } | Pattern::Thrust { time, .. } => {
                let span = time.min(def.cooldown[rank] / self.attack_speed() * 0.75);
                let from_player = self.foes[target].pos - self.player.pos;
                let aim = from_player.normalize_or(Vec2::X).to_angle();
                arm.swing = Some(Swing { age: 0.0, span, aim, side: arm.side });
                arm.side = -arm.side;
                arm.hits.clear();
            }
            Pattern::Volley { .. } => self.volley(slot, arm, def, reach),
            Pattern::Boomerang { speed, count } => {
                let blow = self.weapon_blow(slot, def, arm.rank);
                let count = count[rank];
                for index in 0..count {
                    let aim = arm.aim + fan(index, count, 0.7);
                    let mut shot = Shot::armed(ShotLook::Stick, arm.pos, aim, speed, blow);
                    shot.radius = 15.0 * self.range();
                    shot.life = 6.0;
                    shot.motion = ShotMotion::Returning { turn_at: reach / speed * 1.4 };
                    self.shots.push(shot);
                }
            }
            Pattern::Pulse => {
                let at = self.player.pos;
                self.events.push(Event::Pulse { weapon: arm.weapon, at, radius: reach });
                let blow = self.weapon_blow(slot, def, arm.rank);
                for index in self.foes_within(at, reach) {
                    let dir = (self.foes[index].pos - at).normalize_or(Vec2::X);
                    self.strike(index, &blow.toward(dir));
                }
            }
            Pattern::Chain { jumps } => {
                let blow = self.weapon_blow(slot, def, arm.rank);
                self.lightning(arm.pos, target, blow, jumps[rank]);
            }
            Pattern::Lob { look, blast, pool } => {
                // Any foe in range, so that several jars do not land in one place.
                let target = self.random_foe(self.player.pos, reach).unwrap_or(target);
                let foe = &self.foes[target];
                let to = self.clamp(foe.pos + foe.vel * 0.35, 0.0);
                let blow = self.weapon_blow(slot, def, arm.rank);
                let mut shot = Shot::armed(look, arm.pos, arm.aim, 0.0, blow);
                shot.motion = ShotMotion::Falling {
                    from: arm.pos,
                    to,
                    span: 0.55,
                    blast: blast * self.range(),
                    pool,
                };
                self.shots.push(shot);
            }
            Pattern::Beam { width } => {
                let dir = Vec2::from_angle(arm.aim);
                let from = arm.pos + dir * 14.0;
                let to = from + dir * reach;
                let width = width * self.range().sqrt();
                self.events.push(Event::Ray { from, to, width });
                let blow = self.weapon_blow(slot, def, arm.rank).toward(dir);
                let middle = from.midpoint(to);
                for index in self.foes_within(middle, reach * 0.5) {
                    let foe = &self.foes[index];
                    if distance_to_segment(foe.pos, from, to) <= width + foe.radius {
                        self.strike(index, &blow);
                    }
                }
            }
            Pattern::Orbit { .. } | Pattern::Servant { .. } => {}
        }
    }

    fn volley(&mut self, slot: u8, arm: &Arm, def: &WeaponDef, reach: f32) {
        let Pattern::Volley { look, speed, count, gamble, spread, pierce, homing, radius } =
            def.pattern
        else {
            return;
        };
        let rank = usize::from(arm.rank);
        let most = count[rank];
        let count = if gamble { 1 + self.rng.below(usize::from(most)) as u8 } else { most };
        let blow = self.weapon_blow(slot, def, arm.rank);
        let wide = matches!(def.id, WeaponId::FloodVase | WeaponId::EmberCenser);
        for index in 0..count {
            let aim = arm.aim + fan(index, count, spread);
            // Embers scatter. Everything else flies true.
            let speed = if def.id == WeaponId::EmberCenser {
                speed * self.rng.range(0.75, 1.1)
            } else {
                speed
            };
            let mut shot = Shot::armed(look, arm.pos, aim, speed, blow);
            shot.pierce = i16::from(pierce[rank]);
            shot.homing = homing;
            shot.radius = if wide { radius * self.range() } else { radius };
            shot.life = reach / speed * 1.1;
            self.shots.push(shot);
        }
    }

    pub(super) fn lightning(&mut self, from: Vec2, first: usize, blow: Blow, jumps: u8) {
        let mut from = from;
        let mut next = Some(first);
        let mut blow = blow;
        let mut struck = Vec::with_capacity(usize::from(jumps) + 1);
        while let Some(index) = next {
            let at = self.foes[index].pos;
            struck.push(index);
            self.events.push(Event::Arc { from, to: at });
            self.strike(index, &blow.toward((at - from).normalize_or(Vec2::X)));
            blow.damage *= 0.88;
            from = at;
            if struck.len() > usize::from(jumps) {
                break;
            }
            next = self
                .grid
                .near(at, JUMP + MAX_RADIUS)
                .filter(|index| {
                    let foe = &self.foes[*index];
                    foe.can_be_seen()
                        && !struck.contains(index)
                        && foe.pos.distance(at) - foe.radius <= JUMP
                })
                .min_by(|&a, &b| {
                    let a = self.foes[a].pos.distance_squared(at);
                    let b = self.foes[b].pos.distance_squared(at);
                    a.total_cmp(&b)
                });
        }
    }

    fn sweep(&mut self, slot: u8, arm: &mut Arm, swing: Swing, arc: f32, reach: f32) {
        let center = self.player.pos;
        // Ease out: the blade is fastest at the start.
        let along = swing.age / swing.span;
        let turned = (1.0 - (1.0 - along).powi(2)) * arc;
        let angle = swing.aim + swing.side * (turned - arc * 0.5);
        arm.aim = angle;
        arm.pos = center + Vec2::from_angle(angle) * reach * 0.6;
        let blow = self.weapon_blow(slot, arm.weapon.def(), arm.rank);
        for index in self.foes_within(center, reach) {
            let foe = &self.foes[index];
            let id = foe.id;
            let to = foe.pos - center;
            let distance = to.length().max(1.0);
            let slack = (foe.radius / distance).min(1.0).asin() + 0.06;
            let offset = angle_between(swing.aim, to.to_angle()) * swing.side + arc * 0.5;
            let passed = offset - slack <= turned && offset + slack >= 0.0;
            let touching = distance < foe.radius + 16.0;
            if (passed || touching) && !arm.hits.iter().any(|(hit, _)| *hit == id) {
                arm.hits.push((id, 0.0));
                self.strike(index, &blow.toward(to / distance));
            }
        }
    }

    fn thrust(&mut self, slot: u8, arm: &mut Arm, swing: Swing, width: f32, reach: f32) {
        let center = self.player.pos;
        let dir = Vec2::from_angle(swing.aim);
        let extent = (swing.age / swing.span * PI).sin() * reach;
        let tip = center + dir * extent;
        arm.aim = swing.aim;
        arm.pos = center + dir * (extent - 24.0).max(26.0);
        let width = width * self.range().sqrt();
        let blow = self.weapon_blow(slot, arm.weapon.def(), arm.rank).toward(dir);
        for index in self.foes_within(center, reach) {
            let foe = &self.foes[index];
            let id = foe.id;
            if distance_to_segment(foe.pos, center, tip) <= width + foe.radius
                && !arm.hits.iter().any(|(hit, _)| *hit == id)
            {
                arm.hits.push((id, 0.0));
                self.strike(index, &blow);
            }
        }
    }

    fn orbit(&mut self, slot: u8, arm: &mut Arm, count: u8, radius: f32, spin: f32) {
        let def = arm.weapon.def();
        // Haste turns the disks faster, but less than it speeds other weapons.
        arm.spin = (arm.spin + spin * self.attack_speed().sqrt() * DT) % TAU;
        for hit in &mut arm.hits {
            hit.1 -= DT * self.attack_speed();
        }
        arm.hits.retain(|hit| hit.1 > 0.0);
        let blow = self.weapon_blow(slot, def, arm.rank);
        let size = 17.0 * self.range().sqrt();
        for position in orbit_points(self.player.pos, arm.spin, count, radius) {
            for index in self.foes_within(position, size) {
                let foe = &self.foes[index];
                let id = foe.id;
                if !arm.hits.iter().any(|(hit, _)| *hit == id) {
                    arm.hits.push((id, def.cooldown[usize::from(arm.rank)]));
                    let dir = (foe.pos - self.player.pos).normalize_or(Vec2::X);
                    self.strike(index, &blow.toward(dir));
                }
            }
        }
    }

    /// Where the disks of an orbiting weapon are now, for the renderer.
    pub fn orbit_of(&self, arm: &Arm, center: Vec2) -> impl Iterator<Item = Vec2> + use<> {
        let (count, radius) = match arm.weapon.def().pattern {
            Pattern::Orbit { count, radius, .. } => {
                (count[usize::from(arm.rank)], radius * self.range())
            }
            _ => (0, 0.0),
        };
        orbit_points(center, arm.spin, count, radius)
    }

    /// Range of a weapon after all bonuses, for the renderer.
    pub fn reach_of(&self, arm: &Arm) -> f32 {
        self.weapon_reach(arm.weapon.def())
    }
}

fn orbit_points(center: Vec2, spin: f32, count: u8, radius: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |index| {
        let angle = spin + f32::from(index) * TAU / f32::from(count);
        center + Vec2::from_angle(angle) * radius
    })
}

/// Offset of one projectile in an even fan.
fn fan(index: u8, count: u8, spread: f32) -> f32 {
    if count < 2 { 0.0 } else { (f32::from(index) / f32::from(count - 1) - 0.5) * spread }
}

fn rest_aim(facing: f32) -> f32 {
    if facing > 0.0 { -0.5 } else { PI + 0.5 }
}

pub(super) fn turn_toward(from: f32, to: f32, most: f32) -> f32 {
    from + angle_between(from, to).clamp(-most, most)
}
