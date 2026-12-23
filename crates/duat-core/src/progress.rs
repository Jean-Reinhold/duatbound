//! What the player keeps

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::difficulties::TOP_DIFFICULTY;
use crate::content::foes::FoeKind;
use crate::content::heroes::{HeroId, Unlock};
use crate::content::hours::LAST_HOUR;
use crate::content::relics::RelicId;
use crate::content::weapons::WeaponId;
use crate::run::{Run, Stage};

/// Unknown fields are ignored and missing ones start empty, so that a save
/// from another version still loads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub runs: u32,
    pub wins: u32,
    /// Foes slain in finished runs.
    pub slain: u32,
    pub best_hour: u8,
    /// Highest difficulty the player may choose.
    pub open_difficulty: u8,
    unlocked: BTreeSet<HeroId>,
    /// Highest difficulty that a mummy has won.
    pub won: BTreeMap<HeroId, u8>,
    pub foes: BTreeSet<FoeKind>,
    pub relics: BTreeSet<RelicId>,
    pub weapons: BTreeSet<WeaponId>,
}

impl Progress {
    pub fn is_unlocked(&self, hero: HeroId) -> bool {
        hero.def().unlock == Unlock::Always || self.unlocked.contains(&hero)
    }

    /// Reads the state of a run. Call it after every hour. Returns the
    /// mummies that this unlocked.
    pub fn observe(&mut self, run: &Run) -> Vec<HeroId> {
        self.best_hour = self.best_hour.max(run.hour);
        self.foes.extend(run.tally.foes.iter().map(|(kind, _)| *kind));
        self.relics.extend(run.relics.iter().map(|owned| owned.relic));
        self.weapons.extend(run.arms.iter().map(|held| held.weapon));
        let mut news = Vec::new();
        for &hero in HeroId::ALL {
            if !self.is_unlocked(hero) && self.has_earned(hero.def().unlock, run) {
                self.unlocked.insert(hero);
                news.push(hero);
            }
        }
        news
    }

    fn has_earned(&self, unlock: Unlock, run: &Run) -> bool {
        match unlock {
            Unlock::Always => true,
            Unlock::ReachHour(hour) => run.hour >= hour,
            Unlock::SlayTotal(count) => self.slain + run.tally.slain >= count,
            Unlock::HoldGold(amount) => run.tally.most_gold >= amount,
            Unlock::SlayAmmit => run.tally.ammit_slain,
            Unlock::EndHourBelow(health) => {
                run.tally.closest_call.is_some_and(|least| least <= health)
            }
            Unlock::Win => is_won(run),
        }
    }

    /// Adds a run to the records. Call it once, when the run is over or
    /// the player leaves it.
    pub fn close(&mut self, run: &Run) {
        self.runs += 1;
        self.slain += run.tally.slain;
        if is_won(run) {
            self.wins += 1;
            let best = self.won.entry(run.hero).or_default();
            *best = (*best).max(run.difficulty);
            self.open_difficulty =
                self.open_difficulty.max((run.difficulty + 1).min(TOP_DIFFICULTY));
        }
    }
}

/// A run past the twelfth hour counts as won, even if the mummy fell in it.
fn is_won(run: &Run) -> bool {
    run.hour > LAST_HOUR || run.stage == Stage::Over(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(stage: Stage) -> Run {
        let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, 1);
        run.stage = stage;
        run
    }

    #[test]
    fn two_mummies_are_unlocked_at_the_start() {
        let progress = Progress::default();
        let open: Vec<_> =
            HeroId::ALL.iter().filter(|&&hero| progress.is_unlocked(hero)).copied().collect();
        assert_eq!(open, [HeroId::Ankhu, HeroId::Merit]);
    }

    #[test]
    fn a_mummy_unlocks_once() {
        let mut progress = Progress::default();
        let mut run = run(Stage::Hour);
        run.hour = 4;
        assert_eq!(progress.observe(&run), [HeroId::Senbi]);
        assert_eq!(progress.observe(&run), []);
        assert!(progress.is_unlocked(HeroId::Senbi));
    }

    #[test]
    fn kills_add_up_over_runs() {
        let mut progress = Progress::default();
        let mut run = run(Stage::Over(false));
        run.tally.slain = 350;
        assert_eq!(progress.observe(&run), []);
        progress.close(&run);
        assert_eq!(progress.observe(&run), [HeroId::Ipy]);
    }

    #[test]
    fn a_win_opens_the_next_difficulty_and_no_more() {
        let mut progress = Progress::default();
        progress.close(&run(Stage::Over(false)));
        assert_eq!((progress.open_difficulty, progress.wins), (0, 0));
        progress.close(&run(Stage::Over(true)));
        assert_eq!((progress.open_difficulty, progress.wins), (1, 1));
        // A fall in the second night does not take the win away.
        let mut late = run(Stage::Over(false));
        late.hour = 14;
        late.difficulty = 1;
        progress.close(&late);
        assert_eq!((progress.open_difficulty, progress.wins), (2, 2));
        let mut top = run(Stage::Over(true));
        top.difficulty = TOP_DIFFICULTY;
        progress.close(&top);
        assert_eq!(progress.open_difficulty, TOP_DIFFICULTY);
    }

    #[test]
    fn a_save_from_another_version_still_loads() {
        let old = r#"{"runs": 3, "unlocked": ["Senbi"], "something_new": 1}"#;
        let progress: Progress = serde_json::from_str(old).unwrap();
        assert_eq!(progress.runs, 3);
        assert!(progress.is_unlocked(HeroId::Senbi));
    }
}
