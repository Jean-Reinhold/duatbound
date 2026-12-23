//! Writes the tables of the game as Markdown for `docs/reference.md`. The
//! numbers come from the same tables that the game uses, and a test compares
//! the file with them, so the document cannot go stale.

use std::fmt::Write;

use duat_core::content::difficulties::DIFFICULTIES;
use duat_core::content::foes::{FoeDef, FoeKind};
use duat_core::content::gods::God;
use duat_core::content::heroes::HeroId;
use duat_core::content::hours::{HOURS, WEIGHINGS};
use duat_core::content::jars::{JAR_OPENS_AT, Jar};
use duat_core::content::relics::{RELICS, RelicDef, Tier};
use duat_core::content::weapons::{RANKS, WEAPONS, WeaponDef};
use duat_core::stats::{Mod, Stat, Stats};

/// The whole document.
pub fn reference() -> String {
    let mut text = String::from(
        "# Reference\n\n\
         Every number of the game. This file is generated from the tables in\n\
         [`crates/duat-core/src/content`](../crates/duat-core/src/content). Do not edit it by hand.\n\
         After a change to the tables, run `cargo reference`.\n\n\
         [Stats](#stats) · [Mummies](#mummies) · [Weapons](#weapons) · [Relics](#relics) ·\n\
         [Jars](#jars) · [Hours](#hours) · [Bosses](#bosses) · [Enemies](#enemies) ·\n\
         [Difficulties](#difficulties)\n",
    );
    stats(&mut text);
    mummies(&mut text);
    weapons(&mut text);
    relics(&mut text);
    jars(&mut text);
    hours(&mut text);
    bosses(&mut text);
    enemies(&mut text);
    difficulties(&mut text);
    text
}

/// A line of Markdown. Writing to a string cannot fail.
macro_rules! line {
    ($text:expr) => { $text.push('\n') };
    ($text:expr, $($part:tt)*) => { let _ = writeln!($text, $($part)*); };
}

/// Head of a column of pictures. GitHub shrinks a picture to the width of its
/// column, and spaces that do not break keep the column open.
fn picture_head(pixels: usize) -> String {
    "&nbsp;".repeat(pixels / 4)
}

/// `FalconBow` as `falcon_bow`, the name of its drawing.
fn file_name(id: impl std::fmt::Debug) -> String {
    let mut name = String::new();
    for letter in format!("{id:?}").chars() {
        if letter.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(letter.to_lowercase());
    }
    name
}

/// `+5% Strength, −2 Armor`
fn mods(mods: &[Mod]) -> String {
    let parts: Vec<String> = mods
        .iter()
        .map(|&(stat, amount)| {
            let sign = if amount < 0.0 { '−' } else { '+' };
            format!("{sign}{}{} {}", amount.abs(), stat.unit(), stat.name())
        })
        .collect();
    parts.join(", ")
}

fn stats(text: &mut String) {
    line!(text, "\n## Stats\n");
    line!(text, "| Stat | What it does |\n| --- | --- |");
    for stat in Stat::ALL {
        line!(text, "| **{}** | {} |", stat.name(), stat.help());
    }
}

fn mummies(text: &mut String) {
    line!(text, "\n## Mummies\n");
    let head = picture_head(64);
    line!(text, "| {head} | Mummy | Special | Compared with others | Slots | Unlock |");
    line!(text, "| --- | --- | --- | --- | ---: | --- |");
    for &hero in HeroId::ALL {
        let def = hero.def();
        let sin =
            if def.sin > 0 { format!(", starts with {} Sin", def.sin) } else { String::new() };
        let unlock = def.unlock.text();
        line!(
            text,
            "| <img src=\"media/heroes/{}.webp\" width=\"64\" alt=\"\"> | **{}**<br>{} | {} | {}{sin} | {} | {} |",
            file_name(hero),
            def.name,
            def.title,
            def.gift_text,
            mods(def.mods),
            def.slots,
            if unlock.is_empty() { "From the start" } else { &unlock },
        );
    }
    line!(text, "\nStarting weapons:\n");
    for &hero in HeroId::ALL {
        let def = hero.def();
        let arms: Vec<&str> = def.arms.iter().map(|weapon| weapon.def().name).collect();
        line!(text, "- **{}:** {}", def.name, arms.join(", "));
    }
}

