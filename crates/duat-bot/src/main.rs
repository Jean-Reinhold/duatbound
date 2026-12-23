//! Prints how far the bot gets with every mummy.
//!
//! ```sh
//! cargo balance --runs 200 --difficulty 0 --skill 0.6
//! ```

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use duat_bot::watch;
use duat_core::content::heroes::HeroId;
use duat_core::run::{Run, Stage};
use duat_core::world::{Healing, World};

struct Options {
    runs: u64,
    difficulty: u8,
    skill: f32,
    seed: u64,
    hero: Option<HeroId>,
}

const USAGE: &str =
    "Usage: cargo balance [--runs N] [--difficulty 0-5] [--skill 0-1] [--seed N] [--hero NAME]";

fn options() -> Result<Options, String> {
    let mut options = Options { runs: 100, difficulty: 0, skill: 0.6, seed: 1, hero: None };
    let mut args = std::env::args().skip(1);
    while let Some(name) = args.next() {
        let value = args.next().ok_or_else(|| format!("{name} needs a value"))?;
        match name.as_str() {
            "--runs" => options.runs = parse(&name, &value)?,
            "--difficulty" => options.difficulty = parse(&name, &value)?,
            "--seed" => options.seed = parse(&name, &value)?,
            "--skill" => options.skill = parse(&name, &value)?,
            "--hero" => {
                let hero = HeroId::ALL
                    .iter()
                    .find(|hero| format!("{hero:?}").eq_ignore_ascii_case(&value))
                    .ok_or_else(|| format!("no mummy is called {value}"))?;
                options.hero = Some(*hero);
            }
            _ => return Err(format!("unknown option {name}")),
        }
    }
    Ok(options)
}

fn parse<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{name} cannot be {value}"))
}

fn main() -> ExitCode {
    let options = match options() {
        Ok(options) => options,
        Err(problem) => {
            eprintln!("{problem}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let heroes: Vec<HeroId> = options.hero.map_or_else(|| HeroId::ALL.to_vec(), |hero| vec![hero]);
    let start = Instant::now();
    let mut weapons: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    let mut falls = [0_u32; 13];
    let mut healed = [0.0_f32; Healing::COUNT];
    let mut minutes = 0.0;
    // Number and sum of the seconds of the fights that the mummy won.
    let mut fights = [(0_u32, 0.0_f32); 13];
    println!(
        "difficulty {}  skill {}  {} runs each",
        options.difficulty, options.skill, options.runs
    );
    println!("mummy         wins   hour  level  slain  gold  lost    healed");
    for hero in heroes {
        let (runs, won): (Vec<Run>, Vec<Vec<Fight>>) =
            play_many(hero, &options).into_iter().unzip();
        for (hour, seconds) in won.into_iter().flatten() {
            let entry = &mut fights[usize::from(hour.min(12))];
            *entry = (entry.0 + 1, entry.1 + seconds);
        }
        let count = runs.len() as f32;
        let mean = |value: &dyn Fn(&Run) -> f32| runs.iter().map(value).sum::<f32>() / count;
        let wins = runs.iter().filter(|run| run.stage == Stage::Over(true)).count();
        println!(
            "{:<12} {:>5.1}%  {:>5.1}  {:>5.1}  {:>5.0}  {:>5.0}  {:>4.0}  {:>8.0}%",
            hero.def().name,
            wins as f32 / count * 100.0,
            mean(&|run| f32::from(run.hour)),
            mean(&|run| f32::from(run.level)),
            mean(&|run| run.tally.slain as f32),
            mean(&|run| run.tally.earned as f32),
            mean(&|run| run.tally.health_lost),
            mean(&|run| run.tally.healed.iter().sum())
                / mean(&|run| run.tally.health_lost).max(1.0)
                * 100.0,
        );
        for run in &runs {
            minutes += run.tally.seconds / 60.0;
            for (sum, amount) in healed.iter_mut().zip(run.tally.healed) {
                *sum += amount;
            }
            let won = run.stage == Stage::Over(true);
            if !won {
                falls[usize::from(run.hour.min(12))] += 1;
            }
            for (weapon, _) in &run.tally.damage {
                let entry = weapons.entry(weapon.def().name).or_default();
                entry.0 += u32::from(won);
                entry.1 += 1;
            }
        }
    }
    print!("\nfalls by hour  ");
    for count in &falls[1..] {
        print!("{count:>4}");
    }
    print!("\nboss seconds   ");
    for (count, seconds) in &fights[1..] {
        print!("{:>4.0}", seconds / *count as f32);
    }
    println!("\n\nhealth healed in a minute");
    for (name, amount) in Healing::NAMES.iter().zip(healed) {
        println!("  {name:<22} {:>5.1}", amount / minutes);
    }
    println!("\nwins of runs that used a weapon");
    let mut rows: Vec<_> = weapons.into_iter().collect();
    rows.sort_by(|(_, a), (_, b)| (b.0 * a.1).cmp(&(a.0 * b.1)));
    for (name, (won, used)) in rows {
        println!("  {name:<22} {:>5.1}%  of {used}", won as f32 / used as f32 * 100.0);
    }
    eprintln!("\n{:.1} s", start.elapsed().as_secs_f32());
    ExitCode::SUCCESS
}

/// An hour and the seconds that its boss took.
type Fight = (u8, f32);

/// Spreads the runs of one mummy over all cores and its starting weapons.
fn play_many(hero: HeroId, options: &Options) -> Vec<(Run, Vec<Fight>)> {
    let next = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let arms = hero.def().arms;
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut runs = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= options.runs {
                            return runs;
                        }
                        let weapon = arms[index as usize % arms.len()];
                        let seed = options.seed.wrapping_mul(1_000_003).wrapping_add(index);
                        let mut fights = Vec::new();
                        let note = |world: &World| {
                            if world.is_boss_time() && !world.is_lost() {
                                fights.push((world.hour, world.time - world.seconds));
                            }
                        };
                        let (level, skill) = (options.difficulty, options.skill);
                        let run = watch(hero, weapon, level, seed, skill, note);
                        runs.push((run, fights));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a run panicked")).collect()
    })
}
