//! Whole runs, played by the bot. They reach code that no unit test sets up.

use duat_bot::play;
use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::Stage;

#[test]
fn every_mummy_can_finish_a_run_with_every_starting_weapon() {
    for &hero in HeroId::ALL {
        for (seed, &weapon) in hero.def().arms.iter().enumerate() {
            let run = play(hero, weapon, 0, seed as u64, 0.7);
            assert!(matches!(run.stage, Stage::Over(_)), "{hero:?} with {weapon:?}");
        }
    }
}

#[test]
fn the_top_difficulty_is_playable() {
    for seed in 0..6 {
        let run = play(HeroId::Ankhu, WeaponId::Khopesh, 5, seed, 0.9);
        assert!(matches!(run.stage, Stage::Over(_)));
    }
}

#[test]
fn a_run_can_be_won() {
    let wins = (0..12)
        .map(|seed| play(HeroId::Senbi, WeaponId::Khopesh, 0, seed, 0.9))
        .filter(|run| run.stage == Stage::Over(true))
        .count();
    assert!(wins > 0, "a strong player must be able to win on the lowest difficulty");
}
