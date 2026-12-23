//! The mummy: walking, the sand step, wounds and linen.

use glam::Vec2;

use super::shots::{Shot, ShotMotion};
use super::{BurstKind, DT, Event, FALL_SECONDS, Input, Loadout, Phase, Scrap, World};
use crate::content::heroes::Gift;
use crate::content::jars::Jar;
use crate::content::relics::Power;
use crate::content::weapons::ShotLook;
use crate::stats::Stat;

pub const BASE_SPEED: f32 = 212.0;
pub const RADIUS: f32 = 14.0;

/// Seconds between two sand steps.
pub const STEP_COOLDOWN: f32 = 3.2;
const STEP_SECONDS: f32 = 0.16;
const STEP_SPEED: f32 = 860.0;

/// Seconds without harm after a hit.
const GUARD_SECONDS: f32 = 0.55;
const SCRAP_SECONDS: f32 = 4.5;
const BREATH_SECONDS: f32 = 9.0;

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    /// Minus one or one.
    pub facing: f32,
    pub linen: f32,
    pub max_linen: f32,
    /// Seconds in which nothing can hurt the mummy.
    pub guard: f32,
    /// Seconds left of the current sand step.
    pub stepping: f32,
    /// Seconds until the next sand step.
    pub step_wait: f32,
    step_dir: Vec2,
    /// Seconds since the last wound, for the flash.
    pub since_hurt: f32,
    /// Seconds of haste left from the Blue Lotus.
    pub lotus: f32,
    /// Seconds of speed left from the first seal of Hapi.
    pub swift: f32,
    /// The second seal of Hapi holds a breath that stops one hit.
    pub breath: bool,
    breath_wait: f32,
    /// Seconds since the mummy last moved.
    pub still: f32,
    walked: f32,
    /// The second seal of Imsety already saved the mummy in this hour.
    spared: bool,
}

impl Player {
    pub fn new(load: &Loadout) -> Self {
        let max_linen = load.stats.max_linen();
        Self {
            pos: Vec2::ZERO,
            prev: Vec2::ZERO,
            vel: Vec2::ZERO,
            facing: 1.0,
            linen: max_linen,
            max_linen,
            guard: 0.0,
            stepping: 0.0,
            step_wait: 0.0,
            step_dir: Vec2::X,
            since_hurt: 100.0,
            lotus: 0.0,
            swift: 0.0,
            breath: load.jar(Jar::Hapi, 2),
            breath_wait: BREATH_SECONDS,
            still: 0.0,
            walked: 0.0,
            spared: false,
        }
    }

    pub fn is_stepping(&self) -> bool {
        self.stepping > 0.0
    }
}

impl World {
    pub(super) fn move_player(&mut self, input: Input) {
        let steer = input.steer.clamp_length_max(1.0);
        let swift = if self.player.swift > 0.0 { 1.35 } else { 1.0 };
        let water = if self.in_stream(self.player.pos) { 0.68 } else { 1.0 };
        let speed = BASE_SPEED * self.load.stats.stride_factor() * swift * water;

        let player = &mut self.player;
        player.guard = (player.guard - DT).max(0.0);
        player.step_wait = (player.step_wait - DT).max(0.0);
        player.lotus = (player.lotus - DT).max(0.0);
        player.swift = (player.swift - DT).max(0.0);
        player.since_hurt += DT;

        let mut started = None;
        if input.step && player.step_wait <= 0.0 && player.stepping <= 0.0 {
            let ahead = Vec2::new(player.facing, 0.0);
            player.step_dir = steer.try_normalize().unwrap_or(ahead);
            player.stepping = STEP_SECONDS;
            player.step_wait = STEP_COOLDOWN;
            player.guard = player.guard.max(STEP_SECONDS + 0.14);
            started = Some((player.pos, player.pos + player.step_dir * STEP_SPEED * STEP_SECONDS));
        }
        let wanted = if player.stepping > 0.0 {
            player.stepping -= DT;
            player.step_dir * STEP_SPEED
        } else {
            steer * speed
        };
        // Quick to start and to stop, without a hard edge.
        let grip = if player.stepping > 0.0 { 1.0 } else { 1.0 - (-22.0 * DT).exp() };
        player.vel = player.vel.lerp(wanted, grip);
        if steer.x.abs() > 0.1 {
            player.facing = steer.x.signum();
        }
        let push = self.wind + self.stream_push(self.player.pos);
        let next = self.player.pos + (self.player.vel + push) * DT;
        self.player.pos = self.clamp(next, RADIUS);

        if let Some((from, to)) = started {
            let to = self.clamp(to, RADIUS);
            self.events.push(Event::Stepped { from, to });
        }

        let moved = steer.length() > 0.1;
        self.player.still = if moved { 0.0 } else { self.player.still + DT };
        if self.phase == Phase::Fight {
            if moved && self.load.has(Power::EmberStep) {
                self.player.walked += self.player.vel.length() * DT;
                if self.player.walked > 26.0 {
                    self.player.walked = 0.0;
                    self.leave_embers();
                }
            }
            self.heal_over_time();
        }
    }

