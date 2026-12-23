//! Things that make an arena look lived in. They never touch the simulation.

use duat_core::content::hours::Realm;
use duat_core::rng::Rng;
use glam::Vec2;

use super::View;
use super::look::{self, EMBER, GOLD, RealmLook};
use crate::atlas::{PROPS_BRAZIER, SIGNS_FLOOR, Sprite};
use crate::gl::{Color, Layer, Quad};

struct Thing {
    sprite: Sprite,
    frame: usize,
    at: Vec2,
    scale: Vec2,
    turn: f32,
    color: Color,
}

pub struct Decor {
    pub look: RealmLook,
    litter: Vec<Thing>,
    /// Behind the arena, drawn before the figures.
    behind: Vec<Thing>,
    /// In front of the arena, drawn after them.
    front: Vec<Thing>,
    braziers: Vec<Vec2>,
}

impl Decor {
    pub fn new(realm: Realm, half: Vec2, seed: u64) -> Self {
        let look = look::realm(realm);
        let mut rng = Rng::new(seed);
        let mut litter = Vec::new();
        for _ in 0..26 {
            let (sprite, size) = rng.pick(look.litter);
            let at = Vec2::new(rng.range(-0.95, 0.95), rng.range(-0.93, 0.93)) * half;
            let scale = size / sprite.height * rng.range(0.8, 1.15);
            let mirror = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let color = Color::WHITE.scale(0.72).alpha(0.88);
            let scale = Vec2::new(scale * mirror, scale);
            litter.push(Thing { sprite, frame: 0, at, scale, turn: 0.0, color });
        }
        for _ in 0..9 {
            let at = Vec2::new(rng.range(-0.85, 0.85), rng.range(-0.8, 0.8)) * half;
            let color = Color::rgb(0x0c_08_14).alpha(0.30);
            litter.push(Thing {
                sprite: SIGNS_FLOOR,
                frame: rng.below(SIGNS_FLOOR.frames),
                at,
                scale: Vec2::splat(rng.range(0.9, 1.7)),
                turn: rng.range(-0.25, 0.25),
                color,
            });
        }
        litter.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));

        let mut stand = |y: f32, dim: f32| -> Vec<Thing> {
            let count = (half.x * 2.0 / 230.0) as i32;
            (0..=count)
                .map(|index| {
                    let (sprite, size) = look.walls[index as usize % look.walls.len()];
                    let share = index as f32 / count as f32 * 2.0 - 1.0;
                    let x = share * (half.x + 30.0) + rng.range(-18.0, 18.0);
                    let scale = size / sprite.height;
                    // Placed by the foot of the drawing.
                    let at = Vec2::new(x, y - size * 0.42);
                    let color = Color::WHITE.scale(dim);
                    Thing { sprite, frame: 0, at, scale: Vec2::splat(scale), turn: 0.0, color }
                })
                .collect()
        };
        let behind = stand(-half.y - 34.0, 0.78);
        let front = stand(half.y + 118.0, 0.42);

        let mut braziers = Vec::new();
        for x in [-1.0, 0.0, 1.0] {
            braziers.push(Vec2::new(x * (half.x - 40.0), -half.y - 8.0));
            braziers.push(Vec2::new(x * (half.x - 40.0), half.y + 40.0));
        }
        Self { look, litter, behind, front, braziers }
    }

    fn put(things: &[Thing], layer: &mut Layer, view: &View) {
        for thing in things {
            if view.sees(thing.at, 150.0) {
                let quad = Quad {
                    scale: thing.scale,
                    turn: thing.turn,
                    color: thing.color,
                    ..Quad::at(thing.at, 1.0)
                };
                layer.sprite(thing.sprite, thing.frame, quad);
            }
        }
    }

    pub fn draw_ground(&self, layer: &mut Layer, view: &View) {
        Self::put(&self.litter, layer, view);
    }

    pub fn draw_behind(&self, layer: &mut Layer, view: &View, time: f32) {
        Self::put(&self.behind, layer, view);
        self.draw_braziers(layer, view, time, |at| at.y < 0.0);
    }

    pub fn draw_front(&self, layer: &mut Layer, view: &View, time: f32) {
        self.draw_braziers(layer, view, time, |at| at.y > 0.0);
        Self::put(&self.front, layer, view);
    }

    fn draw_braziers(
        &self,
        layer: &mut Layer,
        view: &View,
        time: f32,
        wanted: impl Fn(&Vec2) -> bool,
    ) {
        for &at in self.braziers.iter().filter(|at| wanted(at)) {
            if view.sees(at, 80.0) {
                let frame = (time * 7.0 + at.x) as usize;
                let size = 74.0;
                let quad = Quad::at(at - Vec2::new(0.0, 26.0), size / PROPS_BRAZIER.height);
                layer.sprite(PROPS_BRAZIER, frame, quad);
            }
        }
    }

    /// Calls `light` with the place, radius and colour of every flame.
    pub fn lights(&self, time: f32, mut light: impl FnMut(Vec2, f32, Color, f32)) {
        for &at in &self.braziers {
            let flicker = 0.86 + 0.14 * (time * 9.0 + at.x).sin() * (time * 5.3 + at.y).cos();
            light(at - Vec2::new(0.0, 44.0), 250.0 * flicker, EMBER.mix(GOLD, 0.4), 0.62);
        }
    }
}
