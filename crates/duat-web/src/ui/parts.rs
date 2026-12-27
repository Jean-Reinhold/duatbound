//! Pieces that several pages share.

use duat_core::content::foes::FoeKind;
use duat_core::content::gods::God;
use duat_core::content::heroes::{Gift, HeroId};
use duat_core::content::hours::{LAST_HOUR, WEIGHINGS};
use duat_core::content::relics::{RelicDef, Tier};
use duat_core::content::weapons::{Inflict, Pattern, WeaponId};
use duat_core::run::{Run, Stage};
use duat_core::stats::{Mod, Stat, Stats};
use duat_core::world::Held;
use maud::{Html, html};

use super::{Command, Page};

pub fn order(command: Command) -> String {
    serde_json::to_string(&command).unwrap_or_default()
}

/// A picture from the icon sheet.
pub fn icon(name: &str) -> Html {
    html! {
        svg.icon aria-hidden="true" { use href=(format!("icons.svg#{name}")) {} }
    }
}

/// Name of a stat in the icon sheet and in the style sheet.
pub const fn stat_key(stat: Stat) -> &'static str {
    match stat {
        Stat::Health => "health",
        Stat::Regeneration => "regeneration",
        Stat::Armor => "armor",
        Stat::Dodge => "dodge",
        Stat::Speed => "speed",
        Stat::Strength => "strength",
        Stat::Magic => "magic",
        Stat::AttackSpeed => "attack-speed",
        Stat::Critical => "critical",
        Stat::Range => "range",
        Stat::LifeSteal => "life-steal",
        Stat::Luck => "luck",
    }
}

/// A hieroglyph. Every relic has its own.
pub fn glyph(sign: char) -> Html {
    html! { span.glyph aria-hidden="true" { (sign) } }
}

/// The main button of a page. A page has one.
pub fn main_button(label: &str, command: Command) -> Html {
    html! {
        button.main type="button" data-first="" data-do=(order(command)) { (label) }
    }
}

pub fn button(label: &str, command: Command) -> Html {
    html! { button.plain type="button" data-do=(order(command)) { (label) } }
}

/// A button of a gamepad. The style sheet shows its `shape` to players with a
/// controller from Sony, and its `letter` to all others.
pub fn pad_key(shape: &str, letter: &str) -> Html {
    html! { kbd.pad { b { (letter) } (icon(shape)) } }
}

/// The ferryman keeps the shop and teaches.
pub fn ferryman() -> Html {
    html! { div.ferryman { img src="art/npc/ferryman.svg" alt=""; } }
}

/// Leaves the tutorial. All of its steps show this button.
pub fn skip() -> Html {
    html! {
        button.skip type="button" data-do=(order(Command::SkipTutorial)) { "Skip tutorial" }
    }
}

pub fn back(command: Command) -> Html {
    html! {
        button.back type="button" data-do=(order(command)) { (icon("back")) "Back" }
    }
}

pub fn gold(amount: i32) -> Html {
    html! { span.gold { (icon("gold")) (amount) span.sr { " gold" } } }
}

/// File name of a definition: `FalconBow` becomes `falcon_bow`.
pub fn file_name(id: impl std::fmt::Debug) -> String {
    let mut name = String::new();
    for letter in format!("{id:?}").chars() {
        if letter.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(letter.to_lowercase());
    }
    name
}

/// A drawing with two frames. `walk` plays them.
pub fn figure(folder: &str, name: &str, walk: bool) -> Html {
    let path = format!("art/{folder}/{name}@2.svg");
    html! { span.art.two .walk[walk] { img src=(path) alt="" draggable="false"; } }
}

pub fn weapon_art(weapon: WeaponId) -> Html {
    let path = format!("art/weapons/{}.svg", file_name(weapon));
    html! { span.art { img src=(path) alt="" draggable="false"; } }
}

pub fn hero_art(hero: HeroId, walk: bool) -> Html {
    figure("heroes", &file_name(hero), walk)
}

