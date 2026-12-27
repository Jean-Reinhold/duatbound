//! Where health comes back from: time, and hits.

use duat_core::content::heroes::HeroId;
use duat_core::content::jars::{Jar, LevelUp};
use duat_core::content::relics::Power;
use duat_core::content::weapons::WeaponId;
use duat_core::rng::Rng;
use duat_core::run::{Run, Stage};
use duat_core::stats::{Mod, Stat, Stats};
use duat_core::world::{Event, Healing, Held, HitKind, Input, Loadout, STEPS_PER_SECOND, World};

/// A wounded mummy in the ninth hour. Nothing there can kill it or heal it in full.
fn wounded(mods: &[Mod]) -> World {
    let mut stats = Stats::of(&[(Stat::Health, 1e6)]);
    stats.add(mods, 1.0);
    let load = Loadout {
        hero: HeroId::Ankhu,
        stats,
        arms: vec![Held { weapon: WeaponId::Sistrum, rank: 3 }; 4],
        powers: [0; Power::COUNT],
        jar_powers: [0; 4],
        lives: 0,
    };
    let mut world = World::new(9, 0, load, false, Rng::new(3));
    world.player.health = 5e5;
    world
}

fn hits(world: &World) -> f32 {
    let of_weapon = |event: &&Event| {
        matches!(event, Event::Struck { kind: HitKind::Blow | HitKind::Critical, .. })
    };
    world.events.iter().filter(of_weapon).count() as f32
}

#[test]
fn every_mummy_heals_a_little_every_second() {
    for (bonus, wanted) in [(0.0, 0.2), (0.5, 0.7)] {
        let mut world = wounded(&[(Stat::Regeneration, bonus)]);
        for _ in 0..10 * STEPS_PER_SECOND {
            world.step(Input::default());
        }
        let healed = world.gains.healed[Healing::Regeneration as usize];
        assert!((healed - wanted * 10.0).abs() < 0.4, "{healed} in ten seconds with {bonus}");
    }
}

#[test]
fn the_unravelled_never_regenerates() {
    let mut run = Run::new(HeroId::Djau, WeaponId::Khopesh, 0, 1);
    run.learned[Stat::Regeneration] = 5.0;
    assert_eq!(run.stats().regeneration_rate(), 0.0);
}

#[test]
fn life_steal_heals_with_every_hit_but_a_crowd_does_not_make_immortal() {
    let mut world = wounded(&[(Stat::LifeSteal, 0.5)]);
    let mut all = 0.0;
    for _ in 0..30 * STEPS_PER_SECOND {
        world.step(Input::default());
        let now = hits(&world);
        if all == 0.0 && now > 0.0 {
            let healed = world.gains.healed[Healing::LifeSteal as usize];
            assert!((healed - 0.5 * now.min(4.0)).abs() < 1e-3, "{healed} from {now} hits");
        }
        all += now;
    }
    let counted = world.gains.healed[Healing::LifeSteal as usize] / 0.5;
    assert!(all > 240.0, "only {all} hits, which is no crowd");
    // Four in a second, and four more that were saved up before the first hit.
    assert!(counted > 60.0 && counted <= 124.0, "{counted} of {all} hits healed");
}

#[test]
fn a_run_of_the_first_version_gets_the_new_units_once() {
    let card = LevelUp { jar: Jar::Imsety, stat: Stat::Regeneration, amount: 5.0, tier: 2 };
    let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, 1);
    run.learned =
        Stats::of(&[(Stat::Regeneration, 10.0), (Stat::LifeSteal, 6.0), (Stat::Health, 9.0)]);
    run.stage = Stage::LevelUp { cards: [card; 4], rerolls: 0 };
    // That version did not write the units.
    let mut stored = serde_json::to_value(&run).unwrap();
    stored.as_object_mut().unwrap().remove("units").expect("a new run has units");
    let mut loaded: Run = serde_json::from_value(stored).unwrap();
    for _ in 0..2 {
        loaded.renew();
        let text = serde_json::to_string(&loaded).unwrap();
        loaded = serde_json::from_str(&text).unwrap();
    }
    for (stat, wanted) in [(Stat::Regeneration, 1.0), (Stat::LifeSteal, 0.3), (Stat::Health, 9.0)] {
        assert!((loaded.learned[stat] - wanted).abs() < 1e-4, "{stat:?}: {}", loaded.learned[stat]);
    }
    let Stage::LevelUp { cards, .. } = loaded.stage else { panic!("{:?}", loaded.stage) };
    assert!((cards[0].amount - 0.5).abs() < 1e-4);
}
