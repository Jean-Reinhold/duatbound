//! The loop that ties simulation, picture, sound and pages together.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use duat_audio::Sfx;
use duat_core::run::{Action, Stage, Verdict};
use duat_core::world::{DT, Event, Phase};
use glam::Vec2;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlCanvasElement, Window};

use crate::audio::{Place, Speaker};
use crate::awake::Awake;
use crate::flow::{Flow, News};
use crate::input::{Controls, Device, Wish, listen};
use crate::render::{Renderer, Scene, View};
use crate::save::{PROGRESS, Settings, Vault};
use crate::ui::{self, Command, Page, Reading, Slider, Switch, Ui};

/// Longest time that one frame may simulate. A slow device then runs slower
/// instead of falling behind for ever.
const MOST_SECONDS: f32 = 0.1;

/// Seconds that a line of advice stays on screen.
const ADVICE_SECONDS: f32 = 6.5;

/// Pixels in a second that a fully pushed right stick scrolls a page.
const SCROLL_SPEED: f32 = 1300.0;

/// Pixels that the picture may have before it is scaled down.
const MOST_PIXELS: f32 = 2560.0 * 1440.0;

struct App {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    renderer: Option<Renderer>,
    controls: Controls,
    ui: Ui,
    speaker: Option<Speaker>,
    awake: Awake,
    settings: Settings,
    flow: Flow,
    scene: Option<Scene>,
    view: View,
    /// The arena behind a page is drawn, and nothing in it moves.
    still: bool,
    last: f64,
    /// Time that the simulation still has to catch up with.
    owed: f32,
    /// Slow motion: its factor and the seconds it lasts.
    slow: (f32, f32),
    pace: Pace,
    /// The browser was asked to protect the storage.
    protected: bool,
    /// Advice that waits for its turn.
    advice: VecDeque<&'static str>,
    /// Seconds left for the advice on screen.
    advising: f32,
}

/// Lowers the resolution when frames take too long.
struct Pace {
    mean: f32,
    quality: f32,
    wait: f32,
}

impl Pace {
    /// Returns true when the quality changed.
    fn note(&mut self, dt: f32) -> bool {
        self.mean += (dt - self.mean) * 0.04;
        self.wait -= dt;
        if self.wait > 0.0 {
            return false;
        }
        if self.mean > 1.0 / 42.0 && self.quality > 0.5 {
            self.quality = (self.quality * 0.82).max(0.5);
            self.wait = 2.5;
            return true;
        }
        false
    }
}

pub fn start() -> Result<(), String> {
    let window = web_sys::window().ok_or("There is no window.")?;
    let document = window.document().ok_or("There is no page.")?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("game")
        .and_then(|element| element.dyn_into().ok())
        .ok_or("The page has no canvas.")?;
    let renderer = Renderer::new(canvas.clone())?;
    let vault = Vault::new(&window);
    let calm = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let settings = vault.settings().unwrap_or_else(|| Settings {
        shake: if calm { 0.0 } else { 1.0 },
        calm,
        ..Settings::default()
    });
    let mut app = App {
        controls: Controls::new(&window, &canvas),
        ui: Ui::new(&document)?,
        speaker: None,
        awake: Awake::default(),
        view: View::new(16.0, 9.0),
        still: false,
        window,
        document,
        canvas,
        renderer: Some(renderer),
        settings,
        flow: Flow::new(vault),
        scene: None,
        last: 0.0,
        owed: 0.0,
        slow: (1.0, 0.0),
        pace: Pace { mean: 1.0 / 60.0, quality: 1.0, wait: 4.0 },
        protected: false,
        advice: VecDeque::new(),
        advising: 0.0,
    };
    app.set_density();
    app.ui.set_rider(app.flow.choice.hero);
    app.refresh(true);
    uncover(&app.document);

    let app = Rc::new(RefCell::new(app));
    watch_page(&app);
    run_frames(app);
    Ok(())
}

/// Removes the loading page once the fonts are there, so that no text jumps.
fn uncover(document: &Document) {
    let Some(loading) = document.get_element_by_id("loading") else { return };
    let done = Closure::once_into_js(move |_: JsValue| loading.remove());
    if let Ok(ready) = document.fonts().ready() {
        let _ = js_sys::Reflect::get(&ready, &"then".into())
            .ok()
            .and_then(|then| then.dyn_into::<js_sys::Function>().ok())
            .and_then(|then| then.call2(&ready, &done, &done).ok());
    }
}

