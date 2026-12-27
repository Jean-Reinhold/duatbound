//! The ferryman in the practice yard. He says what to do and counts along.

use duat_core::world::{Lesson, Phase, World};
use maud::{Html, html};
use web_sys::{Document, HtmlElement};

use super::element;
use super::parts::{ferryman, icon, pad_key, skip};
use crate::input::Device;

/// Everything that changes the panel.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shown {
    lesson: Lesson,
    count: u8,
    learned: bool,
    device: Device,
}

pub struct Panel {
    root: HtmlElement,
    shown: Option<Shown>,
}

impl Panel {
    pub fn new(document: &Document) -> Result<Self, String> {
        Ok(Self { root: element(document, "lesson")?, shown: None })
    }

    pub fn update(&mut self, world: &World, device: Device) {
        let tutor = world.tutor().filter(|_| world.phase == Phase::Fight);
        let now = tutor.map(|tutor| Shown {
            lesson: tutor.lesson,
            count: tutor.count(),
            learned: tutor.is_learned(),
            device,
        });
        if now == self.shown {
            return;
        }
        let fresh = now.map(|now| now.lesson) != self.shown.map(|shown| shown.lesson);
        self.shown = now;
        self.root.set_hidden(now.is_none());
        if let Some(now) = now {
            self.root.set_inner_html(&speech(now, fresh).into_string());
        }
    }
}

fn speech(now: Shown, fresh: bool) -> Html {
    let (title, text) = words(now.lesson, now.device);
    let goal = now.lesson.goal();
    html! {
        div.speech .fresh[fresh] .learned[now.learned] {
            (ferryman())
            div.words {
                @if now.learned {
                    h2 { (icon("check")) (praise(now.lesson)) }
                } @else {
                    h2 { (title) }
                    p { (text) }
                }
            }
            div.side {
                @if goal > 1 {
                    ol.steps aria-label=(format!("{} of {goal}", now.count)) {
                        @for step in 0..goal { li .done[step < now.count] {} }
                    }
                }
                (skip())
            }
        }
    }
}

fn words(lesson: Lesson, device: Device) -> (&'static str, Html) {
    let safe = " Nothing can hurt you while you dash.";
    match lesson {
        Lesson::Walk => {
            let how = match device {
                Device::Touch => html! { "Drag your thumb anywhere on the screen." },
                Device::Pad | Device::PlayStation => html! { "Use the left stick." },
                Device::Keys | Device::Mouse => html! {
                    "Use " kbd { "W" } kbd { "A" } kbd { "S" } kbd { "D" } " or the arrow keys."
                },
            };
            ("Walk into the light", how)
        }
        Lesson::Fight => (
            "Defeat the scarabs",
            html! { "Your weapon attacks on its own. You only have to get close." },
        ),
        Lesson::Gold => {
            ("Collect the gold", html! { "Enemies drop it. Walk near it, and it flies to you." })
        }
        Lesson::Dash => {
            let how = match device {
                Device::Touch => html! { "Tap the round button with your other thumb." (safe) },
                Device::Pad | Device::PlayStation => {
                    html! { "Press " (pad_key("cross", "A")) "." (safe) }
                }
                Device::Keys | Device::Mouse => html! { "Press " kbd { "Space" } "." (safe) },
            };
            ("Dash", how)
        }
        Lesson::Danger => (
            "Leave the red circles",
            html! { "Red on the ground means that something is about to land there." },
        ),
        Lesson::Linen => (
            "Pick up your linen",
            html! { "I throw a pot at you now. A hit tears off linen. Pick it up, and you heal." },
        ),
        Lesson::Boat => (
            "Follow the sun boat",
            html! { "It comes twice every hour. In its light you attack faster and heal." },
        ),
        Lesson::Clock => (
            "Survive until the clock shows zero",
            html! { "Enemies keep coming until then. After that, the boss of the hour arrives." },
        ),
        Lesson::Boss => (
            "Defeat the boss",
            html! { "Leave the marked circles, and slip through the gaps in its rings. When it falls, the hour is over." },
        ),
    }
}

/// The ferryman is pleased, in his way.
const fn praise(lesson: Lesson) -> &'static str {
    match lesson {
        Lesson::Walk => "Good. The legs still work.",
        Lesson::Fight => "They never say goodbye.",
        Lesson::Gold => "Keep some of it for me.",
        Lesson::Dash => "Fast, for somebody your age.",
        Lesson::Danger => "Most people stand still. Once.",
        Lesson::Linen => "Good as new. Almost.",
        Lesson::Boat => "Warm, is it not?",
        Lesson::Clock => "You are still here. So is somebody else.",
        Lesson::Boss => "Only twelve more.",
    }
}