fn weapons(text: &mut String) {
    line!(text, "\n## Weapons\n");
    line!(
        text,
        "A weapon has four ranks. Damage per second counts one target and no stats. Weapons that\n\
         hit crowds do more. Every weapon belongs to a god. The second and every further weapon of\n\
         the same god adds the bonus of that god.\n"
    );
    let head = picture_head(40);
    line!(
        text,
        "| {head} | Weapon | Scales with | Damage, rank I to IV | Damage per second | Range | Price |"
    );
    line!(text, "| --- | --- | --- | --- | --- | ---: | ---: |");
    let bare = Stats::default();
    for &god in God::ALL {
        let def = god.def();
        line!(
            text,
            "| {} | **{}**, {} | | Bonus: {} | | | |",
            def.glyph,
            def.name,
            def.domain,
            mods(def.bonus)
        );
        for weapon in WEAPONS.iter().filter(|weapon| weapon.god == god) {
            weapon_row(text, weapon, &bare);
        }
    }
}

fn weapon_row(text: &mut String, weapon: &WeaponDef, bare: &Stats) {
    let damage: Vec<String> = weapon.damage.iter().map(ToString::to_string).collect();
    let rates: Vec<String> = (0..RANKS as u8)
        .map(|rank| format!("{:.0}", weapon.damage_per_second(rank, bare)))
        .collect();
    line!(
        text,
        "| <img src=\"media/weapons/{}.webp\" width=\"40\" alt=\"\"> | {}<br><sub>{}</sub> | {} | {} | {} | {} | {} |",
        file_name(weapon.id),
        weapon.name,
        weapon.blurb,
        weapon.school.name(),
        damage.join(" / "),
        rates.join(" / "),
        weapon.range,
        weapon.price,
    );
}

fn relics(text: &mut String) {
    line!(text, "\n## Relics\n");
    line!(
        text,
        "Prices are those of the first hour. They rise by 14% with every hour. The signs are real\n\
         hieroglyphs. If your device has no font for them, look at the shop in the game.\n"
    );
    let tiers = [
        (Tier::Clay, "Common"),
        (Tier::Faience, "Uncommon"),
        (Tier::Gold, "Rare"),
        (Tier::Divine, "Legendary"),
        (Tier::Boon, "Gifts of the gods, only after a judgement"),
    ];
    for (tier, title) in tiers {
        line!(text, "### {title}\n");
        line!(text, "| | Relic | Effect | Sin | Price |\n| --- | --- | --- | ---: | ---: |");
        for relic in RELICS.iter().filter(|relic| relic.tier == tier) {
            relic_row(text, relic);
        }
        line!(text);
    }
}

fn relic_row(text: &mut String, relic: &RelicDef) {
    let mut effect = mods(relic.mods);
    if let Some(power) = relic.power {
        if !effect.is_empty() {
            effect.push_str(". ");
        }
        effect.push_str(power.text());
    }
    let sin = match relic.sin {
        0 => String::new(),
        sin if sin < 0 => format!("−{}", -sin),
        sin => format!("+{sin}"),
    };
    let price = if relic.tier == Tier::Boon { "—".to_owned() } else { relic.price.to_string() };
    line!(text, "| {} | {} | {effect} | {sin} | {price} |", relic.glyph, relic.name);
}

fn jars(text: &mut String) {
    let [first, second] = JAR_OPENS_AT;
    line!(text, "## Jars\n");
    line!(
        text,
        "Every level-up fills one of the four jars. A jar grants its first power at {first} level-ups\n\
         and its second at {second}.\n"
    );
    line!(text, "| | Jar | Stats | At {first} | At {second} |\n| --- | --- | --- | --- | --- |");
    for &jar in Jar::ALL {
        let def = jar.def();
        let stats: Vec<&str> = def.stats.iter().map(|stat| stat.name()).collect();
        line!(
            text,
            "| {} | **{}**, guarded by {} | {} | {} | {} |",
            def.glyph,
            def.name,
            def.guardian,
            stats.join(", "),
            def.powers[0],
            def.powers[1]
        );
    }
}

