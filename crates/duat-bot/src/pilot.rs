//! Walks the mummy. It looks a moment ahead in every direction and takes the
//! one with the least danger and the most to gain.

use std::f32::consts::TAU;

use duat_core::Vec2;
use duat_core::rng::Rng;
use duat_core::world::{Input, Loot, Mood, STEPS_PER_SECOND, World, ZoneKind};

const DIRECTIONS: usize = 16;

pub struct Pilot {
    rng: Rng,
    skill: f32,
    wait: u32,
    steer: Vec2,
    step: bool,
}

impl Pilot {
    pub fn new(seed: u64, skill: f32) -> Self {
        Self {
            rng: Rng::new(seed ^ 0x9E37_79B9_7F4A_7C15),
            skill: skill.clamp(0.0, 1.0),
            wait: 0,
            steer: Vec2::ZERO,
            step: false,
        }
    }

    pub fn steer(&mut self, world: &World) -> Input {
        if self.wait == 0 {
            // A reaction time from 80 to 280 milliseconds.
            let delay = 0.08 + 0.2 * (1.0 - self.skill);
            self.wait = (delay * STEPS_PER_SECOND as f32) as u32;
            self.decide(world);
        }
        self.wait -= 1;
        Input { steer: self.steer, step: std::mem::take(&mut self.step) }
    }

    fn decide(&mut self, world: &World) {
        let at = world.player.pos;
        let speed = 212.0 * world.load.stats.stride_factor();
        let noise = 9.0 * (1.0 - self.skill);
        let mut best = (f32::INFINITY, Vec2::ZERO);
        for index in 0..=DIRECTIONS {
            let dir = if index == DIRECTIONS {
                Vec2::ZERO
            } else {
                Vec2::from_angle(index as f32 * TAU / DIRECTIONS as f32)
            };
            let near = danger(world, at + dir * speed * 0.18, 0.18);
            let far = danger(world, at + dir * speed * 0.5, 0.5);
            let turn = (1.0 - dir.dot(self.steer)) * 1.5;
            let cost = near * 1.3 + far - gain(world, at + dir * speed * 0.35)
                + turn
                + self.rng.range(0.0, noise);
            if cost < best.0 {
                best = (cost, dir);
            }
        }
        self.steer = best.1;
        // A sand step when even the best direction ends in a hit.
        let trapped = danger(world, at + best.1 * speed * 0.16, 0.16) > 60.0;
        self.step = trapped && world.player.step_wait <= 0.0 && self.rng.chance(self.skill);
    }
}

/// Expected harm at a place after `ahead` seconds.
fn danger(world: &World, at: Vec2, ahead: f32) -> f32 {
    let mut sum = 0.0;
    for foe in &world.foes {
        if foe.mood == Mood::Hidden || foe.veil > 0.8 {
            continue;
        }
        let then = foe.pos + foe.vel * ahead;
        let gap = then.distance(at) - foe.radius - 14.0;
        sum += if gap < 4.0 { 90.0 } else { 700.0 / (gap * gap + 60.0) * 6.0 };
        if foe.mood == Mood::Windup && foe.aim.length_squared() < 1.5 {
            // Out of the line of a charge.
            let to = at - foe.pos;
            let along = to.dot(foe.aim);
            if along > 0.0 && along < 380.0 && to.perp_dot(foe.aim).abs() < foe.radius + 24.0 {
                sum += 34.0;
            }
        }
    }
    for bolt in &world.bolts {
        let then = bolt.pos + bolt.vel * ahead;
        let gap = then.distance(at) - bolt.radius - 14.0;
        sum += if gap < 5.0 { 80.0 } else { 500.0 / (gap * gap + 40.0) };
    }
    for threat in &world.threats {
        let gap = threat.at.distance(at) - threat.radius - 10.0;
        if gap < 0.0 {
            sum += 45.0 + 45.0 * (threat.age / threat.delay);
        }
    }
    for ring in &world.rings {
        let to = at - ring.at;
        let gap = to.length() - (ring.radius + 265.0 * ahead);
        if gap.abs() < 24.0 && !ring.is_gap(to.to_angle()) {
            sum += 70.0;
        }
    }
    for zone in &world.zones {
        if zone.kind == ZoneKind::FoeFire && zone.at.distance(at) < zone.radius + 8.0 {
            sum += 45.0;
        }
    }
    let edge = (world.half - at.abs()).min_element();
    if edge < 110.0 {
        sum += (110.0 - edge) * 0.22;
    }
    sum
}

/// What the place offers: loot, linen, light and foes in range.
fn gain(world: &World, at: Vec2) -> f32 {
    let mut sum = 0.0;
    let hungry = 1.0 - world.player.linen / world.player.max_linen;
    for pickup in &world.pickups {
        let worth = match pickup.loot {
            Loot::Deben(value) => 2.0 + value as f32,
            Loot::Bread => 30.0 * hungry,
            Loot::Chest => 40.0,
        };
        sum += worth * 60.0 / (pickup.pos.distance(at) + 60.0);
    }
    for scrap in &world.scraps {
        sum += (scrap.amount * 5.0 + 18.0 * hungry) * 60.0 / (scrap.pos.distance(at) + 40.0);
    }
    if world.barque.glow > 0.3 {
        let gap = (world.barque.pos.distance(at) - world.barque.radius * 0.6).max(0.0);
        sum += 14.0 * 120.0 / (gap + 120.0);
    }
    // Weapons only work when somebody is in range.
    let reach = world.arms.iter().map(|arm| world.reach_of(arm)).fold(0.0, f32::max) * 0.8;
    let nearest = world
        .foes
        .iter()
        .filter(|foe| foe.can_be_seen())
        .map(|foe| foe.pos.distance(at) - foe.radius)
        .fold(f32::INFINITY, f32::min);
    if nearest.is_finite() {
        sum -= (nearest - reach).max(0.0) * 0.09;
    }
    sum
}
