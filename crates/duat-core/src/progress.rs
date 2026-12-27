//! What the player keeps between runs: records, unlocked mummies and
//! difficulties, everything ever met, and what was already explained.

use std::collections::{BTreeMap, BTreeSet};

use serde::de::value::{Error, StrDeserializer};
use serde::de::{Deserializer, IgnoredAny, IntoDeserializer};
use serde::{Deserialize, Serialize};

use crate::content::advice::Advice;
use crate::content::difficulties::TOP_DIFFICULTY;
use crate::content::foes::FoeKind;
use crate::content::heroes::{HeroId, Unlock};
use crate::content::hours::LAST_HOUR;
use crate::content::relics::RelicId;
use crate::content::weapons::WeaponId;
use crate::run::{Run, Stage};
use crate::world::{Event, Loot, World};

/// Runs in the list of the last ones.
const MOST_PAST: usize = 10;

/// What stays of a run when it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Past {
    pub hero: HeroId,
    pub difficulty: u8,
    /// The hour in which the run ended.
    pub hour: u8,
    pub won: bool,
    pub slain: u32,
    pub seconds: u32,
}

impl Past {
    fn of(run: &Run) -> Self {
        Self {
            hero: run.hero,
            difficulty: run.difficulty,
            hour: run.hour,
            won: is_won(run),
            slain: run.tally.slain,
            seconds: run.tally.seconds as u32,
        }
    }
}

/// A save from another version still loads: unknown fields and unknown entries
/// are left out, and missing fields start empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub runs: u32,
    pub wins: u32,
    /// Foes slain in all runs.
    pub slain: u32,
    pub best_hour: u8,
    /// Highest difficulty the player may choose.
    pub open_difficulty: u8,
    /// The player finished the tutorial, or did not want it.
    pub taught: bool,
    #[serde(deserialize_with = "known")]
    unlocked: BTreeSet<HeroId>,
    /// Highest difficulty that a mummy has won.
    #[serde(deserialize_with = "known_heroes")]
    pub won: BTreeMap<HeroId, u8>,
    /// Latest hour that a mummy reached.
    #[serde(deserialize_with = "known_heroes")]
    pub reached: BTreeMap<HeroId, u8>,
    /// The last runs, latest first.
    #[serde(deserialize_with = "known")]
    pub past: Vec<Past>,
    #[serde(deserialize_with = "known")]
    pub foes: BTreeSet<FoeKind>,
    #[serde(deserialize_with = "known")]
    pub relics: BTreeSet<RelicId>,
    #[serde(deserialize_with = "known")]
    pub weapons: BTreeSet<WeaponId>,
    #[serde(deserialize_with = "known")]
    advised: BTreeSet<Advice>,
}

/// Reads a list without the entries that this version does not know. A relic
/// with a new name must not cost the player the whole save.
fn known<'de, D, T, C>(deserializer: D) -> Result<C, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
    C: IntoIterator<Item = T> + FromIterator<T>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Entry<T> {
        Known(T),
        Unknown(IgnoredAny),
    }
    let entries = Vec::<Entry<T>>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Known(value) => Some(value),
            Entry::Unknown(_) => None,
        })
        .collect())
}

fn known_heroes<'de, D>(deserializer: D) -> Result<BTreeMap<HeroId, u8>, D::Error>
where
    D: Deserializer<'de>,
{
    let entries = BTreeMap::<String, u8>::deserialize(deserializer)?;
    Ok(entries
        .iter()
        .filter_map(|(name, best)| {
            let name: StrDeserializer<Error> = name.as_str().into_deserializer();
            Some((HeroId::deserialize(name).ok()?, *best))
        })
        .collect())
}

impl Progress {
    pub fn is_unlocked(&self, hero: HeroId) -> bool {
        hero.def().unlock == Unlock::Always || self.unlocked.contains(&hero)
    }

    /// Nobody played here before, so the game offers the tutorial.
    pub fn is_new(&self) -> bool {
        !self.taught && self.best_hour == 0
    }

