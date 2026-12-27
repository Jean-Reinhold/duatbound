//! Pages between the hours: level-ups, chests, the judgement and the shop.

use duat_core::content::heroes::HeroId;
use duat_core::content::hours::{LAST_HOUR, WEIGHINGS, hour};
use duat_core::content::jars::{JAR_OPENS_AT, LevelUp};
use duat_core::content::relics::RelicId;
use duat_core::run::{Action, Goods, Market, Refusal, Run, SIN_LIMITS, Stage, Verdict, Ware};
use duat_core::world::Held;
use maud::{Html, html};

use super::Command;
use super::pages::weapon_tip;
use super::parts::{
    before_and_after, button, ferryman, figure, glyph, gold, hero_art, icon, main_button, minutes,
    numeral, order, plain, portrait, rank_class, relic_factor, relic_lines, relic_shelf, run_bar,
    set_line, signed, stat_key, stat_panel, tier_class, tier_name, trail, weapon_art, weapon_lines,
    weapon_power,
};

/// News for the last page of a run.
#[derive(Clone, Debug, Default)]
pub struct Ending {
    pub unlocked: Vec<HeroId>,
    pub opened: Option<&'static str>,
}

pub fn stage(run: &Run, ending: &Ending) -> Option<Html> {
    Some(match &run.stage {
        Stage::Hour => return None,
        Stage::LevelUp { cards, .. } => level_up(run, cards),
        Stage::Chest(relic) => chest(run, *relic),
        Stage::Judgement(verdict) => judgement(run, *verdict),
        Stage::Market(wares) => shop(run, wares),
        Stage::Over(_) if run.is_practice() => farewell(),
        Stage::Over(won) => over(run, *won, ending),
    })
}

fn reroll(price: i32, run: &Run, action: Action) -> Html {
    let poor = run.gold < price;
    html! {
        button.plain.reroll type="button" data-key="reroll" aria-disabled=(poor)
            data-do=(order(Command::Act(action))) {
            (icon("reroll")) "Reroll " (gold(price))
        }
    }
}

fn level_up(run: &Run, cards: &[LevelUp; 4]) -> Html {
    let left = run.level_ups_left();
    html! {
        main.levelup {
            (run_bar(run))
            header {
                h1 { "Level up" }
                p { "Choose one bonus." @if left > 1 { " " (left - 1) " more after this." } }
            }
            ul.cards {
                @for (index, card) in cards.iter().enumerate() {
                    li { (bonus_card(run, index, card)) }
                }
            }
            nav { (reroll(run.level_up_reroll_price(), run, Action::RerollLevelUp)) }
            (stat_panel(run))
        }
    }
}

fn bonus_card(run: &Run, index: usize, card: &LevelUp) -> Html {
    let jar = card.jar.def();
    let filled = run.jars[card.jar as usize];
    // The next power of this jar, and how many bonuses it still needs.
    let next = JAR_OPENS_AT.iter().position(|&at| filled < at);
    html! {
        button.card.glass.bonus.(rank_class(card.tier)) type="button"
            data-first=[(index == 0).then_some("")]
            data-key=(format!("bonus{index}"))
            data-do=(order(Command::Act(Action::TakeLevelUp(index)))) {
            span.what {
                span.top { (icon(stat_key(card.stat))) }
                span {
                    strong { (signed(card.amount)) (card.stat.unit()) " " (card.stat.name()) }
                    span.change { (before_and_after(card.stat, card.amount, &run.stats())) }
                }
            }
            span.note { (card.stat.help()) }
            span.jar {
                span.name { (glyph(jar.glyph)) (jar.name) " jar" }
                span.pips aria-label=(format!("{filled} of {}", JAR_OPENS_AT[1])) {
                    @for pip in 0..JAR_OPENS_AT[1] {
                        i .full[pip < filled] .adds[pip == filled] .power[JAR_OPENS_AT.contains(&(pip + 1))] {}
                    }
                }
                @match next {
                    Some(which) if JAR_OPENS_AT[which] == filled + 1 => {
                        small.now { "Unlocks: " (jar.powers[which]) }
                    }
                    Some(which) => {
                        small { "Unlocks in " (JAR_OPENS_AT[which] - filled) ": " (jar.powers[which]) }
                    }
                    None => small { "Both powers are unlocked." },
                }
            }
        }
    }
}

