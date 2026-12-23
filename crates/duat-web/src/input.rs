//! Keyboard, mouse, touch and gamepad, reduced to a direction and a few wishes.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use duat_core::world::Input;
use glam::Vec2;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, EventTarget, Gamepad, KeyboardEvent, PointerEvent};

/// Distance in CSS pixels at which the touch stick is fully pushed.
const STICK_REACH: f32 = 52.0;
const DEAD_ZONE: f32 = 0.24;

/// A wish that the interface handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    /// Card number, counted from zero.
    Pick(u32),
    Back,
    Pause,
    Mute,
    Fullscreen,
}

/// What the player last used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    Keys,
    Pad,
    #[default]
    Mouse,
    Touch,
}

/// The thumb that walks. Positions are in CSS pixels.
#[derive(Clone, Copy, Debug)]
pub struct Stick {
    pointer: i32,
    pub origin: Vec2,
    pub at: Vec2,
}

#[derive(Default)]
struct State {
    keys: HashSet<String>,
    wishes: Vec<Wish>,
    dash: bool,
    stick: Option<Stick>,
    /// Mouse position while its button is down.
    mouse: Option<Vec2>,
    device: Device,
}

pub struct Controls {
    state: Rc<RefCell<State>>,
    /// Gamepad buttons that were down in the last frame.
    pad_down: [bool; 17],
    pad_lean: Option<Wish>,
}

/// Registers a listener for the lifetime of the page.
pub fn listen<E: JsCast + 'static>(
    target: &EventTarget,
    name: &str,
    passive: bool,
    mut handler: impl FnMut(E) + 'static,
) {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        handler(event.unchecked_into());
    });
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        name,
        closure.as_ref().unchecked_ref(),
        &options,
    );
    closure.forget();
}

impl Controls {
    pub fn new(window: &web_sys::Window, canvas: &Element) -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        listen_to_keys(window, &state);
        listen_to_pointers(window, canvas, &state);
        Self { state, pad_down: [false; 17], pad_lean: None }
    }

    /// Reads the gamepads. They have no events for buttons. Call once a frame.
    pub fn poll(&mut self, navigator: &web_sys::Navigator) {
        let Some(pad) = first_pad(navigator) else { return };
        let mut state = self.state.borrow_mut();
        let buttons = pad.buttons();
        for index in 0..self.pad_down.len() {
            let down = buttons
                .get(index as u32)
                .dyn_into::<web_sys::GamepadButton>()
                .is_ok_and(|button| button.pressed());
            if down && !self.pad_down[index] {
                state.device = Device::Pad;
                match index {
                    0 => {
                        state.dash = true;
                        state.wishes.push(Wish::Confirm);
                    }
                    1 => state.wishes.push(Wish::Back),
                    5 | 7 => state.dash = true,
                    8 | 9 => state.wishes.push(Wish::Pause),
                    12 => state.wishes.push(Wish::Up),
                    13 => state.wishes.push(Wish::Down),
                    14 => state.wishes.push(Wish::Left),
                    15 => state.wishes.push(Wish::Right),
                    _ => {}
                }
            }
            self.pad_down[index] = down;
        }
        // One push of the stick moves the focus once.
        let lean = match lean_of(&pad) {
            lean if lean.length() < 0.6 => None,
            lean if lean.x.abs() > lean.y.abs() => {
                Some(if lean.x > 0.0 { Wish::Right } else { Wish::Left })
            }
            lean => Some(if lean.y > 0.0 { Wish::Down } else { Wish::Up }),
        };
        if lean != self.pad_lean {
            if lean.is_some() {
                state.device = Device::Pad;
            }
            state.wishes.extend(lean);
            self.pad_lean = lean;
        }
    }

    pub fn wishes(&self) -> Vec<Wish> {
        std::mem::take(&mut self.state.borrow_mut().wishes)
    }

    /// Input for the next step. `player` is where the mummy stands on the page.
    pub fn read(&self, navigator: &web_sys::Navigator, player: Vec2) -> Input {
        let mut state = self.state.borrow_mut();
        let mut steer = Vec2::ZERO;
        for (codes, dir) in [
            (["KeyW", "ArrowUp"], Vec2::NEG_Y),
            (["KeyS", "ArrowDown"], Vec2::Y),
            (["KeyA", "ArrowLeft"], Vec2::NEG_X),
            (["KeyD", "ArrowRight"], Vec2::X),
        ] {
            if codes.iter().any(|&code| state.keys.contains(code)) {
                steer += dir;
            }
        }
        if let Some(stick) = state.stick {
            steer += (stick.at - stick.origin) / STICK_REACH;
        }
        if let Some(mouse) = state.mouse {
            let to = mouse - player;
            steer += if to.length() > 14.0 { to.normalize() } else { Vec2::ZERO };
        }
        if let Some(pad) = first_pad(navigator) {
            let lean = lean_of(&pad);
            let cross = Vec2::new(
                f32::from(u8::from(self.pad_down[15])) - f32::from(u8::from(self.pad_down[14])),
                f32::from(u8::from(self.pad_down[13])) - f32::from(u8::from(self.pad_down[12])),
            );
            steer += cross + if lean.length() > DEAD_ZONE { lean } else { Vec2::ZERO };
        }
        let steer = steer.normalize_or_zero() * steer.length().min(1.0);
        Input { steer, dash: std::mem::take(&mut state.dash) }
    }

    /// Asks for a dash, from the button on the touch screen.
    pub fn ask_dash(&self) {
        self.state.borrow_mut().dash = true;
    }

    pub fn stick(&self) -> Option<Stick> {
        self.state.borrow().stick
    }

    pub fn device(&self) -> Device {
        self.state.borrow().device
    }

    /// Forgets everything that is held down, for example when a menu opens.
    pub fn release(&self) {
        let mut state = self.state.borrow_mut();
        state.keys.clear();
        state.stick = None;
        state.mouse = None;
        state.dash = false;
    }
}

