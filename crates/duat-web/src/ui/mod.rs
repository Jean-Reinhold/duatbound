//! The interface: HTML made in Rust, laid over the canvas.
//!
//! Buttons carry their command as JSON in `data-do`. One listener on the page
//! puts commands into a queue, and the game takes them from there once a frame.

mod coach;
mod focus;
mod hud;
mod lesson;
mod pages;
mod parts;
mod records;
mod stages;
mod tips;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::Action;
use maud::Html;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, HtmlInputElement};

#[cfg(test)]
pub use coach::bubble;
pub use coach::{Point, Wait, points};
pub use hud::{Hud, Reading};
pub use pages::Choice;
pub use stages::Ending;

use crate::flow::Flow;
use crate::input::{Device, Wish, listen};
use crate::save::Settings;
use coach::Coach;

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
    /// The menu of a run between two hours. In an hour, the pause has one.
    Menu,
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
    /// The ferryman goes on to his next point.
    Next,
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

/// The page that fits the state, or none in the arena. `full_screen` is none if
/// the browser has no such mode.
pub fn content(flow: &Flow, settings: &Settings, full_screen: Option<bool>) -> Option<Html> {
    let saved = || flow.vault.run();
    Some(match (flow.page(), &flow.run) {
        (Some(Page::Welcome), _) => pages::welcome(),
        (Some(Page::Choose), _) => pages::choose(flow.choice, &flow.progress, saved().as_ref()),
        (Some(Page::Settings), _) => pages::settings(settings, full_screen),
        (Some(Page::Collection(tab)), _) => pages::collection(tab, &flow.progress),
        (Some(Page::Help), run) => pages::help(run.is_none()),
        (Some(Page::Menu), Some(run)) => pages::menu(run),
        (Some(Page::Quit), Some(run)) => pages::quit(run),
        (None, Some(run)) if flow.is_paused() => pages::pause(run),
        (None, Some(run)) => return stages::stage(run, &flow.ending),
        (_, None) => pages::title(saved().as_ref(), &flow.progress, flow.vault.works()),
    })
}

pub struct Ui {
    document: Document,
    root: HtmlElement,
    page: HtmlElement,
    toasts: HtmlElement,
    queue: Rc<RefCell<Vec<Command>>>,
    coach: Coach,
    /// What the ferryman waits for. Until then, no other button reacts.
    wait: Rc<Cell<Wait>>,
    pub hud: Hud,
}

pub fn element(document: &Document, id: &str) -> Result<HtmlElement, String> {
    document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into().ok())
        .ok_or_else(|| format!("the page has no #{id}"))
}

fn is_inside(element: &Element, selector: &str) -> bool {
    element.closest(selector).ok().flatten().is_some()
}

/// The nearest ancestor of the event target that matches a selector.
fn closest(event: &web_sys::Event, selector: &str) -> Option<Element> {
    event.target()?.dyn_into::<Element>().ok()?.closest(selector).ok()?
}

/// The command that a button carries.
fn command_of(button: &Element) -> Option<Command> {
    serde_json::from_str(&button.get_attribute("data-do")?).ok()
}

/// The place of a slider as a command.
fn slide_of(input: &HtmlInputElement) -> Option<Command> {
    let slider = serde_json::from_str(&input.get_attribute("data-slide")?).ok()?;
    Some(Command::Slide(slider, input.value_as_number() as f32 / 100.0))
}

impl Ui {
    pub fn new(document: &Document) -> Result<Self, String> {
        let root = element(document, "ui")?;
        let queue = Rc::new(RefCell::new(Vec::new()));
        let wait = Rc::new(Cell::new(Wait::Free));

        let clicks = Rc::clone(&queue);
        let waits = Rc::clone(&wait);
        listen::<web_sys::Event>(&root, "click", true, move |event| {
            let Some(button) = closest(&event, "[data-do]") else { return };
            if button.get_attribute("aria-disabled").as_deref() == Some("true") {
                return;
            }
            let reacts = |command: &_| waits.get().allows(*command) || is_inside(&button, "#coach");
            clicks.borrow_mut().extend(command_of(&button).filter(reacts));
        });
        // Browsers make a click for the first finger only. The buttons of the
        // arena also work while a thumb walks, so they react to the touch.
        let arena = element(document, "hud")?;
        let taps = Rc::clone(&queue);
        listen::<web_sys::Event>(&arena, "touchstart", false, move |event| {
            let Some(button) = closest(&event, "[data-quick]") else { return };
            // Now no click follows, and the command does not come twice.
            event.prevent_default();
            taps.borrow_mut().extend(command_of(&button));
        });
        let slides = Rc::clone(&queue);
        listen::<web_sys::Event>(&root, "input", true, move |event| {
            let input = event.target().and_then(|target| target.dyn_into().ok());
            slides.borrow_mut().extend(input.as_ref().and_then(slide_of));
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
            coach: Coach::new(document, Rc::clone(&wait))?,
            wait,
            hud: Hud::new(document)?,
            document: document.clone(),
            root,
            queue,
        })
    }