/// The face of a relic card, for shops, chests and gifts.
fn relic_face(run: &Run, relic: RelicId) -> Html {
    let def = relic.def();
    let held = run.count_of(relic);
    html! {
        span.what {
            span.top { (glyph(def.glyph)) }
            span {
                strong { (def.name) }
                span.tier {
                    (tier_name(def.tier))
                    @if held > 0 { ", you have " (held) }
                }
            }
        }
        ul.lines { (relic_lines(def, relic_factor(run), Some(&run.stats()))) }
    }
}

fn chest(run: &Run, relic: RelicId) -> Html {
    let left = run.chests_left();
    html! {
        main.chest {
            (run_bar(run))
            header {
                h1 { "You found a chest" }
                @if left > 1 { p { (left - 1) " more to open." } }
            }
            div.card.glass.(tier_class(relic.def().tier)) { (relic_face(run, relic)) }
            nav {
                (main_button("Take it", Command::Act(Action::TakeRelic)))
                button.plain type="button" data-do=(order(Command::Act(Action::SellRelic))) {
                    "Sell for " (gold(run.relic_value(relic)))
                }
            }
            (stat_panel(run))
        }
    }
}

/// The balance of the judgement. It tips by the difference.
fn scales(sin: i32, limit: i32) -> Html {
    let tip = if sin <= limit {
        ((sin - limit) as f32 * 4.0).clamp(-15.0, -4.0)
    } else {
        ((sin - limit) as f32 * 4.0).clamp(6.0, 15.0)
    };
    let pan = |x: i32, sign: &str| {
        let hang = format!("--back: {tip}deg; transform-origin: {x}px 60px");
        let dish = format!("M{x} 60L{} 128M{x} 60L{} 128", x - 32, x + 32);
        let bowl = format!("M{} 128Q{x} 166 {} 128Z", x - 42, x + 42);
        html! {
            g.pan style=(hang) {
                path d=(dish) {}
                path.bowl d=(bowl) {}
                use href=(format!("icons.svg#{sign}")) x=(x - 24) y="84" width="48" height="48" {}
            }
        }
    };
    html! {
        svg.scales viewBox="0 0 360 240" role="img"
            aria-label=(format!("{sin} Sin on the scales. {limit} is allowed.")) {
            path d="M180 36V214M130 218H230M148 206H212" {}
            g.beam style=(format!("--tip: {}deg", -tip)) {
                path d="M64 60H296" {}
                (pan(64, "sin"))
                (pan(296, "feather"))
            }
            circle cx="180" cy="30" r="10" {}
        }
    }
}

fn judgement(run: &Run, verdict: Verdict) -> Html {
    let index = WEIGHINGS.iter().position(|&hour| hour == run.hour).unwrap_or(0);
    let limit = SIN_LIMITS[index];
    html! {
        main.judgement {
            (run_bar(run))
            header {
                h1 { "Your heart is judged" }
                p { "You carry " b { (run.sin) } " Sin. After hour " (run.hour) ", up to " b { (limit) } " is forgiven." }
            }
            div.balance {
                (scales(run.sin, limit))
                @if verdict == Verdict::Guilty { (figure("bosses", "ammit", false)) }
            }
            @match verdict {
                Verdict::Justified(gifts) => {
                    p.verdict.good { "You pass. Choose the gift of a god." }
                    ul.cards {
                        @for (index, gift) in gifts.into_iter().enumerate() {
                            li {
                                button.card.glass.(tier_class(gift.def().tier)) type="button"
                                    data-first=[(index == 0).then_some("")]
                                    data-do=(order(Command::Act(Action::TakeBoon(index)))) {
                                    (relic_face(run, gift))
                                }
                            }
                        }
                    }
                }
                Verdict::Guilty => {
                    p.verdict.bad { "Too much Sin. Ammit will hunt you in the next hour." }
                    p { "Defeat her and you get a chest, and half of your Sin is gone." }
                    nav { (main_button("Face her", Command::Act(Action::AcceptVerdict))) }
                }
            }
        }
    }
}

/// What the ferryman says when he lands. One line for each hour.
const GREETINGS: [&str; 12] = [
    "I look behind me. Somebody has to.",
    "The river is free. The boat is not.",
    "Still in one piece. More or less.",
    "Everybody pays. Most of them twice.",
    "That hill has never stood up before. What did you say to it?",
    "Halfway. People tend to get honest here.",
    "Sand in my boat, sand in my oars, sand in my customers.",
    "She asked about you. I said I never met you.",
    "I had twelve oarsmen once. I do not talk about it.",
    "Do not wave at the drowned. They wave back.",
    "One more hour of fire. Then only the serpent.",
    "Nobody buys from me after the twelfth. Interesting.",
];

