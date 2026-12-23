//! The living linen: loose ends that trail behind the mummy, and the strips
//! that hold its weapons.

use glam::Vec2;

use super::look::INK;
use crate::gl::{Color, Layer};

/// Distance between two points of a loose end.
const LINK: f32 = 4.6;

struct End {
    /// Where it is tied, from the middle of the mummy. Mirrored with it.
    knot: Vec2,
    width: f32,
    points: Vec<Vec2>,
    before: Vec<Vec2>,
}

pub struct Cloth {
    ends: Vec<End>,
}

impl Cloth {
    pub fn new(at: Vec2) -> Self {
        let end = |knot: (f32, f32), links: usize, width: f32| {
            let points = vec![at + Vec2::from(knot); links];
            End { knot: knot.into(), width, before: points.clone(), points }
        };
        Self { ends: vec![end((-14.0, -29.0), 13, 2.9), end((-10.0, -8.0), 10, 2.5)] }
    }

    /// Verlet steps. `wind` is a speed in world units per second.
    pub fn update(&mut self, at: Vec2, facing: f32, wind: Vec2, time: f32, dt: f32) {
        let dt = dt.min(1.0 / 30.0);
        for (which, end) in self.ends.iter_mut().enumerate() {
            let knot = at + end.knot * Vec2::new(facing, 1.0);
            let last = end.points.len() - 1;
            for index in 1..=last {
                let point = end.points[index];
                let along = index as f32 / last as f32;
                let flutter = (time * 6.4 + which as f32 * 2.1 - along * 5.5).sin();
                let breeze = Vec2::new(-facing * 520.0, 210.0 + 760.0 * flutter * along);
                let drag = (point - end.before[index]) * 0.86;
                end.before[index] = point;
                end.points[index] = point + drag + (breeze + wind * 6.0) * dt * dt;
            }
            end.points[0] = knot;
            for _ in 0..3 {
                for index in 1..=last {
                    let away = end.points[index] - end.points[index - 1];
                    let distance = away.length().max(0.001);
                    end.points[index] = end.points[index - 1] + away * (LINK / distance).min(1.0);
                }
            }
        }
    }

    pub fn draw(&self, layer: &mut Layer, (light, shade): (Color, Color), alpha: f32) {
        for end in &self.ends {
            // Wide in the middle and cut at the end, like a torn strip.
            let shape = |along: f32| 0.72 + 0.5 * (along * 2.6).sin() - 0.35 * along;
            let width = end.width;
            layer.band(&end.points, |at| width * shape(at) + 1.5, INK.alpha(alpha), 0.0);
            let linen = light.mix(shade, 0.55).alpha(alpha);
            layer.band(&end.points, |at| width * shape(at), linen, 0.0);
        }
    }
}

/// Draws a strip from the mummy to the handle of a weapon.
pub fn strip(
    layer: &mut Layer,
    from: Vec2,
    to: Vec2,
    time: f32,
    (light, shade): (Color, Color),
    alpha: f32,
) {
    let along = to - from;
    let length = along.length();
    // Short strips hang, long ones are tight.
    let slack = (52.0 - length * 0.42).max(3.0);
    let sway = along.perp().normalize_or_zero() * (time * 4.0 + from.x * 0.01).sin() * slack * 0.3;
    let bend = from.midpoint(to) + Vec2::new(0.0, slack * 0.6) + sway;
    let points: [Vec2; 13] = std::array::from_fn(|index| {
        let t = index as f32 / 12.0;
        from.lerp(bend, t).lerp(bend.lerp(to, t), t)
    });
    layer.band(&points, |_| 3.3, INK.alpha(alpha), 0.0);
    layer.band(&points, |at| 1.9 - 0.3 * at, light.mix(shade, 0.45).alpha(alpha), 0.0);
}
