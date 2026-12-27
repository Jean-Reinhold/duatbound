//! Pages around a run: title, hero choice, settings, help and collection.

use duat_core::content::difficulties::{DIFFICULTIES, difficulty};
use duat_core::content::foes::FoeKind;
use duat_core::content::heroes::{HeroId, Unlock};
use duat_core::content::hours::LAST_HOUR;
use duat_core::content::relics::RelicId;
use duat_core::content::weapons::WeaponId;
use duat_core::progress::Progress;
use duat_core::run::Run;
use duat_core::stats::{Stat, Stats};
use duat_core::world::Held;
use maud::{Html, html};
use serde::{Deserialize, Serialize};

use super::parts::{
    back, button, change_lines, ferryman, figure, glyph, hero_art, icon, main_button, order,
    portrait, relic_lines, relic_shelf, set_line, stat_key, stat_panel, tier_class, tier_name,
    weapon_art, weapon_lines, weapon_power,
};
use super::records::records;
use super::{Command, Page, Slider, Switch, Tab};
use crate::save::Settings;

const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");

/// What the player picked for the next run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub hero: HeroId,
    pub weapon: WeaponId,
    pub difficulty: u8,
}

/// Things found, and things there are to find.
fn found(progress: &Progress) -> (usize, usize) {
    let have = progress.foes.len() + progress.relics.len() + progress.weapons.len();
    // The coils of Apep are part of Apep.
    (have, FoeKind::ALL.len() - 1 + RelicId::ALL.len() + WeaponId::ALL.len())
}

pub fn title(saved: Option<&Run>, progress: &Progress, keeps: bool) -> Html {
    let (have, all) = found(progress);
    let entry = |name: &str, note: Option<String>, command: Command, first: bool| {
        html! {
            button.entry .first[first] type="button" data-first=[first.then_some("")]
                data-do=(order(command)) {
                span { (name) }
                @if let Some(note) = note { small { (note) } }
            }
        }
    };
    html! {
        main.title {
            h1.logo { "Duatbound" }
            p.motto { "Survive the twelve hours of the Egyptian night." }
            nav aria-label="Main menu" {
                @if let Some(run) = saved {
                    @let note = format!("{}, hour {} of {LAST_HOUR}", run.hero.def().name, run.hour);
                    (entry("Continue", Some(note), Command::Continue, true))
                }
                (entry(
                    if saved.is_some() { "New run" } else { "Play" },
                    None,
                    Command::Open(Page::Choose),
                    saved.is_none(),
                ))
                (entry(
                    "Progress",
                    Some(format!("{have} of {all} found")),
                    Command::Open(Page::Collection(Tab::Records)),
                    false,
                ))
                (entry("How to play", None, Command::Open(Page::Help), false))
                (entry("Settings", None, Command::Open(Page::Settings), false))
            }
            footer {
                @if !keeps {
                    p.danger {
                        "This browser does not let the game save. "
                        "Your progress is gone when you close the page."
                    }
                }
                @if progress.runs > 0 {
                    span { "Runs " b { (progress.runs) } }
                    span { "Wins " b { (progress.wins) } }
                    span { "Best hour " b { (progress.best_hour) } }
                }
                a href=(SOURCE) target="_blank" rel="noopener" {
                    "Version " (env!("CARGO_PKG_VERSION")) " on GitHub"
                }
            }
        }
    }
}

/// How far the player is on the way to a locked mummy.
pub fn unlock_goal(unlock: Unlock, progress: &Progress) -> Html {
    let (have, need) = match unlock {
        Unlock::ReachHour(hour) => (progress.best_hour.into(), hour.into()),
        Unlock::SlayTotal(count) => (progress.slain, count),
        _ => return Html::default(),
    };
    let have = have.min(need);
    html! {
        p.goal { meter min="0" max=(need) value=(have) {} (have) " of " (need) }
    }
}

