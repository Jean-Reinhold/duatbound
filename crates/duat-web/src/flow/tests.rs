//! Takes every step of `docs/model/paths.txt` in the real game, with the buttons
//! that its pages really have.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::rc::Rc;

use duat_core::content::relics::RelicId;
use duat_core::run::{Goods, Verdict, Ware};
use duat_core::world::{Held, Phase};
use maud::Html;

use super::*;
use crate::save::{Settings, Shelf};
use crate::ui::{self, Wait};

const PATHS: &str = include_str!("../../../../docs/model/paths.txt");

/// The mummies of the model. Nobody defeats an enemy here, so the last one sleeps on.
const FIRST: HeroId = HeroId::Ankhu;
const SECOND: HeroId = HeroId::Merit;
const ASLEEP: HeroId = HeroId::Ipy;

/// The storage of a browser.
#[derive(Clone, Default)]
struct Drawer(Rc<RefCell<BTreeMap<String, String>>>);

impl Shelf for Drawer {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, text: &str) {
        self.0.borrow_mut().insert(key.into(), text.into());
    }

    fn remove(&self, key: &str) {
        self.0.borrow_mut().remove(key);
    }
}

/// A player somewhere in the game.
struct Walk {
    drawer: Drawer,
    flow: Flow,
    /// Bonuses in the jars when the hour began. What is on top of them is a gift.
    learned: u32,
}

impl Walk {
    fn start() -> Self {
        let drawer = Drawer::default();
        Self { flow: Flow::new(Vault::on(drawer.clone())), drawer, learned: 0 }
    }

    /// The same place, in a browser of its own.
    fn copy(&self) -> Self {
        let drawer = Drawer(Rc::new(RefCell::new(self.drawer.0.borrow().clone())));
        let flow = Flow {
            vault: Vault::on(drawer.clone()),
            progress: self.flow.progress.clone(),
            choice: self.flow.choice,
            run: self.flow.run.clone(),
            ending: self.flow.ending.clone(),
            woken: self.flow.woken.clone(),
            pages: self.flow.pages.clone(),
            paused: self.flow.paused,
            step: self.flow.step,
        };
        Self { drawer, flow, learned: self.learned }
    }

    /// The state in the words of the model.
    fn text(&self) -> String {
        let run = self.flow.run.as_ref().map_or_else(String::new, |run| self.numbers(run));
        let saved = self.flow.vault.run();
        let saved =
            saved.map_or("-".into(), |run| format!("{}{}", stage(&run), self.numbers(&run)));
        let won = self.flow.progress.past.iter().filter(|past| past.won).count();
        format!("{}{run} | {saved} | {} over, {won} won", self.shown(), self.flow.progress.runs)
    }

    /// The hour, the weapons, and the gifts of the Book of Gates.
    fn numbers(&self, run: &Run) -> String {
        if run.is_practice() {
            return String::new();
        }
        let mut text = format!(" {}/{}", run.hour, run.arms.len());
        if run.stage == Stage::Hour && bonuses(run) > self.learned {
            let _ = write!(text, "+{}", bonuses(run) - self.learned);
        }
        text + if run.hero == FIRST { "" } else { " second" }
    }

