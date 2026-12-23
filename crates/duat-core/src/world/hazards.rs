//! Everything on the ground that hurts: fire, water, marked blasts, rings.

use std::f32::consts::TAU;

use glam::Vec2;

use super::arms::Blow;
use super::shots::Shot;
use super::{BurstKind, DT, Event, World, angle_between, player};
use crate::content::foes::FoeKind;
use crate::content::hours::Omen;
use crate::content::relics::Power;
use crate::content::weapons::{Inflict, ShotLook};
use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKind {
    /// Fire of the mummy.
    Fire,
    /// Fire that hurts the mummy.
    FoeFire,
    Beer,
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub kind: ZoneKind,
    pub at: Vec2,
    pub radius: f32,
    pub age: f32,
    pub span: f32,
    power: f32,
    tick: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreatKind {
    Slam,
    /// Leaves fire on the ground.
    Fire,
    Emerge,
    Jaws,
}

/// A marked place that bursts after a delay.
#[derive(Clone, Copy, Debug)]
pub struct Threat {
    pub kind: ThreatKind,
    pub at: Vec2,
    pub radius: f32,
    pub age: f32,
    pub delay: f32,
    pub damage: f32,
}

/// A wave that runs outward. The mummy slips through a gap.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub at: Vec2,
    pub radius: f32,
    pub limit: f32,
    /// Angle of the first gap. Gaps are spread evenly.
    pub turn: f32,
    pub gaps: u8,
    speed: f32,
    damage: f32,
    spent: bool,
}

impl Ring {
    /// Half the width of a gap in radians.
    pub const GAP: f32 = 0.42;

    pub fn is_gap(&self, angle: f32) -> bool {
        (0..self.gaps).any(|gap| {
            let center = self.turn + f32::from(gap) * TAU / f32::from(self.gaps);
            angle_between(center, angle).abs() < Self::GAP
        })
    }
}

/// Water that runs through the arena from left to right.
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub y: f32,
    pub half_width: f32,
    pub phase: f32,
}

impl Stream {
    /// The renderer draws the same curve.
    pub fn center_at(&self, x: f32) -> f32 {
        self.y + (x * 0.006 + self.phase).sin() * 30.0
    }

    fn contains(&self, at: Vec2) -> bool {
        (at.y - self.center_at(at.x)).abs() < self.half_width
    }
}

pub(super) fn lay_streams(half: Vec2, rng: &mut Rng) -> Vec<Stream> {
    [-0.52, 0.52]
        .into_iter()
        .map(|share| Stream {
            y: share * half.y + rng.range(-30.0, 30.0),
            half_width: rng.range(48.0, 62.0),
            phase: rng.angle(),
        })
        .collect()
}

impl World {
    pub(super) fn in_stream(&self, at: Vec2) -> bool {
        self.streams.iter().any(|stream| stream.contains(at))
    }

    pub(super) fn stream_push(&self, at: Vec2) -> Vec2 {
        if self.in_stream(at) { Vec2::new(34.0, 0.0) } else { Vec2::ZERO }
    }

    /// Hurts and throws every foe in a circle.
    pub(super) fn burst(
        &mut self,
        kind: BurstKind,
        at: Vec2,
        radius: f32,
        damage: f32,
        knock: f32,
    ) {
        self.events.push(Event::Burst { kind, at, radius });
        let blow = Blow::plain(damage, knock);
        for index in self.foes_within(at, radius) {
            let dir = (self.foes[index].pos - at).normalize_or(Vec2::X);
            self.strike(index, &blow.toward(dir));
        }
    }

    pub(super) fn pour_beer(&mut self, at: Vec2, radius: f32, power: f32) {
        self.zones.push(Zone {
            kind: ZoneKind::Beer,
            at,
            radius,
            age: 0.0,
            span: 3.2,
            power,
            tick: 0.4,
        });
    }

