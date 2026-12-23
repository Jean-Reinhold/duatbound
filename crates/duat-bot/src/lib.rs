//! A player made of code. It walks with [`pilot`] and shops with [`broker`].

pub mod broker;
pub mod pilot;

use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::{Run, Stage};

use pilot::Pilot;

/// Plays one night to its end and returns the finished run.
///
/// `skill` runs from 0, a slow and careless player, to 1, a quick one.
pub fn play(hero: HeroId, weapon: WeaponId, seal: u8, seed: u64, skill: f32) -> Run {
    let mut run = Run::new(hero, weapon, seal, seed);
    let mut pilot = Pilot::new(seed, skill);
    loop {
        match &run.stage {
            Stage::Over(_) => return run,
            Stage::Hour => {
                let input = run.world.as_ref().map(|world| pilot.steer(world)).unwrap_or_default();
                run.tick(input);
            }
            _ => broker::choose(&mut run),
        }
    }
}