pub const fn numeral(rank: u8) -> &'static str {
    ["I", "II", "III", "IV"][if rank > 3 { 3 } else { rank as usize }]
}

/// `+5` or `−3`, without a needless fraction.
pub fn signed(amount: f32) -> String {
    let sign = if amount < 0.0 { "\u{2212}" } else { "+" };
    format!("{sign}{}", plain(amount.abs()))
}

pub fn plain(amount: f32) -> String {
    let rounded = (amount * 10.0).round() / 10.0;
    let sign = if rounded < 0.0 { "\u{2212}" } else { "" };
    let size = rounded.abs();
    if size.fract() < 0.05 { format!("{sign}{size:.0}") } else { format!("{sign}{size:.1}") }
}

/// `6:05` for 365 seconds.
pub fn minutes(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The value of a stat as the player reads it. A chance is `5%`, a bonus on top
/// of the normal value is `+5%`.
fn reading(stat: Stat, stats: &Stats) -> String {
    let value = stats[stat];
    match stat {
        Stat::Health => plain(stats.max_health()),
        Stat::Regeneration => format!("{}{}", plain(stats.regeneration_rate()), stat.unit()),
        Stat::LifeSteal => format!("{}{}", plain(value.max(0.0)), stat.unit()),
        Stat::Armor => plain(value),
        Stat::Dodge | Stat::Critical => format!("{}%", plain(value)),
        _ if value == 0.0 => "0%".into(),
        _ => format!("{}%", signed(value)),
    }
}

/// Lines such as `+4 Health 28 → 32`. Without `stats` they stop at the name.
pub fn change_lines(mods: &[Mod], factor: f32, stats: Option<&Stats>) -> Html {
    html! {
        @for &(stat, amount) in mods {
            @let amount = amount * factor;
            li.change .loss[amount < 0.0] {
                (icon(stat_key(stat)))
                span { b { (signed(amount)) (stat.unit()) } " " (stat.name()) }
                @if let Some(stats) = stats { small { (before_and_after(stat, amount, stats)) } }
            }
        }
    }
}

pub fn before_and_after(stat: Stat, amount: f32, stats: &Stats) -> Html {
    let mut after = *stats;
    after[stat] += amount;
    // Cards are narrow, and one unit is enough for both numbers.
    let before = reading(stat, stats);
    let before = before.strip_suffix(stat.unit()).unwrap_or(&before);
    html! { (before) " \u{2192} " (reading(stat, &after)) }
}

pub fn sin_line(sin: i32) -> Html {
    html! {
        @if sin != 0 {
            li.change.sin .loss[sin > 0] {
                (icon("sin"))
                span { b { (signed(sin as f32)) } " Sin" }
            }
        }
    }
}

pub const fn tier_class(tier: Tier) -> &'static str {
    match tier {
        Tier::Clay => "tier-0",
        Tier::Faience => "tier-1",
        Tier::Gold => "tier-2",
        Tier::Divine => "tier-3",
        Tier::Boon => "tier-4",
    }
}

/// Rarity in the words of the interface. The code names them after materials.
pub const fn tier_name(tier: Tier) -> &'static str {
    match tier {
        Tier::Clay => "Common",
        Tier::Faience => "Uncommon",
        Tier::Gold => "Rare",
        Tier::Divine => "Legendary",
        Tier::Boon => "Gift of a god",
    }
}

pub fn rank_class(rank: u8) -> &'static str {
    ["tier-0", "tier-1", "tier-2", "tier-3"][usize::from(rank.min(3))]
}

/// Everything a relic does, as list items.
pub fn relic_lines(def: &RelicDef, factor: f32, stats: Option<&Stats>) -> Html {
    html! {
        @if let Some(power) = def.power { li.power { (power.text()) } }
        (change_lines(def.mods, factor, stats))
        (sin_line(def.sin))
    }
}

/// The Nameless draws more from every relic.
pub fn relic_factor(run: &Run) -> f32 {
    if run.hero.def().gift == Gift::Unnamed { 1.5 } else { 1.0 }
}