    pub(super) fn leave_embers(&mut self) {
        let long = if self.load.has(Power::LongFire) { 2.0 } else { 1.0 };
        let power = (2.5 + 0.7 * f32::from(self.hour)) * self.magic();
        self.zones.push(Zone {
            kind: ZoneKind::Fire,
            at: self.player.pos + Vec2::new(0.0, 10.0),
            radius: 24.0,
            age: 0.0,
            span: 1.7 * long,
            power,
            tick: 0.0,
        });
    }

    pub(super) fn threaten(&mut self, threat: Threat) {
        self.threats.push(threat);
    }

    pub(super) fn send_ring(&mut self, at: Vec2, damage: f32, gaps: u8) {
        self.rings.push(Ring {
            at,
            radius: 30.0,
            limit: 520.0,
            turn: self.rng.angle(),
            gaps,
            speed: 265.0,
            damage,
            spent: false,
        });
    }

    pub(super) fn run_hazards(&mut self) {
        self.run_omen();
        self.run_threats();
        self.run_rings();
        self.run_zones();
    }

    fn run_omen(&mut self) {
        match self.def().omen {
            Some(Omen::Gale) => {
                let turn = self.time * 0.16 + f32::from(self.hour);
                let gust = 46.0 + 26.0 * (self.time * 0.9).sin();
                self.wind = Vec2::from_angle(turn) * gust;
            }
            Some(Omen::FirePits) => {
                self.clocks.pits += DT;
                if self.clocks.pits > 1.25 {
                    self.clocks.pits = 0.0;
                    for _ in 0..2 {
                        self.open_pit(40.0, 330.0);
                    }
                }
            }
            Some(Omen::Flood | Omen::Darkness) | None => {}
        }
    }

    /// Marks a fire pit at a distance from the mummy.
    pub(super) fn open_pit(&mut self, inner: f32, outer: f32) {
        let at = self.player.pos + self.rng.ring(inner, outer);
        let at = self.clamp(at, 30.0);
        let damage = 5.0 * self.foe_damage_scale();
        self.threaten(Threat {
            kind: ThreatKind::Fire,
            at,
            radius: 62.0,
            age: 0.0,
            delay: 1.15,
            damage,
        });
    }

    fn run_threats(&mut self) {
        let mut index = 0;
        while index < self.threats.len() {
            self.threats[index].age += DT;
            let threat = self.threats[index];
            if threat.age < threat.delay {
                index += 1;
                continue;
            }
            self.threats.swap_remove(index);
            let kind = match threat.kind {
                ThreatKind::Slam => BurstKind::Slam,
                ThreatKind::Fire => BurstKind::Fire,
                ThreatKind::Emerge => BurstKind::Emerge,
                ThreatKind::Jaws => BurstKind::Jaws,
            };
            self.events.push(Event::Burst { kind, at: threat.at, radius: threat.radius });
            if threat.at.distance(self.player.pos) < threat.radius + player::RADIUS * 0.4 {
                self.hurt(threat.damage, threat.at);
            }
            if threat.kind == ThreatKind::Fire {
                self.zones.push(Zone {
                    kind: ZoneKind::FoeFire,
                    at: threat.at,
                    radius: threat.radius * 0.7,
                    age: 0.0,
                    span: 2.4,
                    power: threat.damage * 0.6,
                    tick: 0.35,
                });
            }
        }
    }

    fn run_rings(&mut self) {
        let mut index = 0;
        while index < self.rings.len() {
            let ring = &mut self.rings[index];
            ring.radius += ring.speed * DT;
            if ring.radius >= ring.limit {
                self.rings.swap_remove(index);
                continue;
            }
            let ring = *ring;
            let to = self.player.pos - ring.at;
            if !ring.spent
                && (to.length() - ring.radius).abs() < 13.0
                && !ring.is_gap(to.to_angle())
                && !self.player.is_dashing()
            {
                self.rings[index].spent = true;
                self.hurt(ring.damage, ring.at);
            }
            index += 1;
        }
    }