/// `saved` is the run that a new one replaces.
pub fn choose(choice: Choice, progress: &Progress, saved: Option<&Run>) -> Html {
    let hero = choice.hero.def();
    let open = progress.is_unlocked(choice.hero);
    let start = Stats::of(hero.mods);
    let neighbour = |step: usize| HeroId::ALL[(choice.hero as usize + step) % HeroId::ALL.len()];
    html! {
        main.choose {
            header { (back(Command::Back)) h1 { "Choose your mummy" } }

            ul.roster {
                @for &id in HeroId::ALL {
                    @let unlocked = progress.is_unlocked(id);
                    li {
                        button.face type="button" .locked[!unlocked]
                            aria-pressed=(id == choice.hero)
                            aria-label=(if unlocked { id.def().name } else { "Locked mummy" })
                            data-first=[(id == choice.hero).then_some("")]
                            data-key=(format!("face{}", id as usize))
                            data-do=(order(Command::Choose(id))) {
                            (hero_art(id, false))
                            @if !unlocked { (icon("lock")) }
                            @if progress.won.contains_key(&id) { span.won { (icon("sun")) } }
                        }
                    }
                }
            }

            section.stage .locked[!open] {
                button.turn type="button" aria-label="Previous mummy" data-key="previous"
                    data-do=(order(Command::Choose(neighbour(HeroId::ALL.len() - 1)))) { (icon("back")) }
                div.pedestal { (hero_art(choice.hero, open)) }
                button.turn type="button" aria-label="Next mummy" data-key="next"
                    data-do=(order(Command::Choose(neighbour(1)))) { (icon("next")) }
                h2 { @if open { (hero.name) } @else { "Locked" } }
                p { @if open { (hero.title) } @else { "This mummy still sleeps." } }
            }

            section.facts aria-live="polite" {
                @if open {
                    h3 { "Special" }
                    p.special { (hero.gift_text) }
                    h3 { "Compared with others" }
                    ul.lines {
                        (change_lines(hero.mods, 1.0, None))
                        li.change { (icon("slot")) span { b { (hero.slots) } " weapon slots" } }
                        @if hero.sin > 0 {
                            li.change.loss { (icon("sin")) span { "Starts with " b { (hero.sin) } " Sin" } }
                        }
                    }
                } @else {
                    h3 { "How to unlock" }
                    p.special { (hero.unlock.text()) }
                    (unlock_goal(hero.unlock, progress))
                }
            }

            @if open {
                section.loadout {
                    h3 { "Starting weapon" }
                    ul {
                        @for &weapon in hero.arms {
                            li {
                                button.arm type="button" aria-pressed=(weapon == choice.weapon)
                                    data-do=(order(Command::Arm(weapon))) {
                                    (weapon_art(weapon))
                                    span { (weapon.def().name) }
                                }
                            }
                        }
                    }
                    div.weapon {
                        (weapon_power(Held { weapon: choice.weapon, rank: 0 }, &start))
                        p { (choice.weapon.def().blurb) }
                    }
                }
                section.level {
                    h3 { "Difficulty" }
                    div {
                        button.turn type="button" aria-label="Easier" data-key="easier"
                            disabled[choice.difficulty == 0]
                            data-do=(order(Command::Difficulty(choice.difficulty.saturating_sub(1)))) {
                            (icon("back"))
                        }
                        b { (difficulty(choice.difficulty).name) }
                        button.turn type="button" aria-label="Harder" data-key="harder"
                            disabled[choice.difficulty >= progress.open_difficulty]
                            data-do=(order(Command::Difficulty(choice.difficulty + 1))) {
                            (icon("next"))
                        }
                    }
                    p {
                        (difficulty(choice.difficulty).text)
                        @if choice.difficulty == progress.open_difficulty
                            && usize::from(choice.difficulty) + 1 < DIFFICULTIES.len() {
                            " Win to unlock " (difficulty(choice.difficulty + 1).name) "."
                        }
                    }
                }
                footer {
                    button.main type="button" data-key="start" data-do=(order(Command::Start)) { "Start" }
                    @if let Some(run) = saved {
                        p.faint {
                            "This ends your run with " (run.hero.def().name) " in hour " (run.hour) "."
                        }
                    }
                }
            }
        }
    }
}