fn listen_to_keys(window: &web_sys::Window, state: &Rc<RefCell<State>>) {
    let held = Rc::clone(state);
    listen::<KeyboardEvent>(window, "keydown", false, move |event| {
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        let code = event.code();
        let mut state = held.borrow_mut();
        state.device = Device::Keys;
        let wish = match code.as_str() {
            "ArrowUp" | "KeyW" => Some(Wish::Up),
            "ArrowDown" | "KeyS" => Some(Wish::Down),
            "ArrowLeft" | "KeyA" => Some(Wish::Left),
            "ArrowRight" | "KeyD" => Some(Wish::Right),
            "Escape" => Some(Wish::Back),
            "KeyP" => Some(Wish::Pause),
            "KeyM" => Some(Wish::Mute),
            "KeyF" => Some(Wish::Fullscreen),
            _ => code
                .strip_prefix("Digit")
                .and_then(|digit| digit.parse::<u32>().ok())
                .and_then(|digit| digit.checked_sub(1))
                .map(Wish::Pick),
        };
        // A slider moves itself with the arrow keys.
        let on_slider = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
            .is_some_and(|input| input.type_() == "range");
        let arrow = matches!(wish, Some(Wish::Up | Wish::Down | Wish::Left | Wish::Right));
        if arrow && on_slider && matches!(wish, Some(Wish::Left | Wish::Right)) {
            return;
        }
        if arrow {
            // The page must not scroll.
            event.prevent_default();
        }
        let repeats = event.repeat();
        if let Some(wish) = wish
            && (arrow || !repeats)
        {
            state.wishes.push(wish);
        }
        if !repeats && matches!(code.as_str(), "Space" | "ShiftLeft" | "ShiftRight") {
            state.dash = true;
        }
        state.keys.insert(code);
    });
    let held = Rc::clone(state);
    listen::<KeyboardEvent>(window, "keyup", true, move |event| {
        held.borrow_mut().keys.remove(&event.code());
    });
    let held = Rc::clone(state);
    listen::<web_sys::Event>(window, "blur", true, move |_| {
        let mut state = held.borrow_mut();
        state.keys.clear();
        state.stick = None;
        state.mouse = None;
    });
}

fn device_of(event: &PointerEvent) -> Device {
    if event.pointer_type() == "mouse" { Device::Mouse } else { Device::Touch }
}

fn listen_to_pointers(window: &web_sys::Window, canvas: &Element, state: &Rc<RefCell<State>>) {
    let place = |event: &PointerEvent| Vec2::new(event.client_x() as f32, event.client_y() as f32);
    let held = Rc::clone(state);
    listen::<PointerEvent>(canvas, "pointerdown", false, move |event| {
        event.prevent_default();
        let mut state = held.borrow_mut();
        let at = place(&event);
        state.device = device_of(&event);
        if state.device == Device::Mouse {
            state.mouse = Some(at);
        } else if state.stick.is_none() {
            state.stick = Some(Stick { pointer: event.pointer_id(), origin: at, at });
        } else {
            // A second finger anywhere is a dash.
            state.dash = true;
        }
    });
    let held = Rc::clone(state);
    listen::<PointerEvent>(window, "pointerdown", true, move |event| {
        held.borrow_mut().device = device_of(&event);
    });
    let held = Rc::clone(state);
    listen::<PointerEvent>(window, "pointermove", true, move |event| {
        let mut state = held.borrow_mut();
        // Browsers send empty moves when the page changes under the pointer.
        if event.movement_x() != 0 || event.movement_y() != 0 {
            state.device = device_of(&event);
        }
        let at = place(&event);
        if let Some(mouse) = &mut state.mouse
            && event.pointer_type() == "mouse"
        {
            *mouse = at;
        }
        if let Some(stick) = &mut state.stick
            && stick.pointer == event.pointer_id()
        {
            stick.at = at;
            // The base follows a thumb that slides away.
            let away = stick.at - stick.origin;
            if away.length() > STICK_REACH {
                stick.origin = stick.at - away.normalize() * STICK_REACH;
            }
        }
    });
    for name in ["pointerup", "pointercancel"] {
        let held = Rc::clone(state);
        listen::<PointerEvent>(window, name, true, move |event| {
            let mut state = held.borrow_mut();
            if event.pointer_type() == "mouse" {
                state.mouse = None;
            }
            if state.stick.is_some_and(|stick| stick.pointer == event.pointer_id()) {
                state.stick = None;
            }
        });
    }
}

fn first_pad(navigator: &web_sys::Navigator) -> Option<Gamepad> {
    let pads = navigator.get_gamepads().ok()?;
    pads.iter().find_map(|pad| pad.dyn_into::<Gamepad>().ok().filter(Gamepad::connected))
}

fn lean_of(pad: &Gamepad) -> Vec2 {
    let axis = |index| pad.axes().get(index).as_f64().unwrap_or(0.0) as f32;
    Vec2::new(axis(0), axis(1))
}
