//! The tables are edited by hand. These tests catch the slips.

use std::collections::HashSet;

use duat_core::content::foes::{FOES, FoeKind, MAX_RADIUS};
use duat_core::content::gods::{GODS, God};
use duat_core::content::heroes::{HEROES, HeroId};
use duat_core::content::hours::{HOURS, WEIGHINGS};
use duat_core::content::jars::{JARS, Jar};
use duat_core::content::relics::{RELICS, RelicId, Tier};
use duat_core::content::weapons::{Pattern, WEAPONS, WeaponId};
use duat_core::stats::Stat;

fn is_hieroglyph(glyph: char) -> bool {
    ('\u{13000}'..='\u{1342F}').contains(&glyph)
}

#[test]
fn every_definition_sits_at_its_own_index() {
    assert!(WeaponId::ALL.iter().all(|&id| WEAPONS[id as usize].id == id));
    assert!(RelicId::ALL.iter().all(|&id| RELICS[id as usize].id == id));
    assert!(FoeKind::ALL.iter().all(|&id| FOES[id as usize].id == id));
    assert!(HeroId::ALL.iter().all(|&id| HEROES[id as usize].id == id));
    assert!(God::ALL.iter().all(|&id| GODS[id as usize].id == id));
    assert!(Jar::ALL.iter().all(|&id| JARS[id as usize].id == id));
}

#[test]
fn names_are_unique_and_icons_are_hieroglyphs() {
    let mut names = HashSet::new();
    for relic in &RELICS {
        assert!(names.insert(relic.name), "duplicate name {}", relic.name);
        assert!(is_hieroglyph(relic.glyph), "{} has no hieroglyph", relic.name);
        assert!(!relic.mods.is_empty() || relic.power.is_some(), "{} does nothing", relic.name);
    }
    for weapon in &WEAPONS {
        assert!(names.insert(weapon.name), "duplicate name {}", weapon.name);
    }
    assert!(Stat::ALL.iter().all(|stat| is_hieroglyph(stat.glyph())));
}

#[test]
fn weapons_grow_with_every_rank() {
    for weapon in &WEAPONS {
        assert!(matches!(weapon.school, Stat::Might | Stat::Heka), "{}", weapon.name);
        assert!(weapon.damage.is_sorted_by(|a, b| a < b), "{}", weapon.name);
        assert!(weapon.cooldown.is_sorted_by(|a, b| a > b), "{}", weapon.name);
        if let Pattern::Volley { count, pierce, .. } = weapon.pattern {
            assert!(count.is_sorted() && pierce.is_sorted(), "{}", weapon.name);
        }
    }
}

#[test]
fn every_god_has_three_weapons() {
    for &god in God::ALL {
        assert_eq!(WEAPONS.iter().filter(|weapon| weapon.god == god).count(), 3, "{god:?}");
    }
}

#[test]
fn the_four_jars_cover_every_stat_once() {
    let covered: HashSet<Stat> = JARS.iter().flat_map(|jar| jar.stats).collect();
    assert_eq!(covered.len(), Stat::COUNT);
}

#[test]
fn hours_only_name_common_foes_and_real_bosses() {
    for hour in &HOURS {
        assert!(hour.foes.iter().all(|(kind, weight)| !kind.def().boss && *weight > 0.0));
        assert!(hour.boss.is_none_or(|kind| kind.def().boss), "{}", hour.name);
    }
    // Ammit hunts in the hour after a weighing. She must not meet another boss.
    for after in WEIGHINGS {
        assert!(HOURS[usize::from(after)].boss.is_none(), "hour {} has two bosses", after + 1);
    }
}

#[test]
fn grid_margin_covers_the_largest_foe() {
    assert!(FOES.iter().all(|foe| foe.radius <= MAX_RADIUS));
}

#[test]
fn the_market_has_wares_of_every_tier() {
    for tier in [Tier::Clay, Tier::Faience, Tier::Gold, Tier::Divine] {
        assert!(RELICS.iter().filter(|relic| relic.tier == tier).count() >= 6, "{tier:?}");
    }
    assert_eq!(RELICS.iter().filter(|relic| relic.tier == Tier::Boon).count(), 8);
}
