//! One tooltip for the whole page. It shows the `<template>` inside the
//! element that has the pointer or the focus.

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, HtmlTemplateElement};

use super::{closest, element};
use crate::input::listen;

const MARGIN: f64 = 8.0;

/// The interface while the player moves the focus with keys or a gamepad.
const STEERED: &str = "#ui:not([data-device=mouse], [data-device=touch])";

pub fn watch(document: &Document, root: &HtmlElement) -> Result<(), String> {
    let tip = element(document, "tip")?;
    for name in ["pointerover", "focusin"] {
        let tip = tip.clone();
        listen::<web_sys::Event>(root, name, true, move |event| {
            // A click moves the focus too, but only keys and a gamepad steer with it.
            let asked = name == "pointerover" || closest(&event, STEERED).is_some();
            match closest(&event, "[data-tip]").filter(|_| asked) {
                Some(owner) => show(&tip, &owner),
                None => tip.set_hidden(true),
            }
        });
    }
    let hidden = tip.clone();
    listen::<web_sys::Event>(root, "focusout", true, move |_| hidden.set_hidden(true));
    Ok(())
}

pub fn hide(document: &Document) {
    if let Ok(tip) = element(document, "tip") {
        tip.set_hidden(true);
    }
}

fn show(tip: &HtmlElement, owner: &Element) {
    let template = owner.query_selector("template").ok().flatten();
    let Some(template) = template.and_then(|node| node.dyn_into::<HtmlTemplateElement>().ok())
    else {
        return;
    };
    tip.set_inner_html(&template.inner_html());
    tip.set_hidden(false);
    let near = owner.get_bounding_client_rect();
    let size = tip.get_bounding_client_rect();
    let Some(window) = web_sys::window() else { return };
    let page = |value: Result<wasm_bindgen::JsValue, _>| {
        value.ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
    };
    let (wide, high) = (page(window.inner_width()), page(window.inner_height()));
    // Above the owner if there is room, otherwise below it.
    let above = near.top() - size.height() - MARGIN;
    let top = if above >= MARGIN { above } else { near.bottom() + MARGIN };
    let top = top.min(high - size.height() - MARGIN).max(MARGIN);
    let left = near.left() + (near.width() - size.width()) / 2.0;
    let left = left.min(wide - size.width() - MARGIN).max(MARGIN);
    let style = tip.style();
    let _ = style.set_property("left", &format!("{left:.0}px"));
    let _ = style.set_property("top", &format!("{top:.0}px"));
}