    fn shown(&self) -> &'static str {
        match (self.flow.page(), &self.flow.run) {
            (Some(Page::Welcome), _) => "welcome",
            (Some(Page::Choose), _) => "choose",
            (Some(Page::Settings), _) => "settings",
            (Some(Page::Collection(_)), _) => "progress",
            (Some(Page::Help), _) => "help",
            (Some(Page::Menu), _) => "menu",
            (Some(Page::Quit), _) => "quit",
            (None, None) => "title",
            (None, Some(_)) if self.flow.paused => "pause",
            (None, Some(_)) if self.flow.in_hour() => "arena",
            (None, Some(run)) if run.is_practice() && run.stage == Stage::Over(true) => "ready",
            (None, Some(run)) => stage(run),
        }
    }

    /// Everything on the page.
    fn page(&self) -> String {
        ui::content(&self.flow, &Settings::default(), Some(false))
            .map_or_else(String::new, Html::into_string)
    }

    /// The buttons that react now, by their names in the model.
    fn buttons(&self) -> BTreeMap<&'static str, Vec<Command>> {
        let (points, step) = self.flow.points();
        let wait = points.get(step).map_or(Wait::Free, |point| point.wait);
        let mut all = commands_in(&self.page());
        all.retain(|command| wait.allows(*command));
        all.extend(commands_in(&ui::bubble(points, step).into_string()));
        if self.flow.is_fighting() {
            // This one is in web/index.html, and the lesson of the tutorial adds another.
            all.push(Command::Pause);
            if self.flow.run.as_ref().is_some_and(Run::is_practice) {
                all.push(Command::SkipTutorial);
            }
        }
        let mut buttons = BTreeMap::<_, Vec<_>>::new();
        for command in all {
            if let Some(name) = self.name_of(command) {
                buttons.entry(name).or_default().push(command);
            }
        }
        buttons
    }

    /// The name in the model. It knows only three of the mummies.
    fn name_of(&self, command: Command) -> Option<&'static str> {
        Some(match command {
            Command::Open(Page::Welcome | Page::Choose) => "Open Choose",
            Command::Open(Page::Settings) => "Open Settings",
            Command::Open(Page::Collection(_)) => "Open Progress",
            Command::Open(Page::Help) => "Open Help",
            Command::Open(Page::Menu) => "Open Menu",
            Command::Open(Page::Quit) => "Open Quit",
            Command::Back => "Back",
            Command::Choose(FIRST) => "Choose first",
            Command::Choose(SECOND) => "Choose second",
            Command::Choose(ASLEEP) => "Choose asleep",
            Command::Choose(_) => return None,
            Command::Arm(_) | Command::Difficulty(_) => "Set",
            Command::Flip(_) | Command::Slide(..) | Command::Fullscreen => "Set",
            Command::Start => "Start",
            Command::Again => "Again",
            Command::Continue => "Continue",
            Command::Tutorial => "Tutorial",
            Command::SkipTutorial => "SkipTutorial",
            Command::Next => "Next",
            Command::Pause => "Pause",
            Command::Resume => "Resume",
            Command::Quit => "Quit",
            Command::Leave => "Leave",
            Command::Dash | Command::Touched => return None,
            Command::Act(Action::TakeLevelUp(_)) => "TakeLevelUp",
            Command::Act(Action::RerollLevelUp) => "RerollLevelUp",
            Command::Act(Action::TakeRelic) => "TakeRelic",
            Command::Act(Action::SellRelic) => "SellRelic",
            Command::Act(Action::TakeBoon(_)) => "TakeBoon",
            Command::Act(Action::AcceptVerdict) => "AcceptVerdict",
            Command::Act(Action::Buy(index)) => match self.ware(index) {
                Goods::Weapon(_) => "Buy",
                Goods::Relic(RelicId::BookOfGates) => "Buy the book",
                Goods::Relic(_) => "Trade",
            },
            Command::Act(Action::Upgrade(_) | Action::Lock(_) | Action::RerollWares) => "Trade",
            Command::Act(Action::Sell(_)) => "Sell",
            Command::Act(Action::Depart) => "Depart",
            Command::Act(Action::SailOn) => "SailOn",
        })
    }

    fn ware(&self, index: usize) -> Goods {
        match self.flow.run.as_ref().map(|run| &run.stage) {
            Some(Stage::Market(market)) => market.wares[index].goods,
            stage => panic!("there are no wares in {stage:?}"),
        }
    }

    /// Follows a command, as the shell does.
    fn obey(&mut self, command: Command) {
        if command == Command::Act(Action::Depart) {
            self.learned = self.flow.run.as_ref().map_or(0, bonuses);
        } else if matches!(command, Command::Start | Command::Again) {
            self.learned = 0;
        }
        let before = self.page();
        let news = self.flow.obey(command, 7);
        let seen = news != News::Nothing || self.page() == before;
        assert!(seen, "{command:?} changes the page, and nobody draws it again");
        self.stock();
    }

    /// Something that is not a button.
    fn happen(&mut self, step: &str) {
        match step {
            "Reload" => self.flow = Flow::new(Vault::on(self.drawer.clone())),
            "Escape" => self.obey(self.flow.way_out()),
            "Mummy falls" => self.end_hour(|run| {
                let world = run.world.as_mut().expect("an hour has a world");
                world.player.health = 0.0;
            }),
            _ => {
                let falls = step.strip_prefix("Boss falls ").expect("a step that is known");
                let words: Vec<&str> = falls.split(' ').collect();
                let (levels, chests): (u16, u8) =
                    (words[0].parse().unwrap(), words[1].parse().unwrap());
                self.end_hour(|run| {
                    run.sin = if words.contains(&"heavy") { 99 } else { 0 };
                    let ka: f32 = (0..levels).map(|step| Run::ka_for(run.level + step)).sum();
                    let world = run.world.as_mut().expect("an hour has a world");
                    // A little more than needed, because sums are never exact.
                    world.gains.ka = if levels > 0 { ka + 0.01 } else { 0.0 };
                    world.gains.chests = chests;
                });
            }
        }
    }

    fn end_hour(&mut self, how: impl FnOnce(&mut Run)) {
        let run = self.flow.run.as_mut().expect("the arena has a run");
        how(run);
        run.world.as_mut().expect("an hour has a world").phase = Phase::Done;
        assert_eq!(self.flow.tick(Input::default()), News::Stage);
        self.stock();
    }

    /// Replaces what the dice give by things that the model knows, and fills the purse.
    fn stock(&mut self) {
        let Some(run) = &mut self.flow.run else { return };
        let book = (!run.is_practice()).then_some(Goods::Relic(RelicId::BookOfGates));
        match &mut run.stage {
            Stage::Chest(relic) => *relic = RelicId::BarleyLoaf,
            Stage::Judgement(Verdict::Justified(gifts)) => *gifts = [RelicId::HideOfSobek; 3],
            Stage::Market(market) => {
                let bow = Goods::Weapon(Held { weapon: WeaponId::FalconBow, rank: 0 });
                market.wares = [bow, Goods::Relic(RelicId::BarleyLoaf)]
                    .into_iter()
                    .chain(book)
                    .map(|goods| Ware { goods, locked: false, sold: false })
                    .collect();
            }
            _ => {}
        }
        run.gold = 10_000;
        if !matches!(run.stage, Stage::Hour | Stage::Over(_)) {
            self.flow.vault.keep_run(run);
        }
    }
}

