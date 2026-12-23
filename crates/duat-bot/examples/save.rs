//! Prints a saved run that waits in the shop after a given hour.
//!
//! ```sh
//! cargo run --release -p duat-bot --example save -- 7 Merit
//! ```
//!
//! Put the text into the browser to look at a late hour without playing up to
//! it: `localStorage.setItem("duatbound.run", TEXT)`, then reload the page.

use duat_bot::{broker, pilot::Pilot};
use duat_core::content::heroes::HeroId;
use duat_core::run::{Run, Stage};

fn main() {
    let mut args = std::env::args().skip(1);
    let hour: u8 = args.next().and_then(|text| text.parse().ok()).unwrap_or(1);
    let name = args.next().unwrap_or_else(|| "Ankhu".to_owned());
    let hero = *HeroId::ALL
        .iter()
        .find(|hero| format!("{hero:?}").eq_ignore_ascii_case(&name))
        .expect("a mummy with this name");
    let run = (0..500).find_map(|seed| play_to(hero, hour, seed));
    let run = run.expect("the bot survives this hour in one of 500 runs");
    println!("{}", serde_json::to_string(&run).expect("a run can be written"));
}

fn play_to(hero: HeroId, hour: u8, seed: u64) -> Option<Run> {
    let arms = hero.def().arms;
    let mut run = Run::new(hero, arms[seed as usize % arms.len()], 0, seed);
    let mut pilot = Pilot::new(seed, 0.9);
    loop {
        match &run.stage {
            Stage::Over(_) => return None,
            Stage::Market(_) if run.hour >= hour => return Some(run),
            Stage::Hour => {
                let input = run.world.as_ref().map(|world| pilot.steer(world)).unwrap_or_default();
                run.tick(input);
            }
            _ => broker::choose(&mut run),
        }
    }
}
