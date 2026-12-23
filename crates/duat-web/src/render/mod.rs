//! Draws the world in four passes: the painted scene, the light, their
//! product, and everything that shines on top.

mod cloth;
mod decor;
mod fx;
pub mod look;
mod scene;

use glam::Vec2;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, WebGlTexture};

pub use fx::Taste;
pub use scene::Scene;

use crate::atlas;
use crate::gl::{self, Color, Drawer, Gl, Layer, Program, Target};

/// Kinds of the shape shader, in the unit of its first parameter.
pub mod shape {
    const fn kind(index: u8) -> f32 {
        index as f32 / 255.0
    }

    pub const DISC: f32 = kind(0);
    pub const LIGHT: f32 = kind(1);
    pub const THREAT: f32 = kind(2);
    pub const WAVE: f32 = kind(3);
    pub const PULSE: f32 = kind(4);
    pub const SWEEP: f32 = kind(5);
    pub const POOL: f32 = kind(6);
    pub const MARK: f32 = kind(7);
    pub const RAY: f32 = kind(8);
    pub const SUNLIGHT: f32 = kind(9);
    pub const BREATH: f32 = kind(10);
    pub const CHARGE: f32 = kind(11);
}

/// Area of the arena that every screen shows, whatever its form.
const SEEN_AREA: f32 = 1080.0 * 640.0;

/// The part of the world on screen.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub center: Vec2,
    pub half: Vec2,
}

impl View {
    pub fn new(width: f32, height: f32) -> Self {
        let zoom = (SEEN_AREA / (width * height).max(1.0)).sqrt();
        Self { center: Vec2::ZERO, half: Vec2::new(width, height) * zoom * 0.5 }
    }

    pub fn sees(&self, at: Vec2, margin: f32) -> bool {
        (at - self.center).abs().cmplt(self.half + Vec2::splat(margin)).all()
    }

    fn camera(&self) -> [f32; 4] {
        // The world has y down, clip space has y up.
        [self.center.x, self.center.y, 1.0 / self.half.x, -1.0 / self.half.y]
    }
}

/// The lists of one frame, from the ground up.
#[derive(Default)]
pub struct Layers {
    /// Sprites that lie on the floor.
    pub litter: Layer,
    /// Shapes on the floor. They shine by themselves.
    pub ground: Layer,
    pub bodies: Layer,
    pub dust: Layer,
    lights: Layer,
    /// Shapes and sprites on top of the lit picture.
    pub air: Layer,
    pub sparks: Layer,
    pub text: Layer,
}

impl Layers {
    /// Adds a lamp. `power` of one doubles the paint of the scene at its middle.
    pub fn light(&mut self, at: Vec2, radius: f32, color: Color, power: f32) {
        let half = Vec2::splat(radius);
        // The buffer holds half values.
        let color = color.alpha(power * 0.5);
        self.lights.shape(at, half, 0.0, color, [shape::LIGHT, 0.0, 0.0, 0.0]);
    }
}

/// Settings of the floor and the picture for one frame.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub floor: i32,
    pub ambient: [f32; 3],
    pub half: Vec2,
    pub streams: [f32; 8],
    pub hurt: f32,
    pub fallen: f32,
    pub eclipse: f32,
}

pub struct Renderer {
    gl: Gl,
    canvas: HtmlCanvasElement,
    drawer: Drawer,
    sprite: Program,
    shape: Program,
    floor: Program,
    composite: Program,
    atlas: WebGlTexture,
    scene: Target,
    light: Target,
    /// Pixels of the canvas for one CSS pixel.
    density: f32,
    pub layers: Layers,
}

impl Renderer {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, String> {
        let options = js_sys::Object::new();
        for (name, value) in [("alpha", false), ("antialias", false), ("depth", false)] {
            let _ = js_sys::Reflect::set(&options, &name.into(), &value.into());
        }
        let _ =
            js_sys::Reflect::set(&options, &"powerPreference".into(), &"high-performance".into());
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()
            .flatten()
            .ok_or("This browser does not offer WebGL2.")?
            .unchecked_into();
        // Half floats are optional. Eight bits also work, with more banding.
        let float = gl.get_extension("EXT_color_buffer_float").ok().flatten().is_some()
            || gl.get_extension("EXT_color_buffer_half_float").ok().flatten().is_some();
        let quad = include_str!("../../shaders/quad.vert");
        let cover = include_str!("../../shaders/cover.vert");
        let program = |name: &str, vertex, fragment| {
            Program::new(&gl, vertex, fragment).map_err(|log| format!("{name}: {log}"))
        };
        let atlas = gl::upload_atlas(&gl, &atlas::decode()?)?;
        gl.disable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        Ok(Self {
            drawer: Drawer::new(&gl)?,
            sprite: program("sprite", quad, include_str!("../../shaders/sprite.frag"))?,
            shape: program("shape", quad, include_str!("../../shaders/shape.frag"))?,
            floor: program("floor", cover, include_str!("../../shaders/floor.frag"))?,
            composite: program("composite", cover, include_str!("../../shaders/composite.frag"))?,
            atlas,
            scene: Target::new(&gl, false)?,
            light: Target::new(&gl, float)?,
            density: 1.0,
            layers: Layers::default(),
            gl,
            canvas,
        })
    }