const fn stage(run: &Run) -> &'static str {
    match run.stage {
        Stage::Hour => "hour",
        Stage::LevelUp { .. } => "levelup",
        Stage::Chest(_) => "chest",
        Stage::Judgement(Verdict::Justified(_)) => "passed",
        Stage::Judgement(Verdict::Guilty) => "guilty",
        Stage::Market(_) => "shop",
        Stage::Over(true) => "dawn",
        Stage::Over(false) => "fallen",
    }
}

fn bonuses(run: &Run) -> u32 {
    run.jars.iter().copied().map(u32::from).sum()
}

/// The commands of all buttons that are not switched off.
fn commands_in(html: &str) -> Vec<Command> {
    html.split("<button")
        .skip(1)
        .map(|rest| rest.split_once('>').expect("the tag of a button ends").0)
        .filter(|tag| !tag.contains(" disabled") && !tag.contains("aria-disabled=\"true\""))
        .map(|tag| {
            let (_, rest) = tag.split_once("data-do=\"").expect("a button does something");
            let (json, _) = rest.split_once('"').expect("the command ends");
            serde_json::from_str(&json.replace("&quot;", "\"")).expect("a button has a command")
        })
        .collect()
}

/// A line of the tree: how deep it is, the step, and the state after it.
struct Line {
    depth: usize,
    step: &'static str,
    text: &'static str,
}

