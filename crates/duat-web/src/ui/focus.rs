//! Moves the focus between buttons in the direction of a key or a stick.

use wasm_bindgen::JsCast;
use web_sys::{Document, DomRect, HtmlElement};

const STOPS: &str = "button:not([disabled]), input, a[href]";

/// Everything visible in `root` that can take the focus.
pub fn stops(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(STOPS) else { return Vec::new() };
    (0..list.length())
        .filter_map(|index| list.get(index)?.dyn_into::<HtmlElement>().ok())
        .filter(|element| element.offset_parent().is_some())
        .collect()
}

/// Focuses the stop marked with `data-first`, or the first one.
pub fn first(stops: &[HtmlElement]) {
    let marked = stops.iter().find(|stop| stop.has_attribute("data-first"));
    if let Some(target) = marked.or(stops.first()) {
        focus(target);
    }
}

pub fn by_key(stops: &[HtmlElement], key: &str) -> bool {
    let found = stops.iter().find(|stop| {
        stop.get_attribute("data-key").as_deref() == Some(key)
            || stop.get_attribute("data-do").as_deref() == Some(key)
    });
    if let Some(element) = found {
        focus(element);
    }
    found.is_some()
}

fn focus(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

pub fn press(document: &Document, stops: &[HtmlElement]) {
    match current(document, stops) {
        Some(element) => element.click(),
        None => first(stops),
    }
}

fn current<'a>(document: &Document, stops: &'a [HtmlElement]) -> Option<&'a HtmlElement> {
    let active: HtmlElement = document.active_element()?.dyn_into().ok()?;
    stops.iter().find(|stop| **stop == active)
}

fn middle(rect: &DomRect) -> (f64, f64) {
    (rect.x() + rect.width() / 2.0, rect.y() + rect.height() / 2.0)
}

/// Goes to the closest button in a direction. Distance across the direction
/// counts more than distance along it, so that rows and columns hold together.
pub fn shift(document: &Document, stops: &[HtmlElement], (x, y): (f64, f64)) {
    let Some(from) = current(document, stops) else {
        first(stops);
        return;
    };
    let start = middle(&from.get_bounding_client_rect());
    let best = stops
        .iter()
        .filter(|stop| *stop != from)
        .filter_map(|stop| {
            let to = middle(&stop.get_bounding_client_rect());
            let (dx, dy) = (to.0 - start.0, to.1 - start.1);
            let along = dx * x + dy * y;
            let across = (dx * y).abs() + (dy * x).abs();
            (along > 4.0).then_some((along + across * 2.4, stop))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b));
    if let Some((_, element)) = best {
        focus(element);
        let view = web_sys::ScrollIntoViewOptions::new();
        view.set_block(web_sys::ScrollLogicalPosition::Nearest);
        view.set_inline(web_sys::ScrollLogicalPosition::Nearest);
        element.scroll_into_view_with_scroll_into_view_options(&view);
    }
}