/// `full_screen` is none if the browser has no such mode. An iPhone does not.
pub fn settings(settings: &Settings, full_screen: Option<bool>) -> Html {
    let slider = |name: &str, slider: Slider, value: f32| {
        html! {
            label.slide {
                span { (name) }
                input type="range" min="0" max="100" step="5" value=((value * 100.0).round())
                    data-key=(name)
                    data-slide=(serde_json::to_string(&slider).unwrap_or_default());
            }
        }
    };
    let switch = |name: &str, key: Option<&str>, note: &str, command: Command, on: bool| {
        html! {
            button.switch type="button" role="switch" aria-checked=(on)
                data-do=(order(command)) {
                span {
                    (name)
                    @if let Some(key) = key { " " kbd { (key) } }
                    small { (note) }
                }
                i aria-hidden="true" {}
            }
        }
    };
    html! {
        main.settings {
            header { (back(Command::Back)) h1 { "Settings" } }
            section.glass {
                h2 { "Sound" }
                (slider("Music", Slider::Music, settings.music))
                (slider("Effects", Slider::Effects, settings.effects))
                (switch(
                    "Mute",
                    Some("M"),
                    "Turn off music and effects",
                    Command::Flip(Switch::Muted),
                    settings.muted,
                ))
            }
            section.glass {
                h2 { "Picture" }
                @if let Some(on) = full_screen {
                    (switch(
                        "Full screen",
                        Some("F"),
                        "Hide everything around the game",
                        Command::Fullscreen,
                        on,
                    ))
                }
                (switch(
                    "Damage numbers",
                    None,
                    "Show the damage of every hit",
                    Command::Flip(Switch::Numbers),
                    settings.numbers,
                ))
                (switch(
                    "Camera shake",
                    None,
                    "Shake the view on heavy hits",
                    Command::Flip(Switch::Shake),
                    settings.shake > 0.0,
                ))
                (switch(
                    "Fewer flashes",
                    None,
                    "Dim bright bursts of light",
                    Command::Flip(Switch::Calm),
                    settings.calm,
                ))
            }
        }
    }
}

pub fn welcome() -> Html {
    html! {
        main.dialog.glass role="dialog" aria-label="Tutorial" {
            (ferryman())
            h1 { "Your first night?" }
            p { "Stand on the landing for a moment, and I show you how it works. It takes about three minutes." }
            nav {
                (main_button("Show me", Command::Tutorial))
                (button("I know my way", Command::SkipTutorial))
                (button("Back", Command::Back))
            }
        }
    }
}

/// What the buttons do, for every way to play.
fn controls() -> Html {
    html! {
        table.controls.glass {
            thead {
                tr {
                    th scope="col" { "Controls" }
                    th scope="col" { "Keyboard" }
                    th scope="col" { "PS5 controller" small { "or another one" } }
                    th scope="col" { "Touch" }
                }
            }
            tbody {
                tr {
                    th scope="row" { "Walk" }
                    td { kbd { "W" } kbd { "A" } kbd { "S" } kbd { "D" } }
                    td { "Left stick" }
                    td { "Drag a thumb anywhere" }
                }
                tr {
                    th scope="row" { "Dash" }
                    td { kbd { "Space" } }
                    td { "Cross or R2" small { "A or RT" } }
                    td { "Round button, or tap with a second finger" }
                }
                tr {
                    th scope="row" { "Pause" }
                    td { kbd { "Esc" } }
                    td { "Options" small { "Menu" } }
                    td { "Pause button" }
                }
                tr {
                    th scope="row" { "Menus" }
                    td { "Arrow keys, " kbd { "Enter" } }
                    td { "Left stick, Cross, Circle" small { "Left stick, A, B" } }
                    td { "Tap" }
                }
            }
        }
    }
}

