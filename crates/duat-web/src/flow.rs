//! The way through the game: the open pages, the run, and what stays of it.
//!
//! Nothing here knows the browser, so a test takes every path that a player can
//! take. `docs/model` describes these paths and checks what holds on all of them.

use std::mem::{discriminant, take};

use duat_core::content::difficulties::difficulty;
use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::progress::Progress;
use duat_core::run::{Action, Refusal, Run, Stage};
use duat_core::world::{Input, World};

use crate::save::Vault;
use crate::ui::{Choice, Command, Ending, Page, Point, Tab, Wait, points};

#[cfg(test)]
mod tests;

/// What a command changed. The shell turns it into picture and sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Nothing,
    /// The same page shows something else.
    Changed,
    /// Another page is open, or none any more.
    Page,
    /// This page is closed, and the one below is back.
    Closed(Page),
    /// An hour begins in a new arena.
    Hour,
    /// The run goes on to its next stage.
    Stage,
    Refused(Refusal),
}

pub struct Flow {
    pub vault: Vault,
    pub progress: Progress,
    pub choice: Choice,
    pub run: Option<Run>,
    pub ending: Ending,
    /// Mummies that woke up and that nobody announced yet.
    woken: Vec<HeroId>,
    /// Open pages, the visible one last.
    pages: Vec<Page>,
    /// The arena stands still, or there is no run at all.
    paused: bool,
    /// Point of the ferryman on the current page of the tutorial.
    step: usize,
}

impl Flow {
    pub fn new(vault: Vault) -> Self {
        let first = Choice { hero: HeroId::Ankhu, weapon: WeaponId::Khopesh, difficulty: 0 };
        Self {
            progress: vault.progress(),
            choice: vault.choice().unwrap_or(first),
            vault,
            run: None,
            ending: Ending::default(),
            woken: Vec::new(),
            pages: Vec::new(),
            paused: true,
            step: 0,
        }
    }

    // What the player sees