/// Reacts to a hidden page, a lost graphics context and the first touch.
fn watch_page(app: &Rc<RefCell<App>>) {
    let (window, document, canvas) = {
        let app = app.borrow();
        (app.window.clone(), app.document.clone(), app.canvas.clone())
    };
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&document, "visibilitychange", true, move |_| {
        let mut app = held.borrow_mut();
        if app.document.hidden() {
            app.pause();
            app.speaker.iter().for_each(Speaker::sleep);
        } else {
            app.speaker.iter().for_each(Speaker::wake);
        }
    });
    // Only the other tabs of the game get this event.
    let held = Rc::clone(app);
    listen::<web_sys::StorageEvent>(&window, "storage", true, move |event| {
        let mut app = held.borrow_mut();
        if event.key().is_none_or(|key| key == PROGRESS) {
            app.flow.progress = app.flow.vault.progress();
        }
        if app.flow.run.is_none() {
            app.refresh(false);
        }
    });
    for name in ["pointerdown", "keydown", "touchend"] {
        let held = Rc::clone(app);
        listen::<web_sys::Event>(&window, name, true, move |_| held.borrow_mut().wake_speaker());
    }
    // An empty battery must not cost a run.
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&window, "gamepaddisconnected", true, move |_| {
        let mut app = held.borrow_mut();
        if matches!(app.controls.device(), Device::Pad | Device::PlayStation) {
            app.pause();
        }
    });
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&window, "resize", true, move |_| held.borrow_mut().set_density());
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&document, "fullscreenchange", true, move |_| {
        let mut app = held.borrow_mut();
        if app.flow.page() == Some(Page::Settings) {
            app.refresh(false);
        }
    });
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&canvas, "webglcontextlost", false, move |event| {
        // Without this the browser never gives the context back.
        event.prevent_default();
        let mut app = held.borrow_mut();
        app.renderer = None;
        app.pause();
    });
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&canvas, "webglcontextrestored", true, move |_| {
        let mut app = held.borrow_mut();
        app.renderer = Renderer::new(app.canvas.clone()).ok();
        app.set_density();
    });
    listen::<web_sys::Event>(&canvas, "contextmenu", false, |event| event.prevent_default());
}

/// The closure of the next frame. It holds itself, so it lives as long as the page.
type FrameLoop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn run_frames(app: Rc<RefCell<App>>) {
    let next: FrameLoop = Rc::new(RefCell::new(None));
    let handle = Rc::clone(&next);
    let window = app.borrow().window.clone();
    let request = move |next: &FrameLoop| {
        if let Some(closure) = next.borrow().as_ref() {
            let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
        }
    };
    let ask = request.clone();
    *next.borrow_mut() = Some(Closure::new(move |now: f64| {
        app.borrow_mut().frame(now);
        ask(&handle);
    }));
    request(&next);
}

impl App {
    fn frame(&mut self, now: f64) {
        let dt = if self.last > 0.0 { ((now - self.last) / 1000.0) as f32 } else { 0.0 };
        self.last = now;
        let dt = dt.clamp(0.0, MOST_SECONDS);

        let navigator = self.window.navigator();
        if self.controls.poll(&navigator, dt) {
            self.wake_speaker();
        }
        self.ui.set_device(self.controls.device());
        for wish in self.controls.wishes() {
            self.grant(wish);
        }
        for command in self.ui.commands() {
            self.obey(command);
        }
        let scroll = self.controls.scroll();
        if scroll != 0.0 {
            self.ui.scroll(f64::from(scroll * SCROLL_SPEED * dt));
        }
        if self.flow.is_fighting() {
            self.advance(dt);
            if self.pace.note(dt) {
                self.set_density();
            }
        }
        self.awake.set(&navigator, self.flow.is_fighting());
        self.ui.place();
        self.draw(dt);
        if let Some(speaker) = &mut self.speaker {
            // A failed sound must not stop the game.
            let _ = speaker.work();
        }
    }

    // Simulation

    fn advance(&mut self, dt: f32) {
        self.advising -= dt;
        if self.advising <= 0.0 {
            let next = self.advice.pop_front();
            self.advising = if next.is_some() { ADVICE_SECONDS } else { 0.0 };
            self.ui.hud.hint(next.unwrap_or(""));
        }
        let (factor, left) = self.slow;
        self.slow.1 = left - dt;
        let factor = if left > 0.0 { factor } else { 1.0 };
        self.owed += dt * factor;
        while self.owed >= DT {
            self.owed -= DT;
            self.tick();
            if !self.flow.is_fighting() {
                self.owed = 0.0;
                return;
            }
        }
    }