/// `tutorial` adds a button for it. A tutorial would end a run that is open.
pub fn help(tutorial: bool) -> Html {
    let card = |art: Html, title: &str, text: &str| {
        html! { li { div.picture { (art) } h2 { (title) } p { (text) } } }
    };
    let picture = |path: &str| html! { span.art { img src=(path) alt=""; } };
    html! {
        main.help {
            header {
                (back(Command::Back))
                h1 { "How to play" }
                @if tutorial { (button("Tutorial", Command::Tutorial)) }
            }
            (controls())
            ul.glass {
                (card(
                    hero_art(HeroId::Ankhu, true),
                    "Walk",
                    "You only decide where to stand. Your weapons attack on their own.",
                ))
                (card(
                    html! { span.big { (icon("step")) } },
                    "Dash",
                    "You turn to sand, and nothing can hurt you for a moment. It comes back after three seconds.",
                ))
                (card(
                    picture("art/loot/scrap.svg"),
                    "Pick up your linen",
                    "A hit tears a scrap of linen off you. Grab it before it fades, and you heal.",
                ))
                (card(
                    picture("art/props/barque.svg"),
                    "Follow the sun boat",
                    "It crosses the arena twice every hour. In its light you attack faster and heal.",
                ))
                (card(
                    portrait(FoeKind::GateBaboon),
                    "Defeat the boss",
                    "When the clock shows zero, the boss of the hour comes. It drops a chest, and the hour is over.",
                ))
                (card(
                    picture("art/props/canopic_row.svg"),
                    "Choose your bonus",
                    "Every level gives you one bonus. It also fills one of four jars, and full jars grant powers.",
                ))
                (card(
                    picture("art/loot/deben_20.svg"),
                    "Spend your gold",
                    "Enemies drop gold rings. Between the hours you buy weapons and relics with them.",
                ))
                (card(
                    figure("bosses", "ammit", false),
                    "Watch your Sin",
                    "Some strong relics add Sin. After hours 3, 6 and 9 it is judged. Too much, and Ammit hunts you.",
                ))
            }
        }
    }
}

pub fn pause(run: &Run) -> Html {
    html! {
        main.pause role="dialog" aria-label="Paused" {
            nav.glass {
                h1 { "Paused" }
                p.faint {
                    @if run.is_practice() {
                        "Tutorial"
                    } @else {
                        (run.hero.def().name) ", hour " (run.hour) " of " (LAST_HOUR)
                    }
                }
                (main_button("Resume", Command::Resume))
                (button("How to play", Command::Open(Page::Help)))
                (button("Settings", Command::Open(Page::Settings)))
                @if run.is_practice() {
                    (button("Leave the tutorial", Command::Leave))
                } @else {
                    (button("Leave the run", Command::Open(Page::Quit)))
                }
            }
            (super::stages::weapon_shelf(run))
            (relic_shelf(run))
            (stat_panel(run))
        }
    }
}

/// The menu between two hours. The run is stored already, so leaving it is safe.
pub fn menu(run: &Run) -> Html {
    let leave = if run.is_practice() { "Leave the tutorial" } else { "Main menu" };
    html! {
        main.dialog.glass role="dialog" aria-label="Menu" {
            h1 { "Menu" }
            @if !run.is_practice() { p { "Your run is saved. You can leave and continue later." } }
            nav {
                (main_button("Continue", Command::Back))
                (button("How to play", Command::Open(Page::Help)))
                (button("Settings", Command::Open(Page::Settings)))
                (button(leave, Command::Leave))
            }
        }
    }
}

