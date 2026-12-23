//! Writes every effect, every layer and a full mix as WAV files.
//!
//! ```sh
//! cargo run --release -p duat-audio --example render -- target/sound
//! ```

use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Result, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use duat_audio::{SAMPLE_RATE, Sfx, Stem, StemRenderer};

fn main() -> Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "target/sound".into()));
    create_dir_all(&folder)?;
    for &sound in Sfx::ALL {
        let start = Instant::now();
        let samples = sound.render();
        let spent = start.elapsed().as_secs_f32() * 1000.0;
        println!("{:<12} {:>5.2} s  {spent:>5.2} ms", format!("{sound:?}"), seconds(&samples));
        write(&folder.join(format!("{sound:?}.wav").to_lowercase()), &samples)?;
    }
    let mut mix: Vec<f32> = Vec::new();
    for stem in Stem::ALL {
        let start = Instant::now();
        let mut renderer = StemRenderer::new(stem);
        let samples: Vec<f32> = std::iter::from_fn(|| renderer.next_bar()).flatten().collect();
        // The renderer plays two bars before the first one.
        let spent = start.elapsed().as_secs_f32() * 1000.0 / 18.0;
        let name = format!("{stem:?}");
        println!("{name:<12} {:>5.2} s  {spent:>5.2} ms for each bar", seconds(&samples));
        write(&folder.join(format!("music_{name}.wav").to_lowercase()), &samples)?;
        mix.resize(samples.len(), 0.0);
        mix.iter_mut().zip(&samples).for_each(|(sum, sample)| *sum += sample);
    }
    write(&folder.join("music.wav"), &mix)
}

fn seconds(samples: &[f32]) -> f32 {
    samples.len() as f32 / SAMPLE_RATE as f32
}

fn write(path: &Path, samples: &[f32]) -> Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    let size = samples.len() as u32 * 2;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + size).to_le_bytes())?;
    file.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    file.write_all(&SAMPLE_RATE.to_le_bytes())?;
    file.write_all(&(SAMPLE_RATE * 2).to_le_bytes())?;
    file.write_all(b"\x02\0\x10\0data")?;
    file.write_all(&size.to_le_bytes())?;
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        file.write_all(&value.to_le_bytes())?;
    }
    file.flush()
}
