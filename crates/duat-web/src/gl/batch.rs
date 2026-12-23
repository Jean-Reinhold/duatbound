//! Lists of textured quads, and the buffer that draws them.

use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use web_sys::{WebGlBuffer, WebGlVertexArrayObject};

use super::Gl;
use crate::atlas::{ATLAS_SIZE, SIGNS_BAND, Sprite};

/// Quads that 16 bit indices can address.
const MOST_QUADS: usize = 16_384;

/// Straight colour with alpha, eight bits each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
#[repr(transparent)]
pub struct Color([u8; 4]);

impl Color {
    pub const WHITE: Self = Self([255; 4]);

    pub const fn rgb(hex: u32) -> Self {
        Self([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255])
    }

    pub fn alpha(self, alpha: f32) -> Self {
        let [r, g, b, a] = self.0;
        Self([r, g, b, (f32::from(a) * alpha.clamp(0.0, 1.0)) as u8])
    }

    pub fn mix(self, other: Self, share: f32) -> Self {
        let share = share.clamp(0.0, 1.0);
        let mut mixed = self.0;
        for (mine, theirs) in mixed.iter_mut().zip(other.0) {
            *mine = (f32::from(*mine) + (f32::from(theirs) - f32::from(*mine)) * share) as u8;
        }
        Self(mixed)
    }

    pub fn scale(self, factor: f32) -> Self {
        let [r, g, b, a] = self.0;
        let dim = |value: u8| (f32::from(value) * factor).clamp(0.0, 255.0) as u8;
        Self([dim(r), dim(g), dim(b), a])
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: Color,
    /// Meaning depends on the shader. See `sprite.frag` and `shape.frag`.
    fx: [u8; 4],
}

/// How to place a sprite.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub at: Vec2,
    /// World units for one atlas pixel, on each axis. Negative values mirror.
    pub scale: Vec2,
    pub turn: f32,
    pub color: Color,
    /// Zero to one: how far the sprite turns white.
    pub flash: f32,
    /// Zero to one: how far the sprite adds light instead of covering.
    pub glow: f32,
    /// Zero to one: how far `color` replaces the colours of the sprite.
    pub solid: f32,
}

impl Quad {
    pub const fn at(at: Vec2, scale: f32) -> Self {
        Self {
            at,
            scale: Vec2::splat(scale),
            turn: 0.0,
            color: Color::WHITE,
            flash: 0.0,
            glow: 0.0,
            solid: 0.0,
        }
    }
}

/// The buffers on the GPU. All layers share them.
pub struct Drawer {
    array: WebGlVertexArrayObject,
    buffer: WebGlBuffer,
}

impl Drawer {
    pub fn new(gl: &Gl) -> Result<Self, String> {
        let array = gl.create_vertex_array().ok_or("the browser gave no vertex array")?;
        let buffer = gl.create_buffer().ok_or("the browser gave no buffer")?;
        let indices = gl.create_buffer().ok_or("the browser gave no buffer")?;
        gl.bind_vertex_array(Some(&array));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        let stride = size_of::<Vertex>() as i32;
        for (index, count, kind, normal, offset) in [
            (0, 2, Gl::FLOAT, false, 0),
            (1, 2, Gl::FLOAT, false, 8),
            (2, 4, Gl::UNSIGNED_BYTE, true, 16),
            (3, 4, Gl::UNSIGNED_BYTE, true, 20),
        ] {
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_with_i32(index, count, kind, normal, stride, offset);
        }
        let corners: Vec<u16> = (0..MOST_QUADS)
            .flat_map(|quad| [0, 1, 2, 2, 1, 3].map(|corner| (quad * 4 + corner) as u16))
            .collect();
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&indices));
        gl.buffer_data_with_u8_array(
            Gl::ELEMENT_ARRAY_BUFFER,
            bytemuck::cast_slice(&corners),
            Gl::STATIC_DRAW,
        );
        gl.bind_vertex_array(None);
        Ok(Self { array, buffer })
    }

    /// Draws a layer with the program that is bound, and empties it.
    pub fn draw(&self, gl: &Gl, layer: &mut Layer) {
        if layer.vertices.is_empty() {
            return;
        }
        gl.bind_vertex_array(Some(&self.array));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        for part in layer.vertices.chunks(MOST_QUADS * 4) {
            gl.buffer_data_with_u8_array(
                Gl::ARRAY_BUFFER,
                bytemuck::cast_slice(part),
                Gl::STREAM_DRAW,
            );
            let count = part.len() / 4 * 6;
            gl.draw_elements_with_i32(Gl::TRIANGLES, count as i32, Gl::UNSIGNED_SHORT, 0);
        }
        gl.bind_vertex_array(None);
        layer.vertices.clear();
    }
}

