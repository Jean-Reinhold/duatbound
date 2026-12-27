//! The ferryman on the pages of the tutorial. He points at one thing at a time.
//! The rest of the page goes dark and does not react.

use std::cell::Cell;
use std::rc::Rc;

use duat_core::run::{Action, Run, Stage};
use maud::{Html, html};
use web_sys::{Document, Element, HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::parts::{ferryman, order, skip};
use super::{Command, element};

/// What takes the player to the next point.
#[derive(Clone, Copy, Debug)]
pub enum Wait {
    /// The button in the bubble.
    Next,
    /// An action on the page. No other button reacts.
    Press(fn(Action) -> bool),
    /// The end of the page. Everything reacts.
    Free,
}

impl Wait {
    /// Whether a button of the page reacts while he waits.
    pub fn allows(self, command: Command) -> bool {
        match (self, command) {
            (Self::Free, _) => true,
            (Self::Press(wanted), Command::Act(action)) => wanted(action),
            _ => false,
        }
    }
}

pub struct Point {
    /// Selector of the thing that he points at.
    at: &'static str,
    text: &'static str,
    pub wait: Wait,
}

const LEVEL_UP: [Point; 4] = [
    Point {
        at: ".levelup > .cards",
        text: "You gained a level. For every level you choose one of these bonuses.",
        wait: Wait::Next,
    },
    Point {
        at: ".levelup .cards > li:first-child .change",
        text: "The first number is what you have now. The second is what you will have.",
        wait: Wait::Next,
    },
    Point {
        at: ".levelup .cards > li:first-child .jar",
        text: "Every card also fills a jar. At each round mark, the jar gives you a power for the rest of the run.",
        wait: Wait::Next,
    },
    Point {
        at: ".levelup > .cards",
        text: "Now take the card that you like best.",
        wait: Wait::Press(|action| matches!(action, Action::TakeLevelUp(_))),
    },
];

const SHOP: [Point; 8] = [
    Point {
        at: ".runbar .purse",
        text: "This is your gold. After every hour you can spend it in my shop.",
        wait: Wait::Next,
    },
    Point {
        at: ".wares .cards > li:first-child",
        text: "You can hold four weapons, and all of them attack at once. Buy this bow.",
        wait: Wait::Press(|action| action == Action::Buy(0)),
    },
    Point {
        at: ".bench li:first-child .upgrade",
        text: "An upgrade makes a weapon stronger. The small numbers are its damage before and after.",
        wait: Wait::Next,
    },
    Point {
        at: ".wares .cards > li:nth-child(2) .lock",
        text: "Not enough gold? Lock an item, and it waits for you in the next shop.",
        wait: Wait::Next,
    },
    Point {
        at: ".shop > .stats",
        text: "These are your stats. Every line tells you what its number does.",
        wait: Wait::Next,
    },
    Point {
        at: ".runbar .sins",
        text: "Some strong items add Sin. After hours 3, 6 and 9 it is weighed. With too much Sin, Ammit hunts you.",
        wait: Wait::Next,
    },
    Point {
        at: ".runbar .trail",
        text: "The night has twelve hours, and each one ends with a boss. After an hour with a feather, your Sin is weighed.",
        wait: Wait::Next,
    },
    Point {
        at: ".onward .main",
        text: "That is all. Spend the rest of your gold if you like, then press this button.",
        wait: Wait::Free,
    },
];

/// The points of the current page. Only the tutorial has any.
pub fn points(run: &Run) -> &'static [Point] {
    match run.stage {
        _ if !run.is_practice() => &[],
        Stage::LevelUp { .. } => &LEVEL_UP,
        Stage::Market(_) => &SHOP,
        _ => &[],
    }
}

