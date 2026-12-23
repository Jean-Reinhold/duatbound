//! Progress, settings and the current run in the storage of the browser.

use duat_core::progress::Progress;
use duat_core::run::Run;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use web_sys::Storage;

use crate::render::Taste;

const PROGRESS: &str = "duatbound.progress";
const SETTINGS: &str = "duatbound.settings";
const RUN: &str = "duatbound.run";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub effects: f32,
    pub muted: bool,
    pub shake: f32,
    pub numbers: bool,
    pub calm: bool,
    /// The hints of the first hour were shown.
    pub taught: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: 0.7,
            effects: 0.8,
            muted: false,
            shake: 1.0,
            numbers: true,
            calm: false,
            taught: false,
        }
    }
}

impl Settings {
    pub fn taste(&self) -> Taste {
        Taste { shake: self.shake, numbers: self.numbers, calm: self.calm }
    }
}

pub struct Vault {
    /// Private windows can refuse storage. The game then forgets on reload.
    storage: Option<Storage>,
}

impl Vault {
    pub fn new(window: &web_sys::Window) -> Self {
        Self { storage: window.local_storage().ok().flatten() }
    }

    fn load<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let text = self.storage.as_ref()?.get_item(key).ok()??;
        serde_json::from_str(&text).ok()
    }

    fn store(&self, key: &str, value: &impl Serialize) {
        if let (Some(storage), Ok(text)) = (&self.storage, serde_json::to_string(value)) {
            let _ = storage.set_item(key, &text);
        }
    }

    pub fn progress(&self) -> Progress {
        self.load(PROGRESS).unwrap_or_default()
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

    pub fn run(&self) -> Option<Run> {
        self.load(RUN)
    }

    pub fn keep_run(&self, run: &Run) {
        self.store(RUN, run);
    }

    pub fn forget_run(&self) {
        if let Some(storage) = &self.storage {
            let _ = storage.remove_item(RUN);
        }
    }
}