    fn run_zones(&mut self) {
        let mut index = 0;
        while index < self.zones.len() {
            let zone = &mut self.zones[index];
            zone.age += DT;
            zone.tick -= DT;
            if zone.age >= zone.span {
                self.zones.swap_remove(index);
                continue;
            }
            index += 1;
            let due = zone.tick <= 0.0;
            if due {
                zone.tick = 0.4;
            }
            let zone = *zone;
            match zone.kind {
                ZoneKind::FoeFire => {
                    if zone.at.distance(self.player.pos) < zone.radius {
                        self.hurt(zone.power, zone.at);
                    }
                }
                ZoneKind::Fire if due => {
                    let mut blow = Blow::plain(zone.power, 0.0);
                    blow.inflict = Some(Inflict::Burn(0.6));
                    for foe in self.foes_within(zone.at, zone.radius) {
                        self.strike(foe, &blow);
                    }
                }
                ZoneKind::Beer if due => {
                    let mut blow = Blow::plain(zone.power, 0.0);
                    blow.inflict = Some(Inflict::Slow(0.6, 0.6));
                    for foe in self.foes_within(zone.at, zone.radius) {
                        self.strike(foe, &blow);
                    }
                }
                ZoneKind::Fire | ZoneKind::Beer => {}
            }
        }
    }

    /// Relics that act on their own.
    pub(super) fn run_powers(&mut self) {
        let hour = f32::from(self.hour);
        self.clocks.feast = (self.clocks.feast + 2.0 * DT).min(1.0);
        if self.load.has(Power::SpitFire) {
            self.clocks.spit += DT;
            if self.clocks.spit >= 2.0
                && let Some(index) = self.nearest_foe(self.player.pos, self.player.pos, 340.0)
            {
                self.clocks.spit = 0.0;
                let from = self.player.pos - Vec2::new(0.0, 26.0);
                let aim = (self.foes[index].pos - from).to_angle();
                let damage = (10.0 + 2.6 * hour) * self.magic();
                let mut shot = Shot::bare(ShotLook::Flame, from, aim, 420.0, damage);
                shot.pierce = 2;
                self.shots.push(shot);
            }
        }
        if self.load.has(Power::Tempest) {
            self.clocks.tempest += DT;
            if self.clocks.tempest >= 4.0 {
                self.clocks.tempest = 0.0;
                self.call_lightning(5, 430.0, (14.0 + 3.6 * hour) * self.magic());
            }
        }
        if self.load.has(Power::StandingStorm) && self.player.still > 0.35 {
            self.clocks.storm += DT;
            if self.clocks.storm >= 0.5 {
                self.clocks.storm = 0.0;
                self.call_lightning(1, 250.0, (9.0 + 2.4 * hour) * self.magic());
            }
        }
    }

    /// Lightning from above on random foes near the mummy.
    fn call_lightning(&mut self, count: usize, reach: f32, damage: f32) {
        for _ in 0..count {
            let Some(index) = self.random_foe(self.player.pos, reach) else { return };
            let at = self.foes[index].pos;
            self.events.push(Event::Arc { from: at - Vec2::new(0.0, 420.0), to: at });
            self.strike(index, &Blow::plain(damage, 40.0));
        }
    }

    pub(super) fn foe_damage_scale(&self) -> f32 {
        crate::content::hours::damage_scale(self.hour) * self.difficulty.foe_damage
    }

    /// The burst of a Hungry Jar.
    pub(super) fn scatter_shards(&mut self, at: Vec2, damage: f32) {
        self.events.push(Event::FoeShot { kind: FoeKind::JarMimic, at });
        let turn = self.rng.angle();
        for index in 0..8 {
            let aim = turn + index as f32 * TAU / 8.0;
            self.shoot(super::BoltLook::Shard, at, aim, 190.0, damage);
        }
    }
}