/// Damage per second and the stat that raises it: what a player compares first.
pub fn weapon_power(held: Held, stats: &Stats) -> Html {
    let def = held.weapon.def();
    html! {
        p.dps {
            (icon(stat_key(def.school)))
            b { (plain(def.damage_per_second(held.rank, stats).round())) }
            span { "damage " em { "per second" } }
        }
    }
}

/// The finer numbers of a weapon.
pub fn weapon_lines(held: Held, stats: &Stats) -> Html {
    let def = held.weapon.def();
    let rank = usize::from(held.rank);
    let damage = def.damage[rank] * stats.power(def.school);
    let wait = def.cooldown[rank] / stats.attack_speed_factor();
    let critical = (def.crit + stats[Stat::Critical]).clamp(0.0, 100.0);
    let range = def.range * stats.range_factor();
    let stolen = def.life_steal + stats[Stat::LifeSteal];
    let count = match def.pattern {
        Pattern::Volley { count, gamble: true, .. } => format!("1 to {} \u{d7} ", count[rank]),
        Pattern::Volley { count, .. }
        | Pattern::Boomerang { count, .. }
        | Pattern::Orbit { count, .. }
        | Pattern::Servant { count, .. }
            if count[rank] > 1 =>
        {
            format!("{} \u{d7} ", count[rank])
        }
        _ => String::new(),
    };
    html! {
        dl.numbers {
            div { dt { (def.school.name()) } dd { (count) (plain(damage)) " damage" } }
            div { dt { "Attacks" } dd { "every " (format!("{wait:.2}")) " s" } }
            div { dt { "Critical" } dd { (plain(critical)) "%" } }
            div { dt { "Range" } dd { (plain(range.round())) } }
            @if stolen > 0.0 {
                div { dt { "Heals" } dd { (plain(stolen)) (Stat::LifeSteal.unit()) } }
            }
            @match def.pattern {
                Pattern::Chain { jumps } => div { dt { "Jumps" } dd { (jumps[rank]) " more enemies" } },
                Pattern::Volley { pierce, .. } if (1..50).contains(&pierce[rank]) => {
                    div { dt { "Goes through" } dd { (pierce[rank]) } }
                }
                _ => {},
            }
            @match def.inflict {
                Some(Inflict::Burn(_)) => div { dt { "Also" } dd { "burns" } },
                Some(Inflict::Slow(..)) => div { dt { "Also" } dd { "slows" } },
                Some(Inflict::Poison(_)) => div { dt { "Also" } dd { "poisons" } },
                None => {},
            }
        }
    }
}

/// What two or more weapons of a god grant.
pub fn set_line(god: God, count: u8) -> Html {
    let def = god.def();
    let steps = f32::from(count.max(2) - 1);
    let parts: Vec<String> = def
        .bonus
        .iter()
        .map(|(stat, amount)| format!("{}{} {}", signed(amount * steps), stat.unit(), stat.name()))
        .collect();
    let parts = parts.join(", ");
    html! {
        p.set .on[count > 1] {
            @if count > 1 {
                (count) " weapons of " (def.name) ": " (parts)
            } @else {
                "2 weapons of " (def.name) ": " (parts)
            }
        }
    }
}

const GROUPS: [(&str, &[Stat]); 3] = [
    (
        "Staying alive",
        &[Stat::Health, Stat::Regeneration, Stat::Armor, Stat::Dodge, Stat::LifeSteal],
    ),
    (
        "Dealing damage",
        &[Stat::Strength, Stat::Magic, Stat::AttackSpeed, Stat::Critical, Stat::Range],
    ),
    ("Everything else", &[Stat::Speed, Stat::Luck]),
];