pub fn quit(run: &Run) -> Html {
    html! {
        main.dialog.glass role="dialog" aria-label="Leave this run?" {
            h1 { "Leave this run?" }
            p { "In the main menu, you can continue from the start of hour " (run.hour) "." }
            p { "If you end the run, it is over. Everything you unlocked stays." }
            nav {
                (main_button("Keep playing", Command::Back))
                (button("Main menu", Command::Leave))
                button.plain.bad type="button" data-do=(order(Command::Quit)) { "End the run" }
            }
        }
    }
}

pub fn collection(tab: Tab, progress: &Progress) -> Html {
    let tabs = [
        (Tab::Records, "Records", None),
        (Tab::Foes, "Enemies", Some((progress.foes.len(), FoeKind::ALL.len() - 1))),
        (Tab::Relics, "Relics", Some((progress.relics.len(), RelicId::ALL.len()))),
        (Tab::Weapons, "Weapons", Some((progress.weapons.len(), WeaponId::ALL.len()))),
    ];
    html! {
        main.collection {
            header { (back(Command::Back)) h1 { "Progress" } }
            div.tabs.glass role="tablist" {
                @for (which, name, count) in tabs {
                    button type="button" role="tab" aria-selected=(which == tab)
                        data-first=[(which == tab).then_some("")]
                        data-do=(order(Command::Open(Page::Collection(which)))) {
                        (name)
                        @if let Some((have, all)) = count { small { (have) " / " (all) } }
                    }
                }
            }
            @match tab {
                Tab::Records => (records(progress)),
                Tab::Foes => ul.entries.glass {
                    @for &kind in FoeKind::ALL.iter().filter(|kind| **kind != FoeKind::ApepCoil) {
                        (foe_entry(kind, progress.foes.contains(&kind)))
                    }
                },
                Tab::Relics => ul.entries.glass {
                    @for &relic in RelicId::ALL {
                        (relic_entry(relic, progress.relics.contains(&relic)))
                    }
                },
                Tab::Weapons => ul.entries.glass {
                    @for &weapon in WeaponId::ALL {
                        (weapon_entry(weapon, progress.weapons.contains(&weapon)))
                    }
                },
            }
        }
    }
}

fn foe_entry(kind: FoeKind, known: bool) -> Html {
    let def = kind.def();
    html! {
        li .unknown[!known] {
            (portrait(kind))
            div {
                h2 { @if known { (def.name) } @else { "Unknown enemy" } }
                p { @if known { (def.lore) } @else { "Defeat it to see it here." } }
            }
        }
    }
}

fn relic_entry(relic: RelicId, known: bool) -> Html {
    let def = relic.def();
    html! {
        li class=(tier_class(def.tier)) .unknown[!known] {
            span.sign { (glyph(def.glyph)) }
            div {
                h2 { @if known { (def.name) } @else { "Unknown relic" } }
                p.tier { (tier_name(def.tier)) }
                @if known { ul.lines { (relic_lines(def, 1.0, None)) } }
            }
        }
    }
}

fn weapon_entry(weapon: WeaponId, known: bool) -> Html {
    let def = weapon.def();
    let school: Stat = def.school;
    html! {
        li .unknown[!known] {
            (weapon_art(weapon))
            div {
                h2 { @if known { (def.name) } @else { "Unknown weapon" } }
                @if known {
                    p { (def.blurb) }
                    p.faint { (icon(stat_key(school))) (school.name()) " weapon of " (def.god.def().name) }
                }
            }
        }
    }
}

/// Full facts of a weapon, for tooltips.
pub fn weapon_tip(held: Held, stats: &Stats, devotion: u8) -> Html {
    let def = held.weapon.def();
    html! {
        template {
            h3 { (def.name) " " (super::parts::numeral(held.rank)) }
            p { (def.blurb) }
            (weapon_power(held, stats))
            (weapon_lines(held, stats))
            (set_line(def.god, devotion))
        }
    }
}
