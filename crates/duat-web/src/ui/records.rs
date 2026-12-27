//! What the player reached so far: totals, the best of every mummy, and the
//! last runs.

use duat_core::content::difficulties::difficulty;
use duat_core::content::heroes::HeroId;
use duat_core::content::hours::LAST_HOUR;
use duat_core::progress::{Past, Progress};
use maud::{Html, html};

use super::pages::unlock_goal;
use super::parts::{hero_art, icon, minutes};

pub fn records(progress: &Progress) -> Html {
    html! {
        div.records {
            dl.tally.glass {
                div { dt { "Runs" } dd { (progress.runs) } }
                div { dt { "Wins" } dd { (progress.wins) } }
                div { dt { "Best hour" } dd { (progress.best_hour) } }
                div { dt { "Enemies defeated" } dd { (progress.slain) } }
            }
            section.mummies.glass {
                h2 { "Mummies" }
                ul {
                    @for &hero in HeroId::ALL { (best_of(hero, progress)) }
                }
            }
            section.past.glass {
                h2 { "Last runs" }
                @if progress.past.is_empty() {
                    p.faint { "Your runs appear here when they are over." }
                }
                ol {
                    @for past in &progress.past { (past_run(past)) }
                }
            }
        }
    }
}

fn best_of(hero: HeroId, progress: &Progress) -> Html {
    let def = hero.def();
    let open = progress.is_unlocked(hero);
    html! {
        li .unknown[!open] {
            (hero_art(hero, false))
            div {
                @if !open {
                    h3 { "Locked" }
                    p { (def.unlock.text()) }
                    (unlock_goal(def.unlock, progress))
                } @else {
                    h3 { (def.name) }
                    @if let Some(best) = progress.won.get(&hero) {
                        p.won { (icon("sun")) "Won on " (difficulty(*best).name) }
                    } @else if let Some(hour) = progress.reached.get(&hero) {
                        p { "Reached hour " (hour) " of " (LAST_HOUR) }
                    } @else {
                        p { "Not played yet" }
                    }
                }
            }
        }
    }
}

fn past_run(past: &Past) -> Html {
    let result = match (past.won, past.hour) {
        (true, hour) if hour > LAST_HOUR => format!("Saw the dawn, fell in hour {hour}"),
        (true, _) => "Saw the dawn".to_owned(),
        (false, hour) => format!("Fell in hour {hour}"),
    };
    html! {
        li .won[past.won] {
            (hero_art(past.hero, false))
            div {
                h3 { (past.hero.def().name) }
                p { (result) }
            }
            p { (difficulty(past.difficulty).name) }
            p { (past.slain) " enemies" }
            p { (minutes(past.seconds)) }
        }
    }
}
