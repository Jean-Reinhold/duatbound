//! Rasterises the SVG art and packs it into one texture.
//!
//! Writes `atlas.png` and `atlas.rs` to `OUT_DIR`. Every file becomes a
//! constant such as `FOES_SCARAB`, so a missing sprite fails the build.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, FontdbResolver, Options, Resolvers, Tree};

const ATLAS_WIDTH: u32 = 2048;

/// Free pixels around every sprite. Three mipmap levels need eight.
const PADDING: u32 = 8;

/// Signs scattered over the floor and spoken by the scribes.
const FLOOR_SIGNS: &str =
    "\u{131FD}\u{132F9}\u{13080}\u{131A3}\u{13143}\u{1329E}\u{13184}\u{131F6}\u{13199}\u{132BD}";

struct Sprite {
    name: String,
    frames: u32,
    /// Size of one frame.
    width: u32,
    height: u32,
    pixels: Vec<Trimmed>,
}

/// The part of a frame that is not empty.
struct Trimmed {
    left: u32,
    top: u32,
    width: u32,
    height: u32,
    /// Premultiplied RGBA.
    data: Vec<u8>,
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo::rerun-if-changed={}", root.join("sprites").display());
    println!("cargo::rerun-if-changed={}", root.join("fonts").display());

    let mut sprites = read_sprites(&root.join("sprites"));
    sprites.extend(draw_signs(&root.join("fonts")));
    let (places, height) = pack(&sprites);
    write_texture(&out.join("atlas.png"), &sprites, &places, height);
    fs::write(out.join("atlas.rs"), table(&sprites, &places, height)).unwrap();
}

fn read_sprites(folder: &Path) -> Vec<Sprite> {
    let mut files = Vec::new();
    collect(folder, &mut files);
    files.sort();
    files
        .iter()
        // The portrait of the ferryman is only an image of the page.
        .filter(|file| !file.parent().is_some_and(|parent| parent.ends_with("npc")))
        .map(|file| {
            let text = fs::read_to_string(file).unwrap();
            let tree = Tree::from_str(&text, &Options::default(), &Resolvers::default())
                .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            let path = file.strip_prefix(folder).unwrap().with_extension("");
            let path = path.to_str().unwrap().to_uppercase().replace(['/', '\\', '-'], "_");
            let (name, frames) = match path.split_once('@') {
                Some((name, frames)) => (name.to_owned(), frames.parse().unwrap()),
                None => (path, 1),
            };
            rasterise(name, frames, &tree)
        })
        .collect()
}

fn collect(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "svg") {
            files.push(path);
        }
    }
}

/// Digits for the damage numbers and hieroglyphs for the floor.
fn draw_signs(fonts: &Path) -> Vec<Sprite> {
    let mut database = usvg::fontdb::Database::new();
    for file in ["numbers.ttf", "hieroglyphs.ttf"] {
        database.load_font_data(fs::read(fonts.join(file)).unwrap());
    }
    let family = |index: usize| {
        database.faces().nth(index).expect("both fonts have a face").families[0].0.clone()
    };
    let (numbers, hieroglyphs) = (family(0), family(1));
    let resolver = FontdbResolver::new(move || database);
    let resolvers = Resolvers { font: &resolver, ..Resolvers::default() };
    let draw = |name: &str, frames: u32, size: u32, body: String| {
        let width = size * frames;
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{size}">{body}</svg>"#
        );
        let tree = Tree::from_str(&svg, &Options::default(), &resolvers).unwrap();
        rasterise(name.to_owned(), frames, &tree)
    };

    let mut digits = String::new();
    for (index, digit) in "0123456789+-!".chars().enumerate() {
        let x = index as f32 * 48.0 + 24.0;
        write!(
            digits,
            r##"<text x="{x}" y="38" text-anchor="middle" font-family="{numbers}" font-size="42"
                fill="#fff" stroke="#1a1224" stroke-width="7" stroke-linejoin="round"
                paint-order="stroke">{digit}</text>"##
        )
        .unwrap();
    }
    let mut signs = String::new();
    for (index, sign) in FLOOR_SIGNS.chars().enumerate() {
        let x = index as f32 * 96.0 + 48.0;
        write!(
            signs,
            r##"<text x="{x}" y="72" text-anchor="middle" font-family="{hieroglyphs}"
                font-size="64" fill="#fff" stroke="#fff" stroke-width="2">{sign}</text>"##
        )
        .unwrap();
    }
    vec![
        draw("SIGNS_DIGIT", 13, 48, digits),
        draw("SIGNS_FLOOR", FLOOR_SIGNS.chars().count() as u32, 96, signs),
        // Plain white for bands of linen and lightning. The empty border above
        // and below gives a band smooth edges when it is drawn small.
        draw(
            "SIGNS_BAND",
            1,
            32,
            r##"<rect y="4" width="32" height="24" fill="#fff"/>"##.to_owned(),
        ),
    ]
}

