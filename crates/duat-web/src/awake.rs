//! Keeps the screen on during a fight. A phone only counts touches, so with a
//! gamepad it would dim and lock in the middle of an hour.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::Navigator;

#[derive(Default)]
pub struct Awake {
    wanted: Rc<Cell<bool>>,
    /// The lock that the browser granted. It drops it when the page is hidden.
    lock: Rc<RefCell<Option<JsValue>>>,
}

impl Awake {
    /// Call it once a frame. Only a change reaches the browser.
    pub fn set(&self, navigator: &Navigator, on: bool) {
        if self.wanted.replace(on) == on {
            return;
        }
        if on {
            self.ask(navigator);
        } else if let Some(lock) = self.lock.take() {
            release(&lock);
        }
    }

    /// Old browsers have no such lock, and a phone that saves its battery says
    /// no. The game works without it.
    fn ask(&self, navigator: &Navigator) -> Option<()> {
        let locks = js_sys::Reflect::get(navigator, &"wakeLock".into()).ok()?;
        let answer = call(&locks, "request", &["screen".into()])?;
        let (wanted, held) = (Rc::clone(&self.wanted), Rc::clone(&self.lock));
        let granted = Closure::once_into_js(move |lock: JsValue| {
            // The fight can be over before the answer comes.
            if wanted.get() {
                *held.borrow_mut() = Some(lock);
            } else {
                release(&lock);
            }
        });
        let refused = Closure::once_into_js(|_: JsValue| {});
        call(&answer, "then", &[granted, refused])?;
        Some(())
    }
}

fn release(lock: &JsValue) {
    let _ = call(lock, "release", &[]);
}

/// Calls a method that the bindings do not have.
fn call(target: &JsValue, name: &str, arguments: &[JsValue]) -> Option<JsValue> {
    let method = js_sys::Reflect::get(target, &name.into()).ok()?;
    let method: js_sys::Function = method.dyn_into().ok()?;
    method.apply(target, &arguments.iter().collect()).ok()
}
