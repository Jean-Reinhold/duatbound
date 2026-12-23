//! A small PCG32 generator.
//!
//! The game owns its generator because a saved run must replay the same night
//! after a dependency update.

use std::f32::consts::TAU;

use glam::Vec2;
use serde::{Deserialize, Serialize};

const STEP: u64 = 6_364_136_223_846_793_005;
const STREAM: u64 = 1_442_695_040_888_963_407;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut rng = Self { state: seed.wrapping_add(STREAM) };
        rng.next_u32();
        rng
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(STEP).wrapping_add(STREAM);
        let mixed = (((old >> 18) ^ old) >> 27) as u32;
        mixed.rotate_right((old >> 59) as u32)
    }

    /// Splits off a generator, so one system cannot shift the rolls of another.
    #[must_use]
    pub fn fork(&mut self) -> Self {
        let high = u64::from(self.next_u32());
        Self::new((high << 32) | u64::from(self.next_u32()))
    }

    /// A value in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// An index in `0..count`. `count` must not be zero.
    pub fn below(&mut self, count: usize) -> usize {
        ((u64::from(self.next_u32()) * count as u64) >> 32) as usize
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }

    pub fn angle(&mut self) -> f32 {
        self.unit() * TAU
    }

    /// A point in the ring between `inner` and `outer` around the origin.
    pub fn ring(&mut self, inner: f32, outer: f32) -> Vec2 {
        Vec2::from_angle(self.angle()) * self.range(inner, outer)
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    /// An index chosen in proportion to its weight, or `None` if all are zero.
    pub fn weighted(&mut self, weights: impl Iterator<Item = f32> + Clone) -> Option<usize> {
        let total: f32 = weights.clone().sum();
        if total <= 0.0 {
            return None;
        }
        let mut roll = self.unit() * total;
        let mut last = None;
        for (index, weight) in weights.enumerate() {
            if weight <= 0.0 {
                continue;
            }
            last = Some(index);
            if roll < weight {
                break;
            }
            roll -= weight;
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_never_returns_a_zero_weight() {
        let mut rng = Rng::new(7);
        for _ in 0..10_000 {
            let index = rng.weighted([0.0, 1.0, 0.0, 3.0, 0.0].into_iter()).unwrap();
            assert!(index == 1 || index == 3);
        }
        assert_eq!(rng.weighted([0.0, 0.0].into_iter()), None);
    }

    #[test]
    fn below_covers_the_whole_range() {
        let mut rng = Rng::new(1);
        let mut seen = [false; 5];
        for _ in 0..1_000 {
            seen[rng.below(5)] = true;
        }
        assert_eq!(seen, [true; 5]);
    }
}