fn shop(run: &Run, market: &Market) -> Html {
    let line = GREETINGS[usize::from(run.hour - 1) % GREETINGS.len()];
    html! {
        main.shop {
            (run_bar(run))
            section.wares aria-label="For sale" {
                header {
                    (ferryman())
                    div { h1 { "Shop" } p { (line) } }
                    (reroll(run.ware_reroll_price(), run, Action::RerollWares))
                }
                ul.cards {
                    @for (index, &ware) in market.wares.iter().enumerate() {
                        li { (ware_card(run, index, ware)) }
                    }
                }
            }
            (weapon_bench(run))
            (relic_shelf(run))
            (stat_panel(run))
            (next_hour(run))
        }
    }
}

fn next_hour(run: &Run) -> Html {
    let number = run.hour + 1;
    let next = hour(number);
    html! {
        footer.onward.glass {
            (portrait(next.boss))
            div {
                h2 { "Hour " (number) ": " (next.name) }
                p { (icon("boss")) "Boss: " (next.boss.def().name) }
                @if run.ammit_hunts() { p.danger { (icon("boss")) "Ammit hunts you" } }
                @if let Some(omen) = next.omen { p { (omen.text()) } }
                @if let Some((at, limit)) = run.next_weighing() {
                    p.weighing .danger[run.sin > limit] {
                        (icon("sin")) "Sin " (run.sin) ", up to " (limit) " is forgiven after hour " (at)
                    }
                }
            }
            (main_button(&format!("Start hour {number}"), Command::Act(Action::Depart)))
        }
    }
}

fn ware_card(run: &Run, index: usize, ware: Ware) -> Html {
    if ware.sold {
        return html! { div.card.sold { "Sold" } };
    }
    let (class, face) = match ware.goods {
        Goods::Relic(relic) => (tier_class(relic.def().tier), relic_face(run, relic)),
        Goods::Weapon(held) => (rank_class(held.rank), weapon_face(run, held)),
    };
    let price = run.price_of(ware.goods);
    let refusal = run.refusal_for(ware.goods);
    let poor = run.gold < price;
    let lock = if ware.locked { "Unlock" } else { "Lock for later" };
    html! {
        div.card.glass.ware.(class) .kept[ware.locked] data-tip="" {
            (face)
            @if let Goods::Weapon(held) = ware.goods {
                template {
                    h3 { (held.weapon.def().name) " " (numeral(held.rank)) }
                    (weapon_lines(held, &run.stats()))
                }
            }
            div.deal {
                button.buy type="button" .poor[poor] data-key=(format!("buy{index}"))
                    data-first=[(index == 0).then_some("")]
                    aria-disabled=(poor || refusal.is_some())
                    data-do=(order(Command::Act(Action::Buy(index)))) {
                    @match refusal {
                        Some(refusal) => small { (refusal.label()) },
                        None => { "Buy " (gold(price)) }
                    }
                }
                button.lock type="button" aria-pressed=(ware.locked) aria-label=(lock) title=(lock)
                    data-key=(format!("lock{index}"))
                    data-do=(order(Command::Act(Action::Lock(index)))) { (icon("lock")) }
            }
        }
    }
}

fn weapon_face(run: &Run, held: Held) -> Html {
    let def = held.weapon.def();
    let stats = run.stats();
    let count = run.devotion(def.god);
    html! {
        span.what {
            span.top { (weapon_art(held.weapon)) }
            span {
                strong { (def.name) " " (numeral(held.rank)) }
                span.tier { (def.school.name()) " weapon" }
            }
        }
        (weapon_power(held, &stats))
        span.note { (def.blurb) }
        // With this weapon the player holds one more of its god.
        (set_line(def.god, count + 1))
    }
}

/// The held weapons, only to look at.
pub fn weapon_shelf(run: &Run) -> Html {
    let stats = run.stats();
    html! {
        section.bench.glass aria-label="Your weapons" {
            h2 { "Weapons " small { (run.arms.len()) " of " (run.slots()) } }
            ul {
                @for &held in &run.arms {
                    li class=(rank_class(held.rank)) data-tip="" tabindex="0" {
                        (weapon_art(held.weapon))
                        div {
                            strong { (held.weapon.def().name) " " (numeral(held.rank)) }
                            (weapon_power(held, &stats))
                        }
                        (weapon_tip(held, &stats, run.devotion(held.weapon.def().god)))
                    }
                }
            }
        }
    }
}

