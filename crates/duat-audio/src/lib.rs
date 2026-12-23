//! All sound of Duatbound, made from numbers when the game starts.
//!
//! The crate has no dependencies and no audio files. Effects imitate sand,
//! linen, bronze, clay and breath. The music is an original piece in the Hijaz
//! mode for oud, frame drum, low drums and ney over a drone.

mod chamber;
mod music;
mod sfx;
mod synth;

pub use chamber::chamber;
pub use music::{BARS, Stem, StemRenderer, bar_samples};
pub use sfx::Sfx;

/// Samples per second of everything that the crate returns.
pub const SAMPLE_RATE: u32 = 32_000;
