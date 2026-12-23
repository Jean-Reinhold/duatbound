//! The numbers on screen while the mummy fights.

use duat_core::content::hours::LAST_HOUR;
use duat_core::run::Run;
use duat_core::world::{DASH_COOLDOWN, Phase, World};
use web_sys::{Document, HtmlElement};

use super::element;
use super::lesson::Panel;
use crate::input::{Device, Stick};

/// An element that is touched only when its text changes.
struct Label {
    element: HtmlElement,
    text: String,
}

impl Label {
    fn new(document: &Document, id: &str) -> Result<Self, String> {
        Ok(Self { element: element(document, id)?, text: String::new() })
    }

    fn set(&mut self, text: String) {
        if self.text != text {
            self.element.set_text_content(Some(&text));
            self.text = text;
        }
    }
}

/// A bar that is touched only when it moves by at least half a percent.
struct Gauge {
    element: HtmlElement,
    share: f32,
}

impl Gauge {
    fn new(document: &Document, id: &str) -> Result<Self, String> {
        Ok(Self { element: element(document, id)?, share: -1.0 })
    }

    fn set(&mut self, share: f32) {
        let share = share.clamp(0.0, 1.0);
        if (share - self.share).abs() >= 0.005 || (share == 0.0) != (self.share == 0.0) {
            let _ = self.element.style().set_property("--share", &format!("{share:.3}"));
            self.share = share;
        }
    }
}

/// Values that come from outside the world.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub run: &'a Run,
    pub world: &'a World,
    pub stick: Option<Stick>,
    pub device: Device,
}

pub struct Hud {
    root: HtmlElement,
    health: Gauge,
    health_text: Label,
    ka: Gauge,
    level: Label,
    gold: Label,
    hour: Label,
    clock: Label,
    sin: Label,
    boss: HtmlElement,
    boss_name: Label,
    boss_life: Gauge,
    dash: Gauge,
    stick: HtmlElement,
    thumb: HtmlElement,
    hint: Label,
    banner: HtmlElement,
    panel: Panel,
    shown: bool,
    boss_shown: bool,
    stick_shown: bool,
    urgent: bool,
    wounded: bool,
}

impl Hud {
    pub fn new(document: &Document) -> Result<Self, String> {
        Ok(Self {
            root: element(document, "hud")?,
            health: Gauge::new(document, "health")?,
            health_text: Label::new(document, "health-text")?,
            ka: Gauge::new(document, "ka")?,
            level: Label::new(document, "level")?,
            gold: Label::new(document, "gold")?,
            hour: Label::new(document, "hour")?,
            clock: Label::new(document, "clock")?,
            sin: Label::new(document, "sin")?,
            boss: element(document, "boss")?,
            boss_name: Label::new(document, "boss-name")?,
            boss_life: Gauge::new(document, "boss-life")?,
            dash: Gauge::new(document, "dash")?,
            stick: element(document, "stick")?,
            thumb: element(document, "thumb")?,
            hint: Label::new(document, "hint")?,
            banner: element(document, "banner")?,
            panel: Panel::new(document)?,
            shown: false,
            boss_shown: false,
            stick_shown: false,
            urgent: false,
            wounded: false,
        })
    }

    pub fn show(&mut self, shown: bool) {
        if self.shown != shown {
            self.shown = shown;
            self.root.set_hidden(!shown);
        }
    }

    pub fn update(&mut self, reading: Reading) {
        let Reading { run, world, stick, device } = reading;
        let player = &world.player;
        let share = player.health.max(0.0) / player.max_health;
        self.health.set(share);
        self.health_text.set(format!("{} / {}", player.health.max(0.0).ceil(), player.max_health));
        let wounded = share < 0.3;
        if wounded != self.wounded {
            self.wounded = wounded;
            let _ = self.root.class_list().toggle_with_force("wounded", wounded);
        }

        // Ka from this hour is not in the run yet, so levels are counted ahead.
        let (level, ka) = level_ahead(run, world.gains.ka);
        self.ka.set(ka);
        let gained = level - run.level;
        self.level.set(if gained > 0 {
            format!("Level {level} (+{gained})")
        } else {
            format!("Level {level}")
        });
        self.gold.set((run.gold + world.gains.gold).to_string());
        self.sin.set(run.sin.to_string());
        self.hour.set(if run.is_practice() {
            "Tutorial".to_owned()
        } else if world.hour <= LAST_HOUR {
            format!("Hour {} of {LAST_HOUR}", world.hour)
        } else {
            format!("Hour {}", world.hour)
        });
        let left =
            if matches!(world.phase, Phase::Fight) { world.seconds_left().ceil() } else { 0.0 };
        // The clock of the tutorial starts with its last lesson.
        self.clock.set(if left.is_finite() { format!("{left}") } else { String::new() });
        self.panel.update(world, device);
        let urgent = left <= 5.0 && left > 0.0;
        if urgent != self.urgent {
            self.urgent = urgent;
            let _ = self.root.class_list().toggle_with_force("urgent", urgent);
        }

        let boss = world.boss();
        if boss.is_some() != self.boss_shown {
            self.boss_shown = boss.is_some();
            self.boss.set_hidden(boss.is_none());
        }
        if let Some(boss) = boss {
            self.boss_name.set(boss.def().name.to_owned());
            self.boss_life.set(boss.life / boss.max_life);
        }
        self.dash.set(1.0 - player.dash_wait / DASH_COOLDOWN);
        self.place_stick(stick);
    }

    fn place_stick(&mut self, stick: Option<Stick>) {
        if stick.is_some() != self.stick_shown {
            self.stick_shown = stick.is_some();
            self.stick.set_hidden(stick.is_none());
        }
        if let Some(stick) = stick {
            let base = format!("translate({:.0}px, {:.0}px)", stick.origin.x, stick.origin.y);
            let _ = self.stick.style().set_property("transform", &base);
            let away = stick.at - stick.origin;
            let thumb = format!("translate({:.0}px, {:.0}px)", away.x, away.y);
            let _ = self.thumb.style().set_property("transform", &thumb);
        }
    }

    pub fn hint(&mut self, text: &str) {
        self.hint.set(text.to_owned());
    }

    /// Announces an hour. The style sheet fades the text out.
    pub fn announce(&self, world: &World, ammit: bool) {
        let def = world.def();
        let omen = match (def.boss, ammit, def.omen) {
            (Some(boss), ..) => format!("Boss: {}", boss.def().name),
            (None, true, _) => "Ammit hunts you!".to_owned(),
            (None, false, Some(omen)) => omen.text().to_owned(),
            (None, false, None) => String::new(),
        };
        let banner = maud::html! {
            div {
                p.count {
                    @if world.tutor().is_some() { "Tutorial" } @else { "Hour " (world.hour) }
                }
                h2 { (def.name) }
                p { (def.line) }
                @if !omen.is_empty() { p.omen { (omen) } }
            }
        };
        self.banner.set_inner_html(&banner.into_string());
    }
}

/// The level and the share of the next one, with the ka of this hour.
fn level_ahead(run: &Run, gained: f32) -> (u16, f32) {
    let mut ahead = (run.level, run.ka + gained);
    loop {
        let needed = Run::ka_for(ahead.0);
        if ahead.1 < needed {
            return (ahead.0, ahead.1 / needed);
        }
        ahead = (ahead.0 + 1, ahead.1 - needed);
    }
}
