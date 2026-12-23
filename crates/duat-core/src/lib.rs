//! Rules and simulation of Duatbound.
//!
//! The crate is deterministic and has no platform code: the same seed and the
//! same inputs always give the same night. The browser shell and the balance
//! bot both drive it through the same types.

pub mod content;
pub mod progress;
pub mod rng;
pub mod run;
pub mod stats;
pub mod world;

pub use glam::Vec2;