/// Quads that are drawn together, in the order they were added.
#[derive(Default)]
pub struct Layer {
    vertices: Vec<Vertex>,
}

impl Layer {
    /// Corners in the order top left, top right, bottom left, bottom right.
    pub fn corners(&mut self, pos: [Vec2; 4], uv: [Vec2; 4], color: Color, fx: [f32; 4]) {
        let fx = fx.map(|value| (value.clamp(0.0, 1.0) * 255.0) as u8);
        self.vertices.extend(pos.into_iter().zip(uv).map(|(pos, uv)| Vertex {
            pos: pos.to_array(),
            uv: uv.to_array(),
            color,
            fx,
        }));
    }

    pub fn sprite(&mut self, sprite: Sprite, frame: usize, quad: Quad) {
        let frame = sprite.frame(frame);
        let turn = Vec2::from_angle(quad.turn);
        let near = Vec2::new(frame.left, frame.top);
        let far = near + Vec2::new(frame.width, frame.height);
        let place = |x: f32, y: f32| quad.at + turn.rotate(Vec2::new(x, y) * quad.scale);
        let pos = [
            place(near.x, near.y),
            place(far.x, near.y),
            place(near.x, far.y),
            place(far.x, far.y),
        ];
        let (left, top) = (frame.x / ATLAS_SIZE[0], frame.y / ATLAS_SIZE[1]);
        let right = (frame.x + frame.width) / ATLAS_SIZE[0];
        let bottom = (frame.y + frame.height) / ATLAS_SIZE[1];
        let uv = [
            Vec2::new(left, top),
            Vec2::new(right, top),
            Vec2::new(left, bottom),
            Vec2::new(right, bottom),
        ];
        self.corners(pos, uv, quad.color, [quad.flash, quad.glow, quad.solid, 0.0]);
    }

    /// A quad whose texture coordinates run from -1 to 1, for the shape shader.
    pub fn shape(&mut self, at: Vec2, half: Vec2, turn: f32, color: Color, fx: [f32; 4]) {
        let turn = Vec2::from_angle(turn);
        let uv = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(Vec2::from);
        let pos = uv.map(|corner| at + turn.rotate(corner * half));
        self.corners(pos, uv, color, fx);
    }

    /// A band along a line of points. `width` gives its half width at each point,
    /// for a position along the band from zero to one.
    pub fn band(&mut self, points: &[Vec2], width: impl Fn(f32) -> f32, color: Color, glow: f32) {
        // The sprite is trimmed to its white part, so the border lies around it.
        let white = SIGNS_BAND.frame(0);
        let x = (white.x + white.width / 2.0) / ATLAS_SIZE[0];
        let soft = white.height / 6.0;
        let top = Vec2::new(x, (white.y - soft) / ATLAS_SIZE[1]);
        let bottom = Vec2::new(x, (white.y + white.height + soft) / ATLAS_SIZE[1]);
        let grown = 1.0 + 2.0 * soft / white.height;

        let last = points.len().saturating_sub(1);
        let side = |index: usize| {
            let along = points[(index + 1).min(last)] - points[index.saturating_sub(1)];
            along.perp().normalize_or_zero() * width(index as f32 / last as f32) * grown
        };
        for index in 0..last {
            let (near, far) = (side(index), side(index + 1));
            let (from, to) = (points[index], points[index + 1]);
            let pos = [from - near, to - far, from + near, to + far];
            self.corners(pos, [top, top, bottom, bottom], color, [0.0, glow, 0.0, 0.0]);
        }
    }
}
