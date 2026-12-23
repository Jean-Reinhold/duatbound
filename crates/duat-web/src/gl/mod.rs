//! A thin layer over WebGL2: programs, textures and render targets.

mod batch;

use std::cell::RefCell;
use std::collections::HashMap;

pub use batch::{Color, Drawer, Layer, Quad};
use web_sys::{WebGl2RenderingContext, WebGlFramebuffer, WebGlProgram, WebGlTexture};
use web_sys::{WebGlShader, WebGlUniformLocation};

use crate::atlas::Pixels;

pub type Gl = WebGl2RenderingContext;

pub struct Program {
    raw: WebGlProgram,
    uniforms: RefCell<HashMap<&'static str, Option<WebGlUniformLocation>>>,
}

impl Program {
    pub fn new(gl: &Gl, vertex: &str, fragment: &str) -> Result<Self, String> {
        let raw = gl.create_program().ok_or("the browser gave no shader program")?;
        for (kind, source) in [(Gl::VERTEX_SHADER, vertex), (Gl::FRAGMENT_SHADER, fragment)] {
            let shader = compile(gl, kind, source)?;
            gl.attach_shader(&raw, &shader);
            gl.delete_shader(Some(&shader));
        }
        gl.link_program(&raw);
        if gl.get_program_parameter(&raw, Gl::LINK_STATUS).is_falsy() {
            return Err(gl.get_program_info_log(&raw).unwrap_or_default());
        }
        Ok(Self { raw, uniforms: RefCell::new(HashMap::new()) })
    }

    pub fn bind(&self, gl: &Gl) {
        gl.use_program(Some(&self.raw));
    }

    fn at(&self, gl: &Gl, name: &'static str) -> Option<WebGlUniformLocation> {
        self.uniforms
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.raw, name))
            .clone()
    }

    pub fn set_int(&self, gl: &Gl, name: &'static str, value: i32) {
        gl.uniform1i(self.at(gl, name).as_ref(), value);
    }

    pub fn set(&self, gl: &Gl, name: &'static str, value: f32) {
        gl.uniform1f(self.at(gl, name).as_ref(), value);
    }

    pub fn set2(&self, gl: &Gl, name: &'static str, [x, y]: [f32; 2]) {
        gl.uniform2f(self.at(gl, name).as_ref(), x, y);
    }

    pub fn set3(&self, gl: &Gl, name: &'static str, [x, y, z]: [f32; 3]) {
        gl.uniform3f(self.at(gl, name).as_ref(), x, y, z);
    }

    pub fn set4(&self, gl: &Gl, name: &'static str, [x, y, z, w]: [f32; 4]) {
        gl.uniform4f(self.at(gl, name).as_ref(), x, y, z, w);
    }

    /// Sets an array of `vec4`.
    pub fn set4s(&self, gl: &Gl, name: &'static str, values: &[f32]) {
        gl.uniform4fv_with_f32_array(self.at(gl, name).as_ref(), values);
    }
}

fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, String> {
    let shader = gl.create_shader(kind).ok_or("the browser gave no shader")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).is_falsy() {
        return Err(gl.get_shader_info_log(&shader).unwrap_or_default());
    }
    Ok(shader)
}

pub fn bind_texture(gl: &Gl, unit: u32, texture: &WebGlTexture) {
    gl.active_texture(Gl::TEXTURE0 + unit);
    gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
}

fn filter(gl: &Gl, smaller: u32) {
    for (name, value) in [
        (Gl::TEXTURE_MIN_FILTER, smaller),
        (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
    }
}

pub fn upload_atlas(gl: &Gl, pixels: &Pixels) -> Result<WebGlTexture, String> {
    let texture = gl.create_texture().ok_or("the browser gave no texture")?;
    bind_texture(gl, 0, &texture);
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        Gl::RGBA as i32,
        pixels.width as i32,
        pixels.height as i32,
        0,
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        Some(&pixels.data),
    )
    .map_err(|error| format!("{error:?}"))?;
    gl.generate_mipmap(Gl::TEXTURE_2D);
    filter(gl, Gl::LINEAR_MIPMAP_LINEAR);
    // The padding between sprites is wide enough for three levels.
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAX_LEVEL, 3);
    Ok(texture)
}

/// A texture that a pass can draw into.
pub struct Target {
    framebuffer: WebGlFramebuffer,
    pub texture: WebGlTexture,
    size: (i32, i32),
    /// Half floats keep dark gradients smooth where the browser allows them.
    float: bool,
}

impl Target {
    pub fn new(gl: &Gl, float: bool) -> Result<Self, String> {
        let framebuffer = gl.create_framebuffer().ok_or("the browser gave no framebuffer")?;
        let texture = gl.create_texture().ok_or("the browser gave no texture")?;
        Ok(Self { framebuffer, texture, size: (0, 0), float })
    }

    pub fn resize(&mut self, gl: &Gl, width: i32, height: i32) -> Result<(), String> {
        let size = (width.max(1), height.max(1));
        if self.size == size {
            return Ok(());
        }
        self.size = size;
        let (inner, kind) =
            if self.float { (Gl::RGBA16F, Gl::HALF_FLOAT) } else { (Gl::RGBA8, Gl::UNSIGNED_BYTE) };
        bind_texture(gl, 0, &self.texture);
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            inner as i32,
            size.0,
            size.1,
            0,
            Gl::RGBA,
            kind,
            None,
        )
        .map_err(|error| format!("{error:?}"))?;
        filter(gl, Gl::LINEAR);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.framebuffer));
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(&self.texture),
            0,
        );
        Ok(())
    }

    /// Sends the next draw calls into this target.
    pub fn bind(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.framebuffer));
        gl.viewport(0, 0, self.size.0, self.size.1);
    }
}

/// Draws one triangle that covers the whole target.
pub fn cover(gl: &Gl) {
    gl.draw_arrays(Gl::TRIANGLES, 0, 3);
}