    /// Call it at the end of the tutorial. Somebody who skips it still gets
    /// all the advice.
    pub fn finish_tutorial(&mut self) {
        self.taught = true;
        self.advised.extend([Advice::Linen, Advice::Boat, Advice::Boss]);
    }

    /// Advice for something that the player meets for the first time.
    pub fn advise(&mut self, world: &World) -> Option<Advice> {
        if world.tutor().is_some() {
            return None;
        }
        let golden = world.marks.iter().any(|mark| mark.gilded).then_some(Advice::Golden);
        let news = world.events.iter().filter_map(|event| match event {
            Event::Hurt { .. } => Some(Advice::Linen),
            Event::BarqueComes => Some(Advice::Boat),
            Event::Picked { loot: Loot::Chest, .. } => Some(Advice::Chest),
            // Ammit does not end the hour, and the judgement announces her.
            Event::BossComes(kind) if *kind != FoeKind::Ammit => Some(Advice::Boss),
            _ => None,
        });
        news.chain(golden).find(|&advice| self.advised.insert(advice))
    }

    /// Takes over what is new in a run. Call it after every hour. Returns the
    /// mummies that this unlocked.
    pub fn observe(&mut self, run: &mut Run) -> Vec<HeroId> {
        if run.is_practice() {
            return Vec::new();
        }
        self.slain += run.tally.slain - run.reported;
        run.reported = run.tally.slain;
        self.best_hour = self.best_hour.max(run.hour);
        let reached = self.reached.entry(run.hero).or_default();
        *reached = (*reached).max(run.hour);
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
            Unlock::SlayTotal(count) => self.slain >= count,
            Unlock::HoldGold(amount) => run.tally.most_gold >= amount,
            Unlock::SlayAmmit => run.tally.ammit_slain,
            Unlock::EndHourBelow(health) => {
                run.tally.closest_call.is_some_and(|least| least <= health)
            }
            Unlock::Win => is_won(run),
        }
    }

    /// Adds a run to the records when it is over. A run counts once, even if
    /// the mummy goes on after the dawn.
    pub fn close(&mut self, run: &mut Run) {
        if run.is_practice() {
            return;
        }
        if run.closed {
            // The mummy went on after the dawn. Its run is still on top of the list,
            // and it stays won, however it ends.
            let last = self.past.first_mut().filter(|past| past.won && past.hero == run.hero);
            if let Some(last) = last {
                *last = Past { won: true, ..Past::of(run) };
            }
            return;
        }
        run.closed = true;
        self.runs += 1;
        self.past.insert(0, Past::of(run));
        self.past.truncate(MOST_PAST);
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
    use crate::world::Input;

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
        assert_eq!(progress.observe(&mut run), [HeroId::Senbi]);
        assert_eq!(progress.observe(&mut run), []);
        assert!(progress.is_unlocked(HeroId::Senbi));
    }

    #[test]
    fn every_kill_counts_once_even_after_a_reload() {
        let mut progress = Progress::default();
        let mut first = run(Stage::Hour);
        first.tally.slain = 350;
        assert_eq!(progress.observe(&mut first), []);
        let text = serde_json::to_string(&first).unwrap();
        let mut first: Run = serde_json::from_str(&text).unwrap();
        first.tally.slain = 400;
        progress.observe(&mut first);
        progress.close(&mut first);
        assert_eq!(progress.slain, 400);

        let mut second = run(Stage::Hour);
        second.tally.slain = 200;
        assert_eq!(progress.observe(&mut second), [HeroId::Ipy]);
        assert_eq!(progress.slain, 600);
    }

    #[test]
    fn a_win_opens_the_next_difficulty_and_no_more() {
        let mut progress = Progress::default();
        progress.close(&mut run(Stage::Over(false)));
        assert_eq!((progress.open_difficulty, progress.wins), (0, 0));
        progress.close(&mut run(Stage::Over(true)));
        assert_eq!((progress.open_difficulty, progress.wins), (1, 1));
        // A fall in the second night does not take the win away.
        let mut late = run(Stage::Over(false));
        late.hour = 14;
        late.difficulty = 1;
        progress.close(&mut late);
        assert_eq!((progress.open_difficulty, progress.wins), (2, 2));
        let mut top = run(Stage::Over(true));
        top.difficulty = TOP_DIFFICULTY;
        progress.close(&mut top);
        assert_eq!(progress.open_difficulty, TOP_DIFFICULTY);
    }

    #[test]
    fn a_run_that_goes_on_after_the_dawn_counts_once() {
        let mut progress = Progress::default();
        let mut run = run(Stage::Over(true));
        run.hour = LAST_HOUR;
        progress.close(&mut run);
        run.hour = 13;
        run.give_up();
        progress.close(&mut run);
        assert_eq!((progress.runs, progress.wins), (1, 1));
        assert_eq!(progress.past.len(), 1);
        assert_eq!((progress.past[0].hour, progress.past[0].won), (13, true));
    }

    #[test]
    fn the_list_of_runs_starts_with_the_last_one_and_stays_short() {
        let mut progress = Progress::default();
        for hour in 1..=12 {
            let mut run = run(Stage::Over(false));
            run.hour = hour;
            progress.observe(&mut run);
            progress.close(&mut run);
        }
        let hours: Vec<u8> = progress.past.iter().map(|past| past.hour).collect();
        assert_eq!(hours, [12, 11, 10, 9, 8, 7, 6, 5, 4, 3]);
        assert_eq!(progress.reached[&HeroId::Ankhu], 12);
        assert_eq!(progress.runs, 12);
    }

    #[test]
    fn the_tutorial_never_counts() {
        let mut progress = Progress::default();
        let mut run = Run::practice(1);
        run.tally.slain = 5000;
        run.stage = Stage::Over(true);
        assert_eq!(progress.observe(&mut run), []);
        progress.close(&mut run);
        assert_eq!(progress, Progress::default());
    }

    #[test]
    fn a_run_that_was_given_up_keeps_its_kills() {
        let mut run = run(Stage::Hour);
        let world = run.world.as_mut().unwrap();
        world.gains.slain = 7;
        world.gains.foes.push((FoeKind::Asp, 7));
        run.give_up();
        let mut progress = Progress::default();
        progress.observe(&mut run);
        assert_eq!(progress.slain, 7);
        assert!(progress.foes.contains(&FoeKind::Asp));
    }

    #[test]
    fn advice_comes_once() {
        let mut progress = Progress::default();
        let mut run = run(Stage::Hour);
        let mut heard = Vec::new();
        while run.stage == Stage::Hour {
            run.tick(Input::default());
            heard.extend(run.world.as_ref().and_then(|world| progress.advise(world)));
        }
        heard.sort();
        assert!(heard.starts_with(&[Advice::Linen, Advice::Boat]), "{heard:?}");
        assert!(heard.is_sorted_by(|a, b| a < b), "{heard:?} has something twice");
    }

    #[test]
    fn a_save_from_another_version_still_loads() {
        let old = r#"{
            "runs": 3,
            "unlocked": ["Senbi", "Somebody"],
            "won": {"Ankhu": 2, "Somebody": 1},
            "relics": ["BarleyLoaf", "Forgotten", {"odd": 1}],
            "past": [{"hero": "Somebody", "hour": 3}],
            "something_new": 1
        }"#;
        let progress: Progress = serde_json::from_str(old).unwrap();
        assert_eq!(progress.runs, 3);
        assert!(progress.is_unlocked(HeroId::Senbi));
        assert_eq!(progress.won, BTreeMap::from([(HeroId::Ankhu, 2)]));
        assert_eq!(progress.relics, BTreeSet::from([RelicId::BarleyLoaf]));
        assert_eq!(progress.past, []);
        let text = serde_json::to_string(&progress).unwrap();
        assert_eq!(serde_json::from_str::<Progress>(&text).unwrap(), progress);
    }
}