    /// The page that lies on top of the game.
    pub fn page(&self) -> Option<Page> {
        self.pages.last().copied()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn in_hour(&self) -> bool {
        self.run.as_ref().is_some_and(|run| run.stage == Stage::Hour)
    }

    pub fn is_fighting(&self) -> bool {
        !self.paused && self.pages.is_empty() && self.in_hour()
    }

    /// A page of the run is open and no other one covers it.
    fn is_between_hours(&self) -> bool {
        self.pages.is_empty()
            && !self.in_hour()
            && self.run.as_ref().is_some_and(|run| !matches!(run.stage, Stage::Over(_)))
    }

    pub fn world(&self) -> Option<&World> {
        self.run.as_ref()?.world.as_deref()
    }

    /// What the ferryman says about the page of the run, and where he is.
    pub fn points(&self) -> (&'static [Point], usize) {
        match &self.run {
            Some(run) if !self.paused && self.pages.is_empty() => (points(run), self.step),
            _ => (&[], 0),
        }
    }

    /// What Escape, Circle and Options do here.
    pub fn way_out(&self) -> Command {
        if self.is_fighting() {
            Command::Pause
        } else if self.is_between_hours() {
            Command::Open(Page::Menu)
        } else {
            Command::Back
        }
    }

    /// Mummies that woke up since the last call.
    pub fn take_woken(&mut self) -> Vec<HeroId> {
        take(&mut self.woken)
    }

    // What the player does

    /// Follows a command. `seed` is for the run that it may start.
    pub fn obey(&mut self, command: Command, seed: u64) -> News {
        match command {
            Command::Open(page) => return self.open(page),
            Command::Back => return self.back(),
            Command::Start => return self.begin(seed),
            Command::Again => {
                // The player may have looked at another mummy since the start.
                self.choice = self.vault.choice().unwrap_or(self.choice);
                return self.begin(seed);
            }
            Command::Continue => return self.go_on(),
            Command::Act(action) => return self.act(action),
            Command::Pause => return self.pause(),
            Command::Tutorial => {
                self.run = Some(Run::practice(seed));
                self.step = 0;
                return self.enter_hour();
            }
            Command::SkipTutorial => {
                self.progress.taught = true;
                self.vault.keep_progress(&self.progress);
                self.leave_run();
                self.pages.push(Page::Choose);
            }
            Command::Resume => self.paused = false,
            Command::Quit => {
                self.give_up();
                self.vault.forget_run();
                self.leave_run();
            }
            Command::Leave => self.leave_run(),
            Command::Choose(hero) => {
                self.choice.hero = hero;
                self.choice.weapon = hero.def().arms[0];
                return News::Changed;
            }
            Command::Arm(weapon) => {
                self.choice.weapon = weapon;
                return News::Changed;
            }
            Command::Difficulty(number) => {
                self.choice.difficulty = number.min(self.progress.open_difficulty);
                return News::Changed;
            }
            Command::Next => {
                self.step += 1;
                return News::Changed;
            }
            // The shell does these.
            Command::Flip(_)
            | Command::Slide(..)
            | Command::Fullscreen
            | Command::Dash
            | Command::Touched => return News::Nothing,
        }
        News::Page
    }

    fn open(&mut self, page: Page) -> News {
        // Somebody who never played gets an offer first.
        let new = page == Page::Choose && self.progress.is_new();
        let page = if new { Page::Welcome } else { page };
        if page == Page::Choose {
            self.leave_run();
        }
        // Tabs replace each other. Other pages stack up.
        if matches!((self.page(), page), (Some(Page::Collection(_)), Page::Collection(_))) {
            self.pages.pop();
        }
        self.pages.push(page);
        News::Page
    }

    fn back(&mut self) -> News {
        match self.pages.pop() {
            Some(Page::Collection(_)) => News::Closed(Page::Collection(Tab::Records)),
            Some(page) => News::Closed(page),
            None if self.paused && self.run.is_some() => {
                self.paused = false;
                News::Page
            }
            None => News::Nothing,
        }
    }

    pub fn pause(&mut self) -> News {
        if !self.is_fighting() {
            return News::Nothing;
        }
        self.paused = true;
        News::Page
    }

    fn begin(&mut self, seed: u64) -> News {
        if !self.progress.is_unlocked(self.choice.hero) {
            return News::Nothing;
        }
        self.vault.keep_choice(self.choice);
        // A run that waits in the storage ends here. It still counts.
        self.run = self.vault.run();
        self.give_up();
        let Choice { hero, weapon, difficulty } = self.choice;
        self.ending = Ending::default();
        self.run = Some(Run::new(hero, weapon, difficulty, seed));
        self.enter_hour()
    }

    /// Goes on with the stored run.
    fn go_on(&mut self) -> News {
        self.ending = Ending::default();
        self.run = self.vault.run();
        if self.in_hour() {
            return self.enter_hour();
        }
        self.paused = self.run.is_none();
        News::Stage
    }

    /// An hour begins, or begins again after a reload.
    fn enter_hour(&mut self) -> News {
        self.paused = false;
        self.pages.clear();
        if let Some(run) = &mut self.run {
            run.resume();
            self.vault.keep_run(run);
        }
        News::Hour
    }

    /// Back to the title. The run is gone from memory, not from the storage.
    fn leave_run(&mut self) {
        self.run = None;
        self.paused = true;
        self.pages.clear();
    }

    fn act(&mut self, action: Action) -> News {
        let (points, step) = self.points();
        let waited = points.get(step).is_some_and(|point| matches!(point.wait, Wait::Press(_)));
        let Some(run) = &mut self.run else { return News::Nothing };
        let place = |run: &Run| (discriminant(&run.stage), run.level_ups_left(), run.chests_left());
        let before = place(run);
        if let Err(refusal) = run.act(action) {
            return News::Refused(refusal);
        }
        let changed = before != place(run);
        if changed {
            self.step = 0;
        } else if waited {
            // The player did what the ferryman asked for.
            self.step += 1;
        }
        if run.is_practice() && matches!(run.stage, Stage::Over(_)) {
            self.progress.finish_tutorial();
            self.vault.keep_progress(&self.progress);
        }
        if run.stage == Stage::Hour {
            return self.enter_hour();
        }
        self.vault.keep_run(run);
        if changed { News::Stage } else { News::Changed }
    }

    // What happens to the player

    /// One step of the hour. After the last one, the run is at its next stage.
    pub fn tick(&mut self, input: Input) -> News {
        let Some(run) = &mut self.run else { return News::Nothing };
        run.tick(input);
        if run.stage == Stage::Hour {
            return News::Nothing;
        }
        self.record();
        match &self.run {
            Some(run) if !matches!(run.stage, Stage::Over(_)) => self.vault.keep_run(run),
            _ => self.vault.forget_run(),
        }
        News::Stage
    }

    /// Advice for what just happened, if it is new to the player.
    pub fn advise(&mut self) -> Option<&'static str> {
        let world = self.run.as_ref()?.world.as_ref()?;
        let advice = self.progress.advise(world)?;
        self.vault.keep_progress(&self.progress);
        Some(advice.text())
    }

    /// Ends the run where it stands. It counts all the same.
    fn give_up(&mut self) {
        if let Some(run) = &mut self.run {
            run.give_up();
        }
        self.record();
    }

    /// Takes what is new in the run over into the progress, and stores it.
    fn record(&mut self) {
        let Some(run) = &mut self.run else { return };
        let unlocked = self.progress.observe(run);
        self.woken.extend(&unlocked);
        self.ending.unlocked.extend(unlocked);
        if matches!(run.stage, Stage::Over(_)) {
            let open = self.progress.open_difficulty;
            self.progress.close(run);
            if self.progress.open_difficulty > open {
                self.ending.opened = Some(difficulty(self.progress.open_difficulty).name);
            }
        }
        self.vault.keep_progress(&self.progress);
    }
}