fn hours(text: &mut String) {
    line!(text, "\n## Hours\n");
    line!(text, "After hours marked with a feather, the heart is weighed.\n");
    line!(text, "| Hour | Name | Countdown | Special | Boss |\n| ---: | --- | ---: | --- | --- |");
    for (index, hour) in HOURS.iter().enumerate() {
        let number = index as u8 + 1;
        let feather = if WEIGHINGS.contains(&number) { " 🪶" } else { "" };
        line!(
            text,
            "| {number}{feather} | **{}**<br>{} | {} s | {} | {} |",
            hour.name,
            hour.line,
            hour.seconds,
            hour.omen.map_or("", duat_core::content::hours::Omen::text),
            hour.boss.def().name
        );
    }
}

/// Health and damage of a foe in the hour in which the player meets it.
fn strength(def: &FoeDef, hour: u8) -> (f32, f32) {
    use duat_core::content::hours::{damage_scale, life_scale};
    (def.life * life_scale(hour), def.damage * damage_scale(hour))
}

fn bosses(text: &mut String) {
    line!(text, "\n## Bosses\n");
    line!(
        text,
        "Health and damage are those of the hour of the boss on the first difficulty. How each one\n\
         fights, and what to do about it, is in the [boss guide](bosses.md).\n"
    );
    line!(text, "| Hour | Boss | Health | Damage |\n| ---: | --- | ---: | ---: |");
    for (index, hour) in HOURS.iter().enumerate() {
        let number = index as u8 + 1;
        let def = hour.boss.def();
        let (life, damage) = strength(def, number);
        line!(text, "| {number} | **{}**<br>{} | {life:.0} | {damage:.0} |", def.name, def.lore);
    }
    let ammit = FoeKind::Ammit.def();
    let (life, damage) = strength(ammit, 4);
    line!(
        text,
        "| 4, 7, 10 | **{}**<br>{} | {life:.0} in hour 4 | {damage:.0} in hour 4 |",
        ammit.name,
        ammit.lore
    );
}

fn enemies(text: &mut String) {
    line!(text, "\n## Enemies\n");
    line!(text, "Health and damage are those of the first hour in which the enemy appears.\n");
    let head = picture_head(56);
    line!(text, "| {head} | Enemy | First hour | Health | Damage | Speed |");
    line!(text, "| --- | --- | ---: | ---: | ---: | ---: |");
    for &kind in FoeKind::ALL.iter().filter(|kind| !kind.def().boss) {
        let def = kind.def();
        let first = HOURS.iter().position(|hour| hour.foes.iter().any(|(foe, _)| *foe == kind));
        let Some(first) = first.map(|index| index as u8 + 1) else { continue };
        let (life, damage) = strength(def, first);
        line!(
            text,
            "| <img src=\"media/foes/{}.webp\" width=\"56\" alt=\"\"> | **{}**<br>{} | {first} | {life:.0} | {damage:.0} | {} |",
            file_name(kind),
            def.name,
            def.lore,
            def.speed
        );
    }
    line!(
        text,
        "\nA golden enemy has 7 times the health and 1.4 times the damage. It always drops a chest."
    );
}

fn difficulties(text: &mut String) {
    line!(text, "\n## Difficulties\n");
    line!(text, "A win opens the next one.\n");
    line!(
        text,
        "| Difficulty | Health | Damage | Speed | Enemies | Golden enemies | Bosses rest |"
    );
    line!(text, "| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    let percent = |factor: f32| format!("{:.0}%", factor * 100.0);
    for level in &DIFFICULTIES {
        line!(
            text,
            "| **{}** | {} | {} | {} | {} | +{} | {} |",
            level.name,
            percent(level.foe_life),
            percent(level.foe_damage),
            percent(level.foe_speed),
            percent(level.spawn_rate),
            level.extra_elites,
            percent(level.boss_patience)
        );
    }
}