/// What he says, and the buttons below it.
pub fn bubble(points: &[Point], step: usize) -> Html {
    let Some(point) = points.get(step) else { return Html::default() };
    html! {
        (ferryman())
        p { (point.text) }
        nav {
            (skip())
            span { (step + 1) " / " (points.len()) }
            @if matches!(point.wait, Wait::Next) {
                button.plain type="button" data-first="" data-do=(order(Command::Next)) { "Next" }
            }
        }
    }
}

/// Space between the ring and its target, the bubble and the edge of the page.
const RIM: f64 = 6.0;
const GAP: f64 = 18.0;
const MARGIN: f64 = 10.0;

pub struct Coach {
    document: Document,
    pub root: HtmlElement,
    ring: HtmlElement,
    bubble: HtmlElement,
    point: Option<&'static Point>,
    /// What he waits for. The page looks here before it follows a button.
    wait: Rc<Cell<Wait>>,
    /// Places of the ring and the bubble. The style changes only with them.
    placed: [i32; 6],
}

impl Coach {
    pub fn new(document: &Document, wait: Rc<Cell<Wait>>) -> Result<Self, String> {
        Ok(Self {
            root: element(document, "coach")?,
            ring: element(document, "coach-ring")?,
            bubble: element(document, "coach-bubble")?,
            document: document.clone(),
            point: None,
            wait,
            placed: [0; 6],
        })
    }

    pub fn show(&mut self, points: &'static [Point], step: usize) {
        self.point = points.get(step);
        self.root.set_hidden(self.point.is_none());
        self.wait.set(self.point.map_or(Wait::Free, |point| point.wait));
        if self.point.is_none() {
            return;
        }
        let free = matches!(self.wait.get(), Wait::Free);
        let _ = self.root.class_list().toggle_with_force("free", free);
        self.bubble.set_inner_html(&bubble(points, step).into_string());
        if let Some(target) = self.target() {
            let view = ScrollIntoViewOptions::new();
            view.set_block(ScrollLogicalPosition::Center);
            view.set_inline(ScrollLogicalPosition::Nearest);
            target.scroll_into_view_with_scroll_into_view_options(&view);
        }
        self.place();
    }

    fn target(&self) -> Option<Element> {
        self.document.query_selector(self.point?.at).ok()?
    }

    /// Keeps the ring on its target while the page scrolls or grows. Call it
    /// once a frame.
    pub fn place(&mut self) {
        let Some(target) = self.target() else { return };
        let page = self.root.get_bounding_client_rect();
        let (wide, high) = (page.width(), page.height());
        let at = target.get_bounding_client_rect();
        let bubble = self.bubble.get_bounding_client_rect();
        let (width, height) = (bubble.width(), bubble.height());

        let (left, top) = (at.left() - RIM, at.top() - RIM);
        let (right, bottom) = (at.right() + RIM, at.bottom() + RIM);
        // The first side with enough room: below, above, left, right.
        let across = f64::midpoint(left, right) - width / 2.0;
        let along = f64::midpoint(top, bottom) - height / 2.0;
        let (x, y) = if bottom + GAP + height + MARGIN <= high {
            (across, bottom + GAP)
        } else if top - GAP - height >= MARGIN {
            (across, top - GAP - height)
        } else if left - GAP - width >= MARGIN {
            (left - GAP - width, along)
        } else if right + GAP + width + MARGIN <= wide {
            (right + GAP, along)
        } else {
            (across, high)
        };
        let x = x.min(wide - width - MARGIN).max(MARGIN);
        let y = y.min(high - height - MARGIN).max(MARGIN);

        let now = [left, top, right - left, bottom - top, x, y].map(|value| value.round() as i32);
        if now == self.placed {
            return;
        }
        self.placed = now;
        let [left, top, width, height, x, y] = now;
        let style = self.ring.style();
        let _ = style.set_property("transform", &format!("translate({left}px, {top}px)"));
        let _ = style.set_property("width", &format!("{width}px"));
        let _ = style.set_property("height", &format!("{height}px"));
        let _ = self.bubble.style().set_property("transform", &format!("translate({x}px, {y}px)"));
    }
}