/// The held weapons, with buttons to improve and to sell them.
fn weapon_bench(run: &Run) -> Html {
    let stats = run.stats();
    html! {
        section.bench.glass aria-label="Your weapons" {
            h2 { "Your weapons " small { (run.arms.len()) " of " (run.slots()) } }
            ul {
                @for (slot, &held) in run.arms.iter().enumerate() {
                    li class=(rank_class(held.rank)) data-tip="" {
                        (weapon_art(held.weapon))
                        div {
                            strong { (held.weapon.def().name) " " (numeral(held.rank)) }
                            (weapon_power(held, &stats))
                        }
                        (weapon_tip(held, &stats, run.devotion(held.weapon.def().god)))
                        @if let Some(price) = run.upgrade_price(slot) {
                            @let power = |rank| held.weapon.def().damage_per_second(rank, &stats);
                            button.upgrade type="button" data-key=(format!("upgrade{slot}"))
                                aria-disabled=(run.gold < price) .poor[run.gold < price]
                                data-do=(order(Command::Act(Action::Upgrade(slot)))) {
                                span { (icon("up")) span.word { "Upgrade " } (gold(price)) }
                                small {
                                    (plain(power(held.rank).round())) " \u{2192} "
                                    (plain(power(held.rank + 1).round()))
                                }
                            }
                        } @else {
                            span.full { "Highest rank" }
                        }
                        button.sell type="button" data-key=(format!("sell{slot}"))
                            aria-disabled=(!run.can_sell())
                            title=[(!run.can_sell()).then_some(Refusal::LastWeapon.text())]
                            data-do=(order(Command::Act(Action::Sell(slot)))) {
                            "Sell " (gold(run.sell_value(slot)))
                        }
                    }
                }
                @for _ in run.arms.len()..usize::from(run.slots()) {
                    li.empty { "Free slot" }
                }
            }
        }
    }
}

/// The end of the tutorial.
fn farewell() -> Html {
    html! {
        main.dialog.glass {
            (ferryman())
            h1 { "You are ready" }
            p { "Twelve hours until dawn. Most mummies fall on their first night. Whatever you find or unlock stays yours." }
            nav {
                (main_button("Choose your mummy", Command::Open(super::Page::Choose)))
                (button("Practice again", Command::Tutorial))
                (button("Main menu", Command::Leave))
            }
        }
    }
}

fn over(run: &Run, won: bool, ending: &Ending) -> Html {
    let tally = &run.tally;
    let mut damage = tally.damage.clone();
    damage.sort_by(|(_, a), (_, b)| b.total_cmp(a));
    let most = damage.first().map_or(1.0, |(_, most)| most.max(1.0));
    html! {
        main.over .won[won] {
            header {
                div.portrait { (hero_art(run.hero, won)) }
                h1 { @if won { "You saw the dawn" } @else { "You died in hour " (run.hour) } }
                p {
                    @if won {
                        (run.hero.def().name) " survived the whole night."
                    } @else {
                        (hour(run.hour).name) " was the end of " (run.hero.def().name) "."
                    }
                }
                (trail(run))
            }
            @if !ending.unlocked.is_empty() || ending.opened.is_some() {
                section.news aria-label="Unlocked" {
                    @for hero in &ending.unlocked {
                        p { (hero_art(*hero, true)) span { "New mummy: " b { (hero.def().name) } } }
                    }
                    @if let Some(name) = ending.opened {
                        p { (icon("boss")) span { "New difficulty: " b { (name) } } }
                    }
                }
            }
            dl.tally.glass {
                div { dt { "Enemies" } dd { (tally.slain) } }
                div { dt { "Level" } dd { (run.level) } }
                div { dt { "Gold" } dd { (tally.earned) } }
                div { dt { "Time" } dd { (minutes(tally.seconds as u32)) } }
                div { dt { "Health lost" } dd { (tally.health_lost.round()) } }
                div { dt { "Health healed" } dd { (tally.healed.iter().sum::<f32>().round()) } }
            }
            section.damage.glass aria-label="Damage of your weapons" {
                h2 { "Damage by weapon" }
                ul {
                    @for (weapon, dealt) in &damage {
                        li {
                            (weapon_art(*weapon))
                            span { (weapon.def().name) }
                            meter min="0" max="100" value=((dealt / most * 100.0).round()) {}
                            b { (dealt.round()) }
                        }
                    }
                }
            }
            nav {
                (main_button("Play again", Command::Again))
                (button("Change mummy", Command::Open(super::Page::Choose)))
                @if won && run.hour >= LAST_HOUR {
                    (button("Keep going", Command::Act(Action::SailOn)))
                }
                (button("Main menu", Command::Leave))
            }
        }
    }
}
