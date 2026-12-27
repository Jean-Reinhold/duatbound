//! Progress, settings and the current run in the local storage of the browser.

use duat_core::progress::Progress;
use duat_core::run::Run;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use web_sys::{Navigator, Storage};

use crate::render::Taste;
use crate::ui::Choice;

pub const PROGRESS: &str = "duatbound.progress";
const SETTINGS: &str = "duatbound.settings";
const CHOICE: &str = "duatbound.choice";
const RUN: &str = "duatbound.run";
/// A copy of progress that this version cannot read.
const UNREADABLE: &str = "duatbound.unreadable";
const PROBE: &str = "duatbound.probe";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub effects: f32,
    pub muted: bool,
    pub shake: f32,
    pub numbers: bool,
    pub calm: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { music: 0.7, effects: 0.8, muted: false, shake: 1.0, numbers: true, calm: false }
    }
}

impl Settings {
    pub fn taste(&self) -> Taste {
        Taste { shake: self.shake, numbers: self.numbers, calm: self.calm }
    }
}

pub struct Vault {
    storage: Option<Storage>,
}

impl Vault {
    pub fn new(window: &web_sys::Window) -> Self {
        // Some private windows have a storage that refuses every write.
        let writes = |storage: &Storage| {
            storage.set_item(PROBE, "1").and_then(|()| storage.remove_item(PROBE)).is_ok()
        };
        Self { storage: window.local_storage().ok().flatten().filter(writes) }
    }

    /// False if the browser forgets everything when the page closes.
    pub fn works(&self) -> bool {
        self.storage.is_some()
    }

    /// Asks the browser to keep the storage even when the disk gets full.
    pub fn protect(navigator: &Navigator) {
        // The answer does not change anything for the game.
        let _ = navigator.storage().persist();
    }

    fn read(&self, key: &str) -> Option<String> {
        self.storage.as_ref()?.get_item(key).ok()?
    }

    fn write(&self, key: &str, text: &str) {
        if let Some(storage) = &self.storage {
            let _ = storage.set_item(key, text);
        }
    }

    fn load<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_str(&self.read(key)?).ok()
    }

    fn store(&self, key: &str, value: &impl Serialize) {
        if let Ok(text) = serde_json::to_string(value) {
            self.write(key, &text);
        }
    }

    pub fn progress(&self) -> Progress {
        let Some(text) = self.read(PROGRESS) else { return Progress::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            // The next save writes over it, so a copy stays behind.
            self.write(UNREADABLE, &text);
            Progress::default()
        })
    }

    pub fn keep_progress(&self, progress: &Progress) {
        self.store(PROGRESS, progress);
    }

    /// The saved settings, or none on the first visit.
    pub fn settings(&self) -> Option<Settings> {
        self.load(SETTINGS)
    }

    pub fn keep_settings(&self, settings: &Settings) {
        self.store(SETTINGS, settings);
    }

    /// Mummy, weapon and difficulty of the last run.
    pub fn choice(&self) -> Option<Choice> {
        self.load(CHOICE)
    }

    pub fn keep_choice(&self, choice: Choice) {
        self.store(CHOICE, &choice);
    }

    pub fn run(&self) -> Option<Run> {
        let mut run: Run = self.load(RUN)?;
        run.renew();
        Some(run)
    }

    /// The tutorial is not stored. It must not replace the run of the player.
    pub fn keep_run(&self, run: &Run) {
        if !run.is_practice() {
            self.store(RUN, run);
        }
    }

    pub fn forget_run(&self) {
        if let Some(storage) = &self.storage {
            let _ = storage.remove_item(RUN);
        }
    }
}
