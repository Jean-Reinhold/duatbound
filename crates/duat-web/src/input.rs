//! Keyboard, mouse, touch and gamepad, reduced to a direction and a few wishes.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use duat_core::world::Input;
use glam::Vec2;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    Element, EventTarget, Gamepad, GamepadButton, GamepadMappingType, KeyboardEvent, PointerEvent,
};

/// Distance in CSS pixels at which the touch stick is fully pushed.
const STICK_REACH: f32 = 52.0;
const DEAD_ZONE: f32 = 0.24;

/// Seconds until a held direction moves the focus again, and between two more moves.
const FIRST_REPEAT: f32 = 0.42;
const NEXT_REPEAT: f32 = 0.11;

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
    /// A gamepad with letters on its buttons.
    Pad,
    /// A gamepad from Sony. It has a cross and a circle instead of A and B.
    PlayStation,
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

/// What all gamepads say in one frame. The player may hold any of them.
#[derive(Clone, Copy, Debug, Default)]
struct Pad {
    /// One bit for every button that is down, in the order of the standard layout.
    down: u32,
    /// The left stick and the directional buttons.
    lean: Vec2,
    /// The right stick, up and down.
    scroll: f32,
}

impl Pad {
    fn read(gamepad: &Gamepad) -> Self {
        let axes = gamepad.axes();
        let axis = |index| axes.get(index).as_f64().unwrap_or(0.0) as f32;
        let buttons = gamepad.buttons();
        let down = (0..buttons.length().min(u32::BITS))
            .filter(|&index| buttons.get(index).unchecked_into::<GamepadButton>().pressed())
            .fold(0, |down, index| down | 1 << index);
        let held = |button: u32| (down >> button & 1) as f32;
        let cross = Vec2::new(held(15) - held(14), held(13) - held(12));
        let stick = Vec2::new(axis(0), axis(1));
        // Without the standard layout, this axis can be a trigger. That one rests at its end.
        let scroll = if is_standard(gamepad) { axis(3) } else { 0.0 };
        Self {
            down,
            lean: cross + if stick.length() > DEAD_ZONE { stick } else { Vec2::ZERO },
            scroll: if scroll.abs() > DEAD_ZONE { scroll } else { 0.0 },
        }
    }

    fn is_used(self) -> bool {
        self.down != 0 || self.lean != Vec2::ZERO || self.scroll != 0.0
    }

    fn with(self, other: Self) -> Self {
        let longer = other.lean.length_squared() > self.lean.length_squared();
        Self {
            down: self.down | other.down,
            lean: if longer { other.lean } else { self.lean },
            scroll: if self.scroll == 0.0 { other.scroll } else { self.scroll },
        }
    }

    /// Where the gamepad moves the focus. A stick that trembles at the edge, or
    /// between two directions, stays with the `last` one.
    fn push(self, last: Option<Wish>) -> Option<Wish> {
        let Vec2 { x, y } = self.lean;
        let edge = if last.is_some() { 0.4 } else { 0.6 };
        if self.lean.length() < edge {
            None
        } else if x.abs() > y.abs() * 1.3 {
            Some(if x > 0.0 { Wish::Right } else { Wish::Left })
        } else if y.abs() > x.abs() * 1.3 {
            Some(if y > 0.0 { Wish::Down } else { Wish::Up })
        } else {
            last
        }
    }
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
    pad: Pad,
    /// Where the gamepad moves the focus, and the seconds until it does so again.
    push: Option<Wish>,
    repeat: f32,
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
        Self { state, pad: Pad::default(), push: None, repeat: 0.0 }
    }

    /// Reads the gamepads. They have no events for buttons. Call once a frame.
    /// Returns true if the player pressed a button.
    pub fn poll(&mut self, navigator: &web_sys::Navigator, dt: f32) -> bool {
        let mut pad = Pad::default();
        let mut used = None;
        for gamepad in gamepads(navigator) {
            let now = Pad::read(&gamepad);
            pad = pad.with(now);
            if now.is_used() {
                used = Some(gamepad);
            }
        }
        let pressed = pad.down & !self.pad.down;
        let push = pad.push(self.push);
        let mut state = self.state.borrow_mut();
        self.repeat -= dt;
        if push != self.push || self.repeat <= 0.0 {
            self.repeat = if push == self.push { NEXT_REPEAT } else { FIRST_REPEAT };
            state.wishes.extend(push);
        }
        (self.pad, self.push) = (pad, push);
        if let Some(gamepad) = used.filter(|_| pressed != 0 || push.is_some()) {
            let sony = is_playstation(&gamepad.id());
            state.device = if sony { Device::PlayStation } else { Device::Pad };
        }
        for button in (0..u32::BITS).filter(|button| pressed >> button & 1 == 1) {
            match button {
                // Cross, or A.
                0 => {
                    state.dash = true;
                    state.wishes.push(Wish::Confirm);
                }
                // Circle, or B.
                1 => state.wishes.push(Wish::Back),
                // R1 and R2.
                5 | 7 => state.dash = true,
                // Create and Options, or View and Menu.
                8 | 9 => state.wishes.push(Wish::Pause),
                _ => {}
            }
        }
        pressed != 0
    }

    pub fn wishes(&self) -> Vec<Wish> {
        std::mem::take(&mut self.state.borrow_mut().wishes)
    }

    /// Input for the next step. `player` is where the mummy stands on the page.
    pub fn read(&self, player: Vec2) -> Input {
        let mut state = self.state.borrow_mut();
        let mut steer = self.pad.lean;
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
        let steer = steer.normalize_or_zero() * steer.length().min(1.0);
        Input { steer, dash: std::mem::take(&mut state.dash) }
    }

    /// How far the right stick of a gamepad leans down, from minus one to one.
    pub fn scroll(&self) -> f32 {
        self.pad.scroll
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

/// The gamepads that are connected. Some keyboards and mice claim to be one too.
/// The browser does not know their layout, so a real gamepad goes before them.
fn gamepads(navigator: &web_sys::Navigator) -> Vec<Gamepad> {
    let Ok(all) = navigator.get_gamepads() else { return Vec::new() };
    let mut pads: Vec<Gamepad> = all
        .iter()
        .filter_map(|pad| pad.dyn_into::<Gamepad>().ok())
        .filter(Gamepad::connected)
        .collect();
    if pads.iter().any(is_standard) {
        pads.retain(is_standard);
    }
    pads
}

fn is_standard(gamepad: &Gamepad) -> bool {
    gamepad.mapping() == GamepadMappingType::Standard
}

/// Chrome and Firefox name the maker by its number, Safari names the gamepad.
fn is_playstation(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    ["054c", "54c-", "dualsense", "dualshock", "playstation"].iter().any(|sign| id.contains(sign))
}