fn rasterise(name: String, frames: u32, tree: &Tree) -> Sprite {
    let size = tree.size().to_int_size();
    assert_eq!(size.width() % frames, 0, "{name}: the width must be a multiple of the frames");
    let mut pixmap = Pixmap::new(size.width(), size.height()).unwrap();
    resvg::render(tree, Transform::default(), &mut pixmap.as_mut());
    let width = size.width() / frames;
    let pixels =
        (0..frames).map(|frame| trim(&pixmap, frame * width, width, size.height())).collect();
    Sprite { name, frames, width, height: size.height(), pixels }
}

fn trim(pixmap: &Pixmap, from: u32, width: u32, height: u32) -> Trimmed {
    let data = pixmap.data();
    let at = |x: u32, y: u32| ((y * pixmap.width() + from + x) * 4) as usize;
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for y in 0..height {
        for x in 0..width {
            if data[at(x, y) + 3] > 0 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    if right <= left {
        // An empty frame still needs one pixel.
        (left, top, right, bottom) = (0, 0, 1, 1);
    }
    let mut trimmed = Vec::with_capacity(((right - left) * (bottom - top) * 4) as usize);
    for y in top..bottom {
        trimmed.extend_from_slice(&data[at(left, y)..at(right - 1, y) + 4]);
    }
    Trimmed { left, top, width: right - left, height: bottom - top, data: trimmed }
}

/// Places the frames on shelves, tallest first. Returns the corners in the
/// order of the sprites and their frames, and the height of the texture.
fn pack(sprites: &[Sprite]) -> (Vec<(u32, u32)>, u32) {
    let sizes: Vec<(u32, u32)> = sprites
        .iter()
        .flat_map(|sprite| sprite.pixels.iter().map(|frame| (frame.width, frame.height)))
        .collect();
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse((sizes[index].1, sizes[index].0, index)));
    let mut places = vec![(0, 0); sizes.len()];
    let (mut x, mut y, mut shelf) = (PADDING, PADDING, 0);
    for index in order {
        let (width, height) = sizes[index];
        assert!(width + 2 * PADDING <= ATLAS_WIDTH, "a sprite is wider than the atlas");
        if x + width + PADDING > ATLAS_WIDTH {
            x = PADDING;
            y += shelf + PADDING;
            shelf = 0;
        }
        places[index] = (x, y);
        x += width + PADDING;
        shelf = shelf.max(height);
    }
    (places, (y + shelf + PADDING).next_multiple_of(8))
}

fn write_texture(path: &Path, sprites: &[Sprite], places: &[(u32, u32)], height: u32) {
    let mut texture = vec![0; (ATLAS_WIDTH * height * 4) as usize];
    let frames = sprites.iter().flat_map(|sprite| &sprite.pixels);
    for (frame, &(x, y)) in frames.zip(places) {
        let stride = (frame.width * 4) as usize;
        for (row, line) in frame.data.chunks_exact(stride).enumerate() {
            let start = (((y + row as u32) * ATLAS_WIDTH + x) * 4) as usize;
            texture[start..start + stride].copy_from_slice(line);
        }
    }
    let file = BufWriter::new(fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, ATLAS_WIDTH, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder.write_header().unwrap().write_image_data(&texture).unwrap();
}

fn table(sprites: &[Sprite], places: &[(u32, u32)], height: u32) -> String {
    let mut code = format!("pub const ATLAS_SIZE: [f32; 2] = [{ATLAS_WIDTH}.0, {height}.0];\n");
    let mut first = 0;
    for sprite in sprites {
        writeln!(
            code,
            "pub const {}: Sprite = Sprite {{ first: {first}, frames: {}, width: {}.0, height: {}.0 }};",
            sprite.name, sprite.frames, sprite.width, sprite.height
        )
        .unwrap();
        first += sprite.pixels.len();
    }
    writeln!(code, "pub static FRAMES: [Frame; {first}] = [").unwrap();
    let frames =
        sprites.iter().flat_map(|sprite| sprite.pixels.iter().map(move |frame| (sprite, frame)));
    for ((sprite, frame), (x, y)) in frames.zip(places) {
        // The offset runs from the middle of the frame to the trimmed corner.
        writeln!(
            code,
            "    Frame {{ x: {x}.0, y: {y}.0, width: {}.0, height: {}.0, left: {:?}, top: {:?} }},",
            frame.width,
            frame.height,
            frame.left as f32 - sprite.width as f32 / 2.0,
            frame.top as f32 - sprite.height as f32 / 2.0,
        )
        .unwrap();
    }
    code.push_str("];\n");
    code
}
