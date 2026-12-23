//! The sprite table that the build script generates, and its texture.

/// A drawing with one or more frames.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    first: usize,
    pub frames: usize,
    /// Size of one frame in atlas pixels, with its empty border.
    pub width: f32,
    pub height: f32,
}

/// Where the visible part of a frame lies in the atlas.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Corner of the visible part, measured from the middle of the frame.
    pub left: f32,
    pub top: f32,
}

impl Sprite {
    /// The frame, counted in a circle.
    pub fn frame(self, index: usize) -> &'static Frame {
        &FRAMES[self.first + index % self.frames]
    }
}

include!(concat!(env!("OUT_DIR"), "/atlas.rs"));

static TEXTURE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atlas.png"));

/// Premultiplied RGBA pixels of the atlas.
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

pub fn decode() -> Result<Pixels, String> {
    let decoder = png::Decoder::new(std::io::Cursor::new(TEXTURE));
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let size = reader.output_buffer_size().ok_or("the atlas is too large")?;
    let mut data = vec![0; size];
    let info = reader.next_frame(&mut data).map_err(|error| error.to_string())?;
    data.truncate(info.buffer_size());
    Ok(Pixels { width: info.width, height: info.height, data })
}
