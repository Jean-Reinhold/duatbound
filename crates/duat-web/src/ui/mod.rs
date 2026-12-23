//! The interface: HTML made in Rust, laid over the canvas.
//!
//! Buttons carry their command as JSON in `data-do`. One listener on the page
//! puts commands into a queue, and the game takes them from there once a frame.

mod focus;
mod hud;
mod lesson;
mod pages;
mod parts;
mod records;
mod stages;
mod tips;

use std::cell::RefCell;
use std::rc::Rc;

use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::Action;
use maud::Html;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, HtmlInputElement};

pub use hud::{Hud, Reading};
pub use pages::{Choice, choose, collection, help, pause, quit, settings, title, welcome};
pub use stages::{Ending, stage};

use crate::input::{Device, Wish, listen};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Records,
    Foes,
    Relics,
    Weapons,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    /// Offers the tutorial.
    Welcome,
    Choose,
    Settings,
    Collection(Tab),
    Help,
    /// Asks before a run is thrown away.
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Switch {
    Muted,
    Numbers,
    Calm,
    Shake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slider {
    Music,
    Effects,
}

/// Everything a player can ask for with a button.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    Open(Page),
    Back,
    Choose(HeroId),
    Arm(WeaponId),
    Difficulty(u8),
    Start,
    /// The same mummy and weapon once more.
    Again,
    Continue,
    Tutorial,
    SkipTutorial,
    Act(Action),
    Pause,
    Resume,
    Quit,
    Leave,
    Flip(Switch),
    Slide(Slider, f32),
    Fullscreen,
    Dash,
    /// The pointer or the focus came to a button.
    Touched,
}

pub struct Ui {
    document: Document,
    root: HtmlElement,
    page: HtmlElement,
    toasts: HtmlElement,
    queue: Rc<RefCell<Vec<Command>>>,
    pub hud: Hud,
}

pub fn element(document: &Document, id: &str) -> Result<HtmlElement, String> {
    document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into().ok())
        .ok_or_else(|| format!("the page has no #{id}"))
}

/// The nearest ancestor of the event target that matches a selector.
fn closest(event: &web_sys::Event, selector: &str) -> Option<Element> {
    event.target()?.dyn_into::<Element>().ok()?.closest(selector).ok()?
}

impl Ui {
    pub fn new(document: &Document) -> Result<Self, String> {
        let root = element(document, "ui")?;
        let queue = Rc::new(RefCell::new(Vec::new()));

        let clicks = Rc::clone(&queue);
        listen::<web_sys::Event>(&root, "click", true, move |event| {
            let Some(button) = closest(&event, "[data-do]") else { return };
            if button.get_attribute("aria-disabled").as_deref() == Some("true") {
                return;
            }
            let command = button.get_attribute("data-do");
            if let Some(command) = command.and_then(|text| serde_json::from_str(&text).ok()) {
                clicks.borrow_mut().push(command);
            }
        });
        let slides = Rc::clone(&queue);
        listen::<web_sys::Event>(&root, "input", true, move |event| {
            let Some(target) = closest(&event, "[data-slide]") else { return };
            let slider = target
                .get_attribute("data-slide")
                .and_then(|text| serde_json::from_str::<Slider>(&text).ok());
            let value = target.dyn_into::<HtmlInputElement>().map(|input| input.value_as_number());
            if let (Some(slider), Ok(value)) = (slider, value) {
                slides.borrow_mut().push(Command::Slide(slider, value as f32 / 100.0));
            }
        });
        // The sound of a button must not repeat while the pointer rests on it.
        for name in ["pointerover", "focusin"] {
            let touches = Rc::clone(&queue);
            let last = RefCell::new(None::<Element>);
            listen::<web_sys::Event>(&root, name, true, move |event| {
                let button = closest(&event, "button[data-do]");
                if button != *last.borrow() {
                    if button.is_some() {
                        touches.borrow_mut().push(Command::Touched);
                    }
                    *last.borrow_mut() = button;
                }
            });
        }
        tips::watch(document, &root)?;
        Ok(Self {
            page: element(document, "page")?,
            toasts: element(document, "toasts")?,
            hud: Hud::new(document)?,
            document: document.clone(),
            root,
            queue,
        })
    }

    pub fn commands(&self) -> Vec<Command> {
        std::mem::take(&mut self.queue.borrow_mut())
    }

    /// Shows a page, or nothing. The focus stays on the button with the same
    /// command, so that a player can press it again.
    pub fn show(&self, content: Option<Html>, fresh: bool) {
        let focused = self.document.active_element().and_then(|element| {
            element.get_attribute("data-key").or_else(|| element.get_attribute("data-do"))
        });
        let scroll = self.page.scroll_top();
        tips::hide(&self.document);
        self.page.set_hidden(content.is_none());
        let Some(content) = content else {
            self.page.set_inner_html("");
            return;
        };
        self.page.set_inner_html(&content.into_string());
        let stops = focus::stops(&self.page);
        if fresh {
            self.page.set_scroll_top(0);
            focus::first(&stops);
        } else {
            self.page.set_scroll_top(scroll);
            if !focused.is_some_and(|key| focus::by_key(&stops, &key)) {
                focus::first(&stops);
            }
        }
    }

    /// Moves the focus or presses the focused button.
    pub fn navigate(&self, wish: Wish) {
        let stops = focus::stops(&self.page);
        match wish {
            Wish::Up => focus::shift(&self.document, &stops, (0.0, -1.0)),
            Wish::Down => focus::shift(&self.document, &stops, (0.0, 1.0)),
            Wish::Left => focus::shift(&self.document, &stops, (-1.0, 0.0)),
            Wish::Right => focus::shift(&self.document, &stops, (1.0, 0.0)),
            Wish::Confirm => focus::press(&self.document, &stops),
            _ => {}
        }
    }

    pub fn toast(&self, text: &str) {
        let Ok(line) = self.document.create_element("p") else { return };
        line.set_text_content(Some(text));
        let _ = self.toasts.append_child(&line);
        while self.toasts.child_element_count() > 3 {
            self.toasts.first_element_child().inspect(Element::remove);
        }
        let gone = line.clone();
        listen::<web_sys::Event>(&line, "animationend", true, move |_| gone.remove());
    }

    /// Names the scene in the markup, so that the style sheet can react to it.
    pub fn set_scene(&self, scene: &str) {
        let _ = self.root.set_attribute("data-scene", scene);
    }

    /// The style sheet shows the focus only to players who steer with it.
    pub fn set_device(&self, device: Device) {
        let name = match device {
            // Both move a focus that the player has to see.
            Device::Keys | Device::Pad => "keys",
            Device::Mouse => "mouse",
            Device::Touch => "touch",
        };
        if self.root.get_attribute("data-device").as_deref() != Some(name) {
            let _ = self.root.set_attribute("data-device", name);
        }
    }

    /// Presses the button of the card with this number.
    pub fn pick(&self, number: u32) {
        let cards = self.page.query_selector_all(".cards > li").ok();
        let card = cards.and_then(|cards| cards.get(number)?.dyn_into::<Element>().ok());
        let button = card.and_then(|card| card.query_selector("[data-do]").ok().flatten());
        if let Some(button) = button.and_then(|button| button.dyn_into::<HtmlElement>().ok()) {
            button.click();
        }
    }

    /// Puts the chosen mummy into the boat of the title page.
    pub fn set_rider(&self, hero: HeroId) {
        if let Ok(rider) = element(&self.document, "rider") {
            rider.set_inner_html(&parts::hero_art(hero, false).into_string());
        }
    }
}
