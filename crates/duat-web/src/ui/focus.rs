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

/// From where to where something reaches on one axis.
type Reach = (f64, f64);

/// The reach on both axes. A slider counts with its label, as one row.
fn place_of(stop: &HtmlElement) -> (Reach, Reach) {
    let row = stop.closest("label").ok().flatten();
    let rect =
        row.map_or_else(|| stop.get_bounding_client_rect(), |row| row.get_bounding_client_rect());
    ((rect.left(), rect.right()), (rect.top(), rect.bottom()))
}

/// Free space between two things on an axis. Things side by side have none.
fn gap(a: Reach, b: Reach) -> f64 {
    (a.0.max(b.0) - a.1.min(b.1)).max(0.0)
}

fn middle(reach: Reach) -> f64 {
    f64::midpoint(reach.0, reach.1)
}

/// Goes to the closest button in a direction. Space across the direction counts
/// more than space along it, so that rows and columns hold together.
///
/// Returns false when the page has to move instead: there is no button on that
/// side, or the focused one has left the `view` on that side.
pub fn shift(
    document: &Document,
    stops: &[HtmlElement],
    (x, y): (f64, f64),
    view: &DomRect,
) -> bool {
    let Some(from) = current(document, stops) else {
        first(stops);
        return true;
    };
    let start = place_of(from);
    let (top, bottom) = start.1;
    if (y < 0.0 && bottom < view.top()) || (y > 0.0 && top > view.bottom()) {
        return false;
    }
    let best = stops
        .iter()
        .filter(|stop| *stop != from)
        .filter_map(|stop| {
            let to = place_of(stop);
            let (dx, dy) = (middle(to.0) - middle(start.0), middle(to.1) - middle(start.1));
            let (wide, high) = (gap(start.0, to.0), gap(start.1, to.1));
            let (along, across) = if x == 0.0 { (high, wide) } else { (wide, high) };
            // Of several things at the same distance, the one straight ahead.
            let cost = along + across * 2.4 + (dx.abs() + dy.abs()) * 0.2;
            (dx * x + dy * y > 4.0).then_some((cost, stop))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b));
    let Some((_, element)) = best else { return false };
    focus(element);
    let place = web_sys::ScrollIntoViewOptions::new();
    place.set_block(web_sys::ScrollLogicalPosition::Nearest);
    place.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&place);
    true
}