fn tree() -> Vec<Line> {
    PATHS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let bare = line.trim_start();
            let (step, text) = bare.split_once(": ").expect("a step and where it leads");
            Line { depth: line.len() - bare.len(), step, text }
        })
        .collect()
}

/// Steps that no button of the page makes.
fn happens(step: &str) -> bool {
    matches!(step, "Reload" | "Escape" | "Mummy falls") || step.starts_with("Boss falls ")
}

/// Compares the buttons of the page with the steps that the model has here.
fn compare_buttons(walk: &Walk, below: &[Line], depth: usize) -> Option<String> {
    let children = below.iter().take_while(|line| line.depth >= depth);
    let wanted: Vec<_> =
        children.filter(|line| line.depth == depth && !happens(line.step)).collect();
    let buttons = walk.buttons();
    let missing: Vec<_> =
        wanted.iter().map(|line| line.step).filter(|step| !buttons.contains_key(step)).collect();
    let known = |name: &&str| wanted.iter().any(|line| line.step == *name);
    let extra: Vec<_> = buttons.keys().copied().filter(|name| !known(name)).collect();
    // A place without steps below it is known from another path.
    let leaf = below.first().is_none_or(|line| line.depth < depth);
    let same = leaf || (missing.is_empty() && extra.is_empty());
    (!same).then(|| format!("the page lacks {missing:?}, and the model lacks {extra:?}"))
}

/// Differences between the game and the model. Of equal ones, it shows the one with
/// the shortest path.
#[derive(Default)]
struct Report(BTreeMap<String, Vec<(usize, String)>>);

impl Report {
    fn add(&mut self, path: &[&str], kind: &str, problem: &str) {
        let key = format!("{}: {kind}", path.last().unwrap_or(&"the start"));
        let text = format!("{}\n    {}", path.join(" > "), problem.replace('\n', "\n    "));
        self.0.entry(key).or_default().push((path.len(), text));
    }

    fn assert_empty(&self) {
        let mut text = String::new();
        for (key, all) in &self.0 {
            let shortest = all.iter().min().map_or("", |(_, text)| text);
            let _ = write!(text, "\n\n{key}, {} times:\n    {shortest}", all.len());
        }
        assert!(text.is_empty(), "the game leaves the model.{text}\n");
    }
}

#[test]
fn the_game_follows_every_path_of_the_model() {
    let lines = tree();
    assert!(lines.len() > 1000, "the tree is there");
    // The places on the way to a line, one for each step.
    let mut way = vec![Walk::start()];
    let mut names: Vec<&str> = Vec::new();
    let mut report = Report::default();
    if let Some(problem) = compare_buttons(&way[0], &lines, 0) {
        report.add(&names, "buttons", &problem);
    }
    for (index, line) in lines.iter().enumerate() {
        way.truncate(line.depth + 1);
        names.truncate(line.depth);
        names.push(line.step);
        let here = &way[line.depth];
        let ways: Vec<Walk> = if happens(line.step) {
            let mut walk = here.copy();
            walk.happen(line.step);
            vec![walk]
        } else {
            let buttons = here.buttons().remove(line.step).unwrap_or_default();
            let press = |command| {
                let mut walk = here.copy();
                walk.obey(command);
                walk
            };
            buttons.into_iter().map(press).collect()
        };
        for text in ways.iter().map(Walk::text).filter(|text| text != line.text) {
            report.add(&names, "state", &format!("model: {}\ngame:  {text}", line.text));
        }
        // Go on even from a wrong place, so that one defect does not hide another.
        let Some(walk) = ways.into_iter().next() else {
            report.add(&names, "button", "the page does not have it");
            way.push(here.copy());
            continue;
        };
        if walk.text() == line.text
            && let Some(problem) = compare_buttons(&walk, &lines[index + 1..], line.depth + 1)
        {
            report.add(&names, "buttons after it", &problem);
        }
        way.push(walk);
    }
    report.assert_empty();
}
