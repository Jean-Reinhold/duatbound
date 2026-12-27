//! The loop that ties simulation, picture, sound and pages together.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use duat_audio::Sfx;
use duat_core::content::difficulties::difficulty;
use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::progress::Progress;
use duat_core::run::{Action, Run, Stage, Verdict};
use duat_core::world::{DT, Event, Phase, World};
use glam::Vec2;
use maud::Html;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlCanvasElement, Window};

use crate::audio::{Place, Speaker};
use crate::awake::Awake;
use crate::input::{Controls, Device, Wish, listen};
use crate::render::{Renderer, Scene, View};
use crate::save::{PROGRESS, Settings, Vault};
use crate::ui::{
    self, Choice, Command, Ending, Page, Point, Reading, Slider, Switch, Tab, Ui, Wait, points,
};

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
    vault: Vault,
    settings: Settings,
    progress: Progress,
    /// Open pages, the visible one last.
    pages: Vec<Page>,
    choice: Choice,
    run: Option<Run>,
    ending: Ending,
    paused: bool,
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
    /// Point of the ferryman on the current page of the tutorial.
    step: usize,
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
    let progress = vault.progress();
    let first = Choice { hero: HeroId::Ankhu, weapon: WeaponId::Khopesh, difficulty: 0 };
    let choice = vault.choice().unwrap_or(first);
    let mut app = App {
        controls: Controls::new(&window, &canvas),
        ui: Ui::new(&document)?,
        speaker: None,
        awake: Awake::default(),
        run: None,
        choice,
        view: View::new(16.0, 9.0),
        still: false,
        window,
        document,
        canvas,
        renderer: Some(renderer),
        vault,
        settings,
        progress,
        pages: Vec::new(),
        ending: Ending::default(),
        paused: true,
        scene: None,
        last: 0.0,
        owed: 0.0,
        slow: (1.0, 0.0),
        pace: Pace { mean: 1.0 / 60.0, quality: 1.0, wait: 4.0 },
        protected: false,
        step: 0,
        advice: VecDeque::new(),
        advising: 0.0,
    };
    app.set_density();
    app.ui.set_rider(app.choice.hero);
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
            app.progress = app.vault.progress();
        }
        if app.run.is_none() {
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
        if app.pages.last() == Some(&Page::Settings) {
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
        if self.is_fighting() {
            self.advance(dt);
            if self.pace.note(dt) {
                self.set_density();
            }
        }
        self.awake.set(&navigator, self.is_fighting());
        self.ui.place();
        self.draw(dt);
        if let Some(speaker) = &mut self.speaker {
            // A failed sound must not stop the game.
            let _ = speaker.work();
        }
    }

    fn is_fighting(&self) -> bool {
        !self.paused
            && self.pages.is_empty()
            && self.run.as_ref().is_some_and(|run| run.stage == Stage::Hour)
    }

    /// A page of the run is open and no other one covers it.
    fn is_between_hours(&self) -> bool {
        self.pages.is_empty()
            && self
                .run
                .as_ref()
                .is_some_and(|run| !matches!(run.stage, Stage::Hour | Stage::Over(_)))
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
            if !self.is_fighting() {
                self.owed = 0.0;
                return;
            }
        }
    }

    fn tick(&mut self) {
        let Some(run) = &mut self.run else { return };
        let player = run.world.as_ref().map_or(Vec2::ZERO, |world| {
            let (wide, high) = (self.canvas.client_width(), self.canvas.client_height());
            let page = Vec2::new(wide as f32, high as f32);
            (world.player.pos - self.view.center) / self.view.half * page / 2.0 + page / 2.0
        });
        let before = run.world.as_ref().map_or(0.0, |world| world.seconds_left());
        run.tick(self.controls.read(player));
        let Some(world) = &run.world else {
            self.leave_hour();
            return;
        };
        if let Some(advice) = self.progress.advise(world) {
            self.advice.push_back(advice.text());
            self.vault.keep_progress(&self.progress);
        }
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

    /// Runs once when an hour is over.
    fn leave_hour(&mut self) {
        self.controls.release();
        self.quiet_advice();
        self.record();
        if !self.protected {
            self.protected = true;
            Vault::protect(&self.window.navigator());
        }
        let Some(run) = &self.run else { return };
        if let Stage::Over(dawn) = run.stage {
            self.vault.forget_run();
            if let Some(speaker) = &mut self.speaker {
                speaker.go(Place::Silence);
                if dawn {
                    speaker.play(Sfx::Dawn);
                }
            }
        } else {
            self.vault.keep_run(run);
        }
        self.announce_stage();
        self.refresh(true);
    }

    fn quiet_advice(&mut self) {
        self.advice.clear();
        self.advising = 0.0;
        self.ui.hud.hint("");
    }

    /// Takes what is new in the run over into the progress, and stores it.
    fn record(&mut self) {
        let Some(run) = &mut self.run else { return };
        let unlocked = self.progress.observe(run);
        for hero in &unlocked {
            self.ui.toast(&format!("New mummy unlocked: {}", hero.def().name));
        }
        self.ending.unlocked.extend(unlocked);
        if matches!(run.stage, Stage::Over(_)) {
            let open = self.progress.open_difficulty;
            self.progress.close(run);
            if self.progress.open_difficulty > open {
                self.ending.opened = Some(difficulty(self.progress.open_difficulty).name);
            }
        }
        self.vault.keep_progress(&self.progress);
    }

    /// The sound of a new stage.
    fn announce_stage(&mut self) {
        let (Some(run), Some(speaker)) = (&self.run, &mut self.speaker) else { return };
        match &run.stage {
            Stage::LevelUp { .. } => speaker.play(Sfx::LevelUp),
            Stage::Chest(_) => speaker.play(Sfx::Chest),
            Stage::Judgement(Verdict::Justified(_)) => speaker.play(Sfx::Justified),
            Stage::Judgement(Verdict::Guilty) => speaker.play(Sfx::Guilty),
            Stage::Hour | Stage::Market(_) | Stage::Over(_) => {}
        }
        if !matches!(run.stage, Stage::Over(_) | Stage::Hour) {
            speaker.go(Place::Market);
        }
    }

    /// Runs once when an hour begins, or continues after a reload.
    fn enter_hour(&mut self) {
        self.paused = false;
        self.pages.clear();
        self.owed = 0.0;
        self.slow = (1.0, 0.0);
        self.controls.release();
        let Some(run) = &mut self.run else { return };
        run.resume();
        let ammit = run.ammit_hunts();
        if let Some(world) = &run.world {
            self.scene = Some(Scene::new(world));
            self.ui.hud.announce(world, ammit);
            if let Some(speaker) = &mut self.speaker {
                speaker.play(Sfx::HourStarts);
                speaker.go(place_of(world, ammit));
            }
        }
        // A reload in the middle of an hour starts that hour again.
        self.vault.keep_run(run);
        self.refresh(true);
    }

    // Wishes and commands

    fn grant(&mut self, wish: Wish) {
        let fighting = self.is_fighting();
        match wish {
            Wish::Mute => self.obey(Command::Flip(Switch::Muted)),
            Wish::Fullscreen => self.obey(Command::Fullscreen),
            Wish::Pause | Wish::Back if fighting => self.pause(),
            Wish::Pause | Wish::Back if self.is_between_hours() => {
                self.obey(Command::Open(Page::Menu));
            }
            Wish::Pause | Wish::Back => self.obey(Command::Back),
            Wish::Pick(number) if !fighting => self.ui.pick(number),
            _ if !fighting => self.ui.navigate(wish),
            _ => {}
        }
    }

    fn pause(&mut self) {
        if self.is_fighting() {
            self.paused = true;
            self.controls.release();
            if let Some(speaker) = &mut self.speaker {
                speaker.go(Place::Menu);
            }
            self.refresh(true);
        }
    }

    fn sound(&mut self, sound: Sfx) {
        if let Some(speaker) = &mut self.speaker {
            speaker.play(sound);
        }
    }

    fn obey(&mut self, command: Command) {
        match command {
            Command::Touched => return self.sound(Sfx::UiMove),
            Command::Act(action) => return self.act(action),
            Command::Dash => return self.controls.ask_dash(),
            Command::Slide(slider, value) => return self.slide(slider, value),
            _ => self.sound(Sfx::UiPick),
        }
        match command {
            Command::Open(page) => {
                // Somebody who never played gets an offer first.
                let new = page == Page::Choose && self.progress.is_new();
                let page = if new { Page::Welcome } else { page };
                // Tabs replace each other. Other pages stack up.
                if matches!(
                    (self.pages.last(), page),
                    (Some(Page::Collection(_)), Page::Collection(_))
                ) {
                    self.pages.pop();
                }
                if page == Page::Choose {
                    self.leave_run();
                }
                self.pages.push(page);
                self.refresh(true);
            }
            Command::Back => {
                if let Some(page) = self.pages.pop() {
                    self.refresh(true);
                    // The focus returns to the button that opened the page.
                    let page = match page {
                        Page::Collection(_) => Page::Collection(Tab::Records),
                        page => page,
                    };
                    self.ui.point_at(Command::Open(page));
                } else if self.paused && self.scene.is_some() {
                    self.obey(Command::Resume);
                }
            }
            Command::Choose(hero) => {
                self.choice.hero = hero;
                self.choice.weapon = hero.def().arms[0];
                self.ui.set_rider(hero);
                self.refresh(false);
            }
            Command::Arm(weapon) => {
                self.choice.weapon = weapon;
                self.refresh(false);
            }
            Command::Difficulty(number) => {
                self.choice.difficulty = number.min(self.progress.open_difficulty);
                self.refresh(false);
            }
            Command::Start | Command::Again => self.begin(),
            Command::Continue => self.go_on(),
            Command::Next => {
                self.step += 1;
                self.refresh(false);
            }
            Command::Tutorial => {
                let seed = (js_sys::Math::random() * 9e15) as u64;
                self.run = Some(Run::practice(seed));
                self.step = 0;
                self.enter_hour();
            }
            Command::SkipTutorial => {
                self.progress.taught = true;
                self.vault.keep_progress(&self.progress);
                self.leave_run();
                self.pages.push(Page::Choose);
                self.refresh(true);
            }
            Command::Pause => self.pause(),
            Command::Resume => {
                self.paused = false;
                self.last = 0.0;
                let place = self.run.as_ref().and_then(|run| {
                    run.world.as_ref().map(|world| place_of(world, run.ammit_hunts()))
                });
                if let (Some(speaker), Some(place)) = (&mut self.speaker, place) {
                    speaker.go(place);
                }
                self.refresh(true);
            }
            Command::Quit => {
                if let Some(run) = &mut self.run {
                    run.give_up();
                }
                self.record();
                self.vault.forget_run();
                self.leave_run();
                self.refresh(true);
            }
            Command::Leave => {
                self.leave_run();
                self.refresh(true);
            }
            Command::Flip(switch) => self.flip(switch),
            Command::Fullscreen => self.toggle_fullscreen(),
            Command::Act(_) | Command::Dash | Command::Slide(..) | Command::Touched => {}
        }
    }

    fn begin(&mut self) {
        if !self.progress.is_unlocked(self.choice.hero) {
            return;
        }
        self.vault.keep_choice(self.choice);
        // A run that waits in the storage ends here. It still counts.
        self.run = self.vault.run();
        if let Some(run) = &mut self.run {
            run.give_up();
        }
        self.record();
        let Choice { hero, weapon, difficulty } = self.choice;
        let seed = (js_sys::Math::random() * 9e15) as u64;
        self.ending = Ending::default();
        self.run = Some(Run::new(hero, weapon, difficulty, seed));
        self.enter_hour();
    }

    /// Goes on with the stored run.
    fn go_on(&mut self) {
        self.ending = Ending::default();
        self.run = self.vault.run();
        match self.run.as_ref().map(|run| &run.stage) {
            Some(Stage::Hour) => self.enter_hour(),
            Some(_) => {
                self.paused = false;
                self.announce_stage();
                self.refresh(true);
            }
            None => {}
        }
    }

    /// Back to the title. The run is gone from memory, not from the storage.
    fn leave_run(&mut self) {
        self.quiet_advice();
        self.run = None;
        self.scene = None;
        self.paused = true;
        self.pages.clear();
        if let Some(speaker) = &mut self.speaker {
            speaker.go(Place::Menu);
        }
    }

    fn act(&mut self, action: Action) {
        let Some(run) = &mut self.run else { return };
        let before = std::mem::discriminant(&run.stage);
        let level_ups = run.level_ups_left();
        if let Err(refusal) = run.act(action) {
            self.ui.toast(refusal.text());
            self.sound(Sfx::UiRefuse);
            return;
        }
        let changed =
            before != std::mem::discriminant(&run.stage) || level_ups != run.level_ups_left();
        let sound = match action {
            Action::Buy(_) | Action::Sell(_) | Action::SellRelic => Sfx::UiBuy,
            Action::RerollLevelUp | Action::RerollWares => Sfx::UiReroll,
            Action::Lock(_) => Sfx::UiLock,
            Action::Upgrade(_) => Sfx::Upgrade,
            _ => Sfx::UiPick,
        };
        let playing = run.stage == Stage::Hour;
        let trained = run.is_practice() && matches!(run.stage, Stage::Over(_));
        self.sound(sound);
        if trained {
            self.progress.finish_tutorial();
            self.vault.keep_progress(&self.progress);
        }
        if changed {
            self.step = 0;
        } else if self.points().get(self.step).is_some_and(|now| matches!(now.wait, Wait::Press(_)))
        {
            // The player did what the ferryman asked for.
            self.step += 1;
        }
        if playing {
            self.enter_hour();
            return;
        }
        if let Some(run) = &self.run {
            self.vault.keep_run(run);
        }
        if changed {
            self.announce_stage();
        }
        self.refresh(changed);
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
        if self.pages.last() == Some(&Page::Settings) {
            self.refresh(false);
        } else if switch == Switch::Muted {
            let text = if self.settings.muted { "Sound off." } else { "Sound on." };
            self.ui.toast(text);
        }
    }

    fn keep_settings(&self) {
        self.vault.keep_settings(&self.settings);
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
            let place = match &self.run {
                Some(run) if self.is_fighting() => run
                    .world
                    .as_ref()
                    .map_or(Place::Menu, |world| place_of(world, run.ammit_hunts())),
                _ => Place::Menu,
            };
            speaker.go(place);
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
        let (Some(run), Some(scene)) = (&self.run, &mut self.scene) else { return };
        let Some(world) = &run.world else { return };
        let frozen = self.paused || !self.pages.is_empty();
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

    // Pages

    /// What the ferryman says about the page of the run.
    fn points(&self) -> &'static [Point] {
        match &self.run {
            Some(run) if !self.paused && self.pages.is_empty() => points(run),
            _ => &[],
        }
    }

    /// Shows the page that fits the state. `fresh` moves the focus to its start.
    fn refresh(&mut self, fresh: bool) {
        let fighting = self.is_fighting();
        self.ui.hud.show(self.scene.is_some() && self.run_in_hour());
        let scene = match (&self.scene, self.run_in_hour()) {
            (Some(_), true) => "arena",
            (Some(_), false) => "between",
            (None, _) => "title",
        };
        self.ui.set_scene(scene);
        let content = if fighting { None } else { self.content() };
        let points = self.points();
        self.ui.show(content, fresh, points, self.step);
    }

    fn run_in_hour(&self) -> bool {
        self.run.as_ref().is_some_and(|run| run.stage == Stage::Hour && run.world.is_some())
    }

    fn content(&self) -> Option<Html> {
        if let Some(page) = self.pages.last() {
            return Some(match page {
                Page::Welcome => ui::welcome(),
                Page::Choose => ui::choose(self.choice, &self.progress, self.vault.run().as_ref()),
                Page::Settings => {
                    let on = self.document.fullscreen_element().is_some();
                    let able = self.document.fullscreen_enabled();
                    ui::settings(&self.settings, able.then_some(on))
                }
                Page::Collection(tab) => ui::collection(*tab, &self.progress),
                Page::Help => ui::help(self.run.is_none()),
                Page::Menu => ui::menu(self.run.as_ref()?),
                Page::Quit => ui::quit(self.run.as_ref()?),
            });
        }
        match &self.run {
            Some(run) if self.paused && self.run_in_hour() => Some(ui::pause(run)),
            Some(run) if !self.paused => ui::stage(run, &self.ending),
            _ => {
                let saved = self.vault.run();
                Some(ui::title(saved.as_ref(), &self.progress, self.vault.works()))
            }
        }
    }
}

fn place_of(world: &World, ammit: bool) -> Place {
    if world.is_boss_time() || ammit { Place::Boss } else { Place::Combat }
}
