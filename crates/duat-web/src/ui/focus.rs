//! Moves the focus between buttons in the direction of a key or a stick.

use wasm_bindgen::JsCast;
use web_sys::{Document, DomRect, Element, HtmlElement};

const STOPS: &str = "button:not([disabled]), input, a[href]";

fn stops(page: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = page.query_selector_all(STOPS) else { return Vec::new() };
    (0..list.length())
        .filter_map(|index| list.get(index)?.dyn_into::<HtmlElement>().ok())
        .filter(|element| element.offset_parent().is_some())
        .collect()
}

/// Focuses the button marked with `autofocus`, or the first one.
pub fn first(page: &HtmlElement) {
    let marked = page.query_selector("[data-first]").ok().flatten();
    let target = marked
        .and_then(|element| element.dyn_into::<HtmlElement>().ok())
        .or_else(|| stops(page).into_iter().next());
    if let Some(target) = target {
        focus(&target);
    }
}

pub fn by_key(page: &HtmlElement, key: &str) -> bool {
    let found = stops(page).into_iter().find(|element| {
        element.get_attribute("data-key").as_deref() == Some(key)
            || element.get_attribute("data-do").as_deref() == Some(key)
    });
    if let Some(element) = &found {
        focus(element);
    }
    found.is_some()
}

fn focus(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

pub fn press(document: &Document, page: &HtmlElement) {
    match current(document, page) {
        Some(element) => element.click(),
        None => first(page),
    }
}

fn current(document: &Document, page: &HtmlElement) -> Option<HtmlElement> {
    let active: Element = document.active_element()?;
    page.contains(Some(&active)).then(|| active.dyn_into().ok())?
}

fn middle(rect: &DomRect) -> (f64, f64) {
    (rect.x() + rect.width() / 2.0, rect.y() + rect.height() / 2.0)
}

/// Goes to the closest button in a direction. Distance across the direction
/// counts more than distance along it, so that rows and columns hold together.
pub fn shift(document: &Document, page: &HtmlElement, (x, y): (f64, f64)) {
    let Some(from) = current(document, page) else {
        first(page);
        return;
    };
    let start = middle(&from.get_bounding_client_rect());
    let best = stops(page)
        .into_iter()
        .filter(|element| *element != from)
        .filter_map(|element| {
            let rect = element.get_bounding_client_rect();
            let to = middle(&rect);
            let (dx, dy) = (to.0 - start.0, to.1 - start.1);
            let along = dx * x + dy * y;
            let across = (dx * y).abs() + (dy * x).abs();
            (along > 4.0).then_some((along + across * 2.4, element))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b));
    if let Some((_, element)) = best {
        focus(&element);
        let view = web_sys::ScrollIntoViewOptions::new();
        view.set_block(web_sys::ScrollLogicalPosition::Nearest);
        view.set_inline(web_sys::ScrollLogicalPosition::Nearest);
        element.scroll_into_view_with_scroll_into_view_options(&view);
    }
}