    fn heal_over_time(&mut self) {
        let rate = self.load.stats.mending_rate() + 1.2 * self.sunlight();
        let player = &mut self.player;
        player.linen = (player.linen + rate * DT).min(player.max_linen);
        if self.load.jar(Jar::Hapi, 2) && !player.breath {
            player.breath_wait -= DT;
            if player.breath_wait <= 0.0 {
                player.breath = true;
                player.breath_wait = BREATH_SECONDS;
            }
        }
    }

    pub(super) fn mend(&mut self, amount: f32) {
        let player = &mut self.player;
        if player.linen > 0.0 {
            player.linen = (player.linen + amount).min(player.max_linen);
        }
    }

    pub(super) fn rewrap(&mut self, amount: f32) {
        self.mend(amount);
        self.gains.linen_rewrapped += amount;
        if self.load.has(Power::LotusHaste) {
            self.player.lotus = 4.0;
        }
        self.quicken();
        self.events.push(Event::Rewrapped { amount });
    }

    /// The first seal of Hapi.
    fn quicken(&mut self) {
        if self.load.jar(Jar::Hapi, 1) {
            self.player.swift = 2.0;
        }
    }

    /// `raw` is the damage before Ward. `from` is where the hit came from.
    pub(super) fn hurt(&mut self, raw: f32, from: Vec2) {
        if self.phase != Phase::Fight || self.player.guard > 0.0 || self.player.is_stepping() {
            return;
        }
        if self.rng.chance(self.load.stats.evasion()) {
            self.player.guard = 0.3;
            self.events.push(Event::Evaded);
            self.quicken();
            if self.load.has(Power::EvadeMends) {
                self.mend(2.0);
            }
            if self.load.has(Power::MirrorDarts) {
                self.loose_mirror_darts();
            }
            return;
        }
        if self.player.breath {
            self.player.breath = false;
            self.player.guard = GUARD_SECONDS;
            self.events.push(Event::Blocked);
            return;
        }
        let amount = (raw * self.load.stats.damage_taken()).round().max(1.0);
        self.player.linen -= amount;
        self.player.guard = GUARD_SECONDS;
        self.player.since_hurt = 0.0;
        self.gains.linen_lost += amount;
        self.events.push(Event::Hurt { amount, from });
        self.tear_scrap(amount, from);
        if self.load.has(Power::SandVeil) {
            let at = self.player.pos;
            let damage = (8.0 + 3.0 * f32::from(self.hour)) * self.heka();
            self.burst(BurstKind::Sand, at, 150.0, damage, 340.0);
        }
        if self.player.linen <= 0.0 {
            self.face_death();
        }
    }

    fn tear_scrap(&mut self, amount: f32, from: Vec2) {
        let mut share = if self.load.gift() == Gift::Embalmed { 0.8 } else { 0.5 };
        let mut span = SCRAP_SECONDS;
        if self.load.jar(Jar::Imsety, 1) {
            share += 0.2;
            span *= 2.0;
        }
        // It lands near the foe, so taking it back is a risk.
        let toward = (from - self.player.pos).normalize_or(Vec2::X);
        let turn = Vec2::from_angle(self.rng.range(-1.0, 1.0));
        let at = self.player.pos + toward.rotate(turn) * self.rng.range(75.0, 115.0);
        let pos = self.clamp(at, 24.0);
        self.scraps.push(Scrap {
            pos,
            prev: self.player.pos,
            amount: (amount * share).max(1.0),
            age: 0.0,
            span,
        });
    }

    fn face_death(&mut self) {
        let player = &mut self.player;
        let share = if self.load.lives > 0 {
            self.load.lives -= 1;
            0.5
        } else if self.load.jar(Jar::Imsety, 2) && !player.spared {
            player.spared = true;
            0.3
        } else if self.load.has(Power::SecondLife) {
            self.load.powers[Power::SecondLife as usize] = 0;
            self.gains.ankh_broken = true;
            0.6
        } else {
            player.linen = 0.0;
            self.phase = Phase::Fallen(FALL_SECONDS);
            self.events.push(Event::Fell);
            return;
        };
        player.linen = (player.max_linen * share).max(1.0);
        player.guard = 1.6;
        let at = player.pos;
        self.events.push(Event::Risen);
        self.burst(BurstKind::Sand, at, 220.0, 0.0, 520.0);
    }

    fn loose_mirror_darts(&mut self) {
        let damage = 12.0 * self.load.stats.power(Stat::Heka);
        let from = self.player.pos;
        for index in 0..6 {
            let aim = index as f32 * std::f32::consts::TAU / 6.0;
            let mut shot = Shot::bare(ShotLook::Flame, from, aim, 420.0, damage);
            shot.motion = ShotMotion::Straight;
            shot.pierce = 1;
            shot.life = 0.6;
            self.shots.push(shot);
        }
    }
}
