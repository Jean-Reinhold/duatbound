//! A player made of code. It walks with [`pilot`] and shops with [`broker`].

pub mod broker;
pub mod pilot;
pub mod reference;

use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::{Run, Stage};
use duat_core::world::World;

use pilot::Pilot;

/// Plays one run to its end and returns it.
///
/// `skill` runs from 0, a slow and careless player, to 1, a quick one.
pub fn play(hero: HeroId, weapon: WeaponId, difficulty: u8, seed: u64, skill: f32) -> Run {
    watch(hero, weapon, difficulty, seed, skill, |_| {})
}

/// Plays one run like [`play`] and shows every hour to `note` at its end.
pub fn watch(
    hero: HeroId,
    weapon: WeaponId,
    difficulty: u8,
    seed: u64,
    skill: f32,
    mut note: impl FnMut(&World),
) -> Run {
    let mut run = Run::new(hero, weapon, difficulty, seed);
    let mut pilot = Pilot::new(seed, skill);
    loop {
        match &run.stage {
            Stage::Over(_) => return run,
            Stage::Hour => {
                let input = run.world.as_ref().map(|world| pilot.steer(world)).unwrap_or_default();
                if let Some(world) = run.world.as_ref().filter(|world| world.is_done()) {
                    note(world);
                }
                run.tick(input);
            }
            _ => broker::choose(&mut run),
        }
    }
}