    /// Sets how many canvas pixels one CSS pixel gets.
    pub fn set_density(&mut self, density: f32) {
        self.density = density;
    }

    /// Fits the canvas to its box on the page and returns the view.
    pub fn fit(&mut self) -> Result<View, String> {
        let (wide, high) = (self.canvas.client_width() as f32, self.canvas.client_height() as f32);
        let width = (wide * self.density).round().max(1.0);
        let height = (high * self.density).round().max(1.0);
        if self.canvas.width() != width as u32 || self.canvas.height() != height as u32 {
            self.canvas.set_width(width as u32);
            self.canvas.set_height(height as u32);
        }
        self.scene.resize(&self.gl, width as i32, height as i32)?;
        self.light.resize(&self.gl, width as i32 / 4, height as i32 / 4)?;
        Ok(View::new(width, height))
    }

    /// Draws and empties the layers.
    pub fn draw(&mut self, view: &View, mood: &Mood, time: f32) {
        let gl = &self.gl;
        let layers = &mut self.layers;
        gl::bind_texture(gl, 0, &self.atlas);
        for program in [&self.sprite, &self.shape] {
            program.bind(gl);
            program.set4(gl, "u_camera", view.camera());
        }
        self.sprite.bind(gl);
        self.sprite.set_int(gl, "u_atlas", 0);
        self.shape.bind(gl);
        self.shape.set(gl, "u_time", time);

        // Paint. The alpha channel keeps how much a point shines by itself.
        self.scene.bind(gl);
        gl.disable(Gl::BLEND);
        self.floor.bind(gl);
        let half = view.half;
        self.floor.set4(gl, "u_view", [view.center.x, view.center.y, half.x, half.y]);
        self.floor.set2(gl, "u_half", mood.half.to_array());
        self.floor.set(gl, "u_time", time);
        self.floor.set_int(gl, "u_realm", mood.floor);
        self.floor.set4s(gl, "u_streams", &mood.streams);
        gl::cover(gl);
        gl.enable(Gl::BLEND);

        let covering = || {
            gl.blend_func_separate(
                Gl::ONE,
                Gl::ONE_MINUS_SRC_ALPHA,
                Gl::ZERO,
                Gl::ONE_MINUS_SRC_ALPHA,
            );
        };
        covering();
        self.sprite.bind(gl);
        self.drawer.draw(gl, &mut layers.litter);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        self.shape.bind(gl);
        self.drawer.draw(gl, &mut layers.ground);
        covering();
        self.sprite.bind(gl);
        self.drawer.draw(gl, &mut layers.bodies);
        self.shape.bind(gl);
        self.drawer.draw(gl, &mut layers.dust);

        // Light.
        self.light.bind(gl);
        let [r, g, b] = mood.ambient.map(|value| value * 0.5);
        gl.clear_color(r, g, b, 1.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.blend_func(Gl::ONE, Gl::ONE);
        self.drawer.draw(gl, &mut layers.lights);

        // Picture.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, self.canvas.width() as i32, self.canvas.height() as i32);
        gl.disable(Gl::BLEND);
        gl::bind_texture(gl, 1, &self.scene.texture);
        gl::bind_texture(gl, 2, &self.light.texture);
        self.composite.bind(gl);
        self.composite.set_int(gl, "u_scene", 1);
        self.composite.set_int(gl, "u_light", 2);
        self.composite.set(gl, "u_time", time);
        self.composite.set3(gl, "u_state", [mood.hurt, mood.fallen, mood.eclipse]);
        gl::cover(gl);

        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        self.shape.bind(gl);
        self.drawer.draw(gl, &mut layers.air);
        self.sprite.bind(gl);
        self.drawer.draw(gl, &mut layers.sparks);
        self.drawer.draw(gl, &mut layers.text);
    }
}