/// What the current value means, in a few words.
fn meaning(stat: Stat, stats: &Stats) -> String {
    match stat {
        Stat::Armor if stats[stat] == 0.0 => "makes hits hurt less".into(),
        Stat::Dodge if stats[stat] == 0.0 => "chance that a hit misses you".into(),
        Stat::LifeSteal => "heals you with every hit".into(),
        Stat::Health => "damage you can take".into(),
        Stat::Regeneration if stats.regeneration_rate() <= 0.0 => "no healing over time".into(),
        Stat::Regeneration => "heals you every second".into(),
        Stat::Armor => {
            let change = (stats.damage_taken() - 1.0) * 100.0;
            if change > 0.5 {
                format!("hits hurt {}% more", plain(change.round()))
            } else {
                format!("hits hurt {}% less", plain(-change.round()))
            }
        }
        Stat::Dodge => {
            format!("{}% of hits miss you", plain((stats.dodge_chance() * 100.0).round()))
        }
        Stat::Strength => "damage of Strength weapons".into(),
        Stat::Magic => "damage of Magic weapons".into(),
        Stat::AttackSpeed => "how often you attack".into(),
        Stat::Critical => "chance of double damage".into(),
        Stat::Range => "how far you hit".into(),
        Stat::Speed => "how fast you walk".into(),
        Stat::Luck => "gold, chests and rare items".into(),
    }
}

/// All stats in three groups. Every line says what its number does.
pub fn stat_panel(run: &Run) -> Html {
    let stats = run.stats();
    html! {
        aside.stats.glass aria-label="Your stats" {
            h2 { "Stats" }
            @for (title, group) in GROUPS {
                div {
                    h3 { (title) }
                    ul {
                        @for &stat in group {
                            @let value = stats[stat];
                            // Every mummy has some health and heals a little.
                            @let basic = matches!(stat, Stat::Health | Stat::Regeneration);
                            @let neutral = !basic && value == 0.0;
                            li .neutral[neutral] .loss[value < 0.0] {
                                (icon(stat_key(stat)))
                                span { (stat.name()) small { (meaning(stat, &stats)) } }
                                b { (reading(stat, &stats)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The relics a mummy holds, as small tiles with a tooltip.
pub fn relic_shelf(run: &Run) -> Html {
    let factor = relic_factor(run);
    html! {
        section.shelf.glass aria-label="Your relics" {
            h2 { "Relics " small { (run.relics.iter().map(|owned| u32::from(owned.count)).sum::<u32>()) } }
            @if run.relics.is_empty() { p.faint { "You have none yet." } }
            ul {
                @for owned in &run.relics {
                    @let def = owned.relic.def();
                    li.tile.(tier_class(def.tier)) data-tip="" tabindex="0" {
                        (glyph(def.glyph))
                        @if owned.count > 1 { span.count { (owned.count) } }
                        span.sr { (def.name) }
                        template {
                            h3 { (def.name) }
                            ul.lines { (relic_lines(def, factor, None)) }
                        }
                    }
                }
            }
        }
    }
}

/// The drawing of a foe.
pub fn portrait(kind: FoeKind) -> Html {
    match kind {
        FoeKind::Apep => figure("bosses", "apep_head", false),
        _ => figure(if kind.def().boss { "bosses" } else { "foes" }, &file_name(kind), false),
    }
}

/// The twelve hours as a path: where the player is, and what comes.
pub fn trail(run: &Run) -> Html {
    // The hour in which a mummy dies is not done.
    let fell = run.stage == Stage::Over(false);
    let done = if fell { run.hour.saturating_sub(1) } else { run.hour };
    html! {
        ol.trail .fell[fell] aria-label=(format!("{done} of {LAST_HOUR} hours are done")) {
            @for number in 1..=LAST_HOUR {
                li .done[number <= done] .now[number == done + 1] {
                    span { (number) }
                    @if WEIGHINGS.contains(&number) { i { (icon("feather")) } }
                }
            }
        }
    }
}

/// Progress and purse, on top of every page between the hours.
pub fn run_bar(run: &Run) -> Html {
    html! {
        div.runbar.glass {
            (trail(run))
            p.sins title="Sin" { (icon("sin")) b { (run.sin) } span.sr { " sin" } }
            p.purse { (gold(run.gold)) }
            button.round type="button" aria-label="Menu" data-key="menu"
                data-do=(order(Command::Open(Page::Menu))) { (icon("menu")) }
        }
    }
}