    fn tick(&mut self) {
        let Some(world) = self.flow.world() else { return };
        let (wide, high) = (self.canvas.client_width(), self.canvas.client_height());
        let page = Vec2::new(wide as f32, high as f32);
        let player =
            (world.player.pos - self.view.center) / self.view.half * page / 2.0 + page / 2.0;
        let before = world.seconds_left();
        let news = self.flow.tick(self.controls.read(player));
        self.tell(news);
        self.advice.extend(self.flow.advise());
        let Some(world) = self.flow.world() else { return };
        let taste = self.settings.taste();
        if let Some(scene) = &mut self.scene {
            scene.absorb(world, &taste);
        }
        for event in &world.events {
            match event {
                Event::Hurt { .. } => self.slow = (0.12, 0.05),
                Event::Risen => self.slow = (0.3, 0.5),
                Event::BossFalls { .. } => self.slow = (0.25, 0.9),
                Event::Fell => self.slow = (0.3, 1.1),
                Event::BossComes(kind) => {
                    self.ui.hud.announce_boss(*kind);
                    if let Some(speaker) = &mut self.speaker {
                        speaker.go(Place::Boss);
                    }
                }
                _ => {}
            }
        }
        if let Some(speaker) = &mut self.speaker {
            speaker.absorb(world);
            let left = world.seconds_left();
            let fighting = matches!(world.phase, Phase::Fight);
            if fighting && left < 5.0 && left > 0.0 && left.ceil() < before.ceil() {
                speaker.play(Sfx::LastSeconds);
            }
        }
    }

    fn quiet_advice(&mut self) {
        self.advice.clear();
        self.advising = 0.0;
        self.ui.hud.hint("");
    }

    // Wishes and commands

    fn grant(&mut self, wish: Wish) {
        let fighting = self.flow.is_fighting();
        match wish {
            Wish::Mute => self.obey(Command::Flip(Switch::Muted)),
            Wish::Fullscreen => self.obey(Command::Fullscreen),
            Wish::Pause | Wish::Back => self.obey(self.flow.way_out()),
            Wish::Pick(number) if !fighting => self.ui.pick(number),
            _ if !fighting => self.ui.navigate(wish),
            _ => {}
        }
    }

    /// Something else than the player stops the hour.
    fn pause(&mut self) {
        let news = self.flow.pause();
        self.tell(news);
    }

    fn sound(&mut self, sound: Sfx) {
        if let Some(speaker) = &mut self.speaker {
            speaker.play(sound);
        }
    }

    fn obey(&mut self, command: Command) {
        match command {
            Command::Touched => return self.sound(Sfx::UiMove),
            Command::Dash => return self.controls.ask_dash(),
            Command::Slide(slider, value) => return self.slide(slider, value),
            _ => {}
        }
        let rider = self.flow.choice.hero;
        let seed = (js_sys::Math::random() * 9e15) as u64;
        let news = self.flow.obey(command, seed);
        self.sound(match (news, command) {
            (News::Refused(_), _) => Sfx::UiRefuse,
            (_, Command::Act(action)) => sound_of(action),
            _ => Sfx::UiPick,
        });
        match command {
            Command::Flip(switch) => self.flip(switch),
            Command::Fullscreen => self.toggle_fullscreen(),
            _ if rider != self.flow.choice.hero => self.ui.set_rider(self.flow.choice.hero),
            _ => {}
        }
        self.tell(news);
    }

    /// Turns what changed into picture and sound.
    fn tell(&mut self, news: News) {
        match news {
            News::Nothing => return,
            News::Refused(refusal) => return self.ui.toast(refusal.text()),
            News::Hour => self.open_arena(),
            News::Stage => self.announce_stage(),
            News::Changed | News::Page | News::Closed(_) => {}
        }
        if self.flow.run.is_none() {
            self.scene = None;
        }
        if !self.flow.in_hour() {
            self.quiet_advice();
        }
        if !self.flow.is_fighting() {
            self.controls.release();
        }
        for hero in self.flow.take_woken() {
            self.ui.toast(&format!("New mummy unlocked: {}", hero.def().name));
        }
        let place = self.place();
        if let Some(speaker) = &mut self.speaker {
            speaker.go(place);
        }
        self.refresh(news != News::Changed);
        if let News::Closed(page) = news {
            // The focus returns to the button that opened the page.
            self.ui.point_at(Command::Open(page));
        }
    }

    fn open_arena(&mut self) {
        self.owed = 0.0;
        self.slow = (1.0, 0.0);
        self.controls.release();
        let Some(run) = &self.flow.run else { return };
        let Some(world) = &run.world else { return };
        self.scene = Some(Scene::new(world));
        self.ui.hud.announce(world, run.ammit_hunts());
        self.sound(Sfx::HourStarts);
    }

    fn announce_stage(&mut self) {
        if !self.protected {
            self.protected = true;
            Vault::protect(&self.window.navigator());
        }
        let Some(run) = &self.flow.run else { return };
        let sound = match &run.stage {
            Stage::LevelUp { .. } => Sfx::LevelUp,
            Stage::Chest(_) => Sfx::Chest,
            Stage::Judgement(Verdict::Justified(_)) => Sfx::Justified,
            Stage::Judgement(Verdict::Guilty) => Sfx::Guilty,
            Stage::Over(true) if !run.is_practice() => Sfx::Dawn,
            Stage::Hour | Stage::Market(_) | Stage::Over(_) => return,
        };
        self.sound(sound);
    }