    pub fn commands(&self) -> Vec<Command> {
        std::mem::take(&mut self.queue.borrow_mut())
    }

    /// Buttons that react now, on the page and in the bubble of the ferryman.
    fn stops(&self) -> Vec<HtmlElement> {
        let mut stops = focus::stops(&self.page);
        let wait = self.wait.get();
        if !matches!(wait, Wait::Free) {
            stops.retain(|stop| command_of(stop).is_some_and(|command| wait.allows(command)));
        }
        stops.extend(focus::stops(&self.coach.root));
        stops
    }

    /// Keeps the ferryman beside the thing he points at. Call it once a frame.
    pub fn place(&mut self) {
        self.coach.place();
    }

    /// Shows a page, or nothing. The focus stays on the button with the same
    /// command, so that a player can press it again. `points` is what the
    /// ferryman says about the page, and `step` is where he is.
    pub fn show(
        &mut self,
        content: Option<Html>,
        fresh: bool,
        points: &'static [Point],
        step: usize,
    ) {
        let focused = self.document.active_element().and_then(|element| {
            element.get_attribute("data-key").or_else(|| element.get_attribute("data-do"))
        });
        let scroll = self.page.scroll_top();
        tips::hide(&self.document);
        self.page.set_hidden(content.is_none());
        let Some(content) = content else {
            self.page.set_inner_html("");
            self.coach.show(&[], 0);
            return;
        };
        // Only a new page moves in. One that changed under a click stands still.
        let _ = self.page.toggle_attribute_with_force("data-fresh", fresh);
        self.page.set_inner_html(&content.into_string());
        self.page.set_scroll_top(if fresh { 0 } else { scroll });
        self.coach.show(points, step);
        let stops = self.stops();
        let kept = !fresh && focused.is_some_and(|key| focus::by_key(&stops, &key));
        if !kept {
            focus::first(&stops);
            tips::hide(&self.document);
        }
    }

    /// Puts the focus on the button of a command, if the page has one.
    pub fn point_at(&self, command: Command) {
        focus::by_key(&self.stops(), &parts::order(command));
    }

    /// Moves the focus, the focused slider or the page, or presses the focused
    /// button.
    pub fn navigate(&self, wish: Wish) {
        let stops = self.stops();
        let (x, y) = match wish {
            Wish::Up => (0.0, -1.0),
            Wish::Down => (0.0, 1.0),
            Wish::Left => (-1.0, 0.0),
            Wish::Right => (1.0, 0.0),
            Wish::Confirm => return focus::press(&self.document, &stops),
            _ => return,
        };
        if x != 0.0 && self.push_slider(x) {
            return;
        }
        let view = self.page.get_bounding_client_rect();
        if !focus::shift(&self.document, &stops, (x, y), &view) {
            let jump = web_sys::ScrollToOptions::new();
            jump.set_top(y * view.height() * 0.4);
            jump.set_behavior(web_sys::ScrollBehavior::Smooth);
            self.page.scroll_by_with_scroll_to_options(&jump);
        }
    }

    /// Moves the focused slider by one step. The browser does that for keys, but
    /// not for a gamepad.
    fn push_slider(&self, steps: f64) -> bool {
        let focused = self.document.active_element();
        let Some(input) = focused.and_then(|element| element.dyn_into::<HtmlInputElement>().ok())
        else {
            return false;
        };
        let step: f64 = input.step().parse().unwrap_or(1.0);
        input.set_value_as_number(input.value_as_number() + steps * step);
        self.queue.borrow_mut().extend(slide_of(&input));
        true
    }

    /// Scrolls the page, for the right stick of a gamepad.
    pub fn scroll(&self, pixels: f64) {
        self.page.scroll_by_with_x_and_y(0.0, pixels);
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

    /// The style sheet shows the focus only to players who steer with it, and
    /// names the buttons of the gamepad that they hold.
    pub fn set_device(&self, device: Device) {
        let name = match device {
            Device::Keys => "keys",
            Device::Pad => "pad",
            Device::PlayStation => "playstation",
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