    /// Where the music is.
    fn place(&self) -> Place {
        let Some(run) = &self.flow.run else { return Place::Menu };
        match (&run.stage, &run.world) {
            (Stage::Hour, Some(world)) if self.flow.is_fighting() => {
                if world.is_boss_time() || run.ammit_hunts() { Place::Boss } else { Place::Combat }
            }
            (Stage::Hour, _) => Place::Menu,
            (Stage::Over(_), _) if !run.is_practice() => Place::Silence,
            _ => Place::Market,
        }
    }

    fn slide(&mut self, slider: Slider, value: f32) {
        match slider {
            Slider::Music => self.settings.music = value,
            Slider::Effects => self.settings.effects = value,
        }
        self.keep_settings();
        if slider == Slider::Effects {
            self.sound(Sfx::Gold);
        }
    }

    fn flip(&mut self, switch: Switch) {
        let settings = &mut self.settings;
        match switch {
            Switch::Muted => settings.muted = !settings.muted,
            Switch::Numbers => settings.numbers = !settings.numbers,
            Switch::Calm => settings.calm = !settings.calm,
            Switch::Shake => settings.shake = if settings.shake > 0.0 { 0.0 } else { 1.0 },
        }
        self.keep_settings();
        if self.flow.page() == Some(Page::Settings) {
            self.refresh(false);
        } else if switch == Switch::Muted {
            let text = if self.settings.muted { "Sound off." } else { "Sound on." };
            self.ui.toast(text);
        }
    }

    fn keep_settings(&self) {
        self.flow.vault.keep_settings(&self.settings);
        if let Some(speaker) = &self.speaker {
            speaker.tune(&self.settings);
        }
    }

    fn toggle_fullscreen(&self) {
        if self.document.fullscreen_element().is_some() {
            self.document.exit_fullscreen();
        } else if let Some(root) = self.document.document_element() {
            // Phones can refuse. The game works without it.
            let _ = root.request_fullscreen();
        }
    }

    // Sound and picture

    fn wake_speaker(&mut self) {
        if let Some(speaker) = &self.speaker {
            speaker.wake();
            return;
        }
        if let Ok(mut speaker) = Speaker::new() {
            speaker.tune(&self.settings);
            speaker.wake();
            speaker.go(self.place());
            self.speaker = Some(speaker);
        }
    }

    fn set_density(&mut self) {
        self.still = false;
        let ratio = (self.window.device_pixel_ratio() as f32).clamp(1.0, 2.0);
        let page = self.canvas.client_width() as f32 * self.canvas.client_height() as f32;
        let most = (MOST_PIXELS / page.max(1.0)).sqrt();
        if let Some(renderer) = &mut self.renderer {
            renderer.set_density(ratio.min(most.max(0.5)) * self.pace.quality);
        }
    }

    fn draw(&mut self, dt: f32) {
        let (Some(run), Some(scene)) = (&self.flow.run, &mut self.scene) else { return };
        let Some(world) = &run.world else { return };
        let frozen = !self.flow.is_fighting();
        // The glass above blurs the arena again after every new picture.
        if frozen && self.still {
            return;
        }
        self.still = frozen;
        let dt = if frozen { 0.0 } else { dt };
        if let Some(renderer) = &mut self.renderer
            && let Ok(mut view) = renderer.fit()
        {
            let blend = self.owed / DT;
            let taste = self.settings.taste();
            let mood = scene.draw(world, blend, dt, &mut view, &mut renderer.layers, &taste);
            renderer.draw(&view, &mood, scene.time());
            self.view = view;
        }
        let (stick, device) = (self.controls.stick(), self.controls.device());
        self.ui.hud.update(Reading { run, world, stick, device });
    }

    /// Shows the page that fits the state. `fresh` moves the focus to its start.
    fn refresh(&mut self, fresh: bool) {
        self.ui.hud.show(self.flow.in_hour());
        self.ui.set_scene(match &self.flow.run {
            Some(_) if self.flow.in_hour() => "arena",
            Some(_) => "between",
            None => "title",
        });
        let on = self.document.fullscreen_element().is_some();
        let full_screen = self.document.fullscreen_enabled().then_some(on);
        let content = ui::content(&self.flow, &self.settings, full_screen);
        let (points, step) = self.flow.points();
        self.ui.show(content, fresh, points, step);
    }
}

const fn sound_of(action: Action) -> Sfx {
    match action {
        Action::Buy(_) | Action::Sell(_) | Action::SellRelic => Sfx::UiBuy,
        Action::RerollLevelUp | Action::RerollWares => Sfx::UiReroll,
        Action::Lock(_) => Sfx::UiLock,
        Action::Upgrade(_) => Sfx::Upgrade,
        _ => Sfx::UiPick,
    }
}
