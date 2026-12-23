//! The flow of a night, driven only through the public interface.

use duat_core::Vec2;
use duat_core::content::heroes::HeroId;
use duat_core::content::weapons::WeaponId;
use duat_core::run::{Action, Refusal, Run, Stage, Verdict};
use duat_core::stats::Stat;
use duat_core::world::{Held, Input};

/// Walks in a circle, which keeps a mummy alive for the first hours.
fn walk(step: u32) -> Input {
    Input { steer: Vec2::from_angle(step as f32 * 0.02), step: step.is_multiple_of(200) }
}

/// Plays until the run needs a choice.
fn play_hour(run: &mut Run) {
    let mut step = 0;
    while run.stage == Stage::Hour {
        run.tick(walk(step));
        step += 1;
    }
}

/// Takes the first option everywhere until the market opens.
fn reach_market(run: &mut Run) {
    loop {
        let action = match &run.stage {
            Stage::Market(_) | Stage::Over(_) => return,
            Stage::Hour => {
                play_hour(run);
                continue;
            }
            Stage::Rites { .. } => Action::TakeRite(0),
            Stage::Chest(_) => Action::KeepRelic,
            Stage::Judgement(Verdict::Justified(_)) => Action::TakeBoon(0),
            Stage::Judgement(Verdict::TooHeavy) => Action::AcceptVerdict,
        };
        run.act(action).unwrap();
    }
}

/// The first seed whose first hour this clumsy walker survives.
fn run_at_market() -> Run {
    (0..50)
        .map(|seed| {
            let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, seed);
            reach_market(&mut run);
            run
        })
        .find(|run| matches!(run.stage, Stage::Market(_)))
        .expect("the first hour can be survived")
}

fn text(run: &Run) -> String {
    serde_json::to_string(run).unwrap()
}

#[test]
fn the_same_seed_gives_the_same_night() {
    let mut nights = [7, 7, 8].map(|seed| {
        let mut run = Run::new(HeroId::Merit, WeaponId::EmberCenser, 2, seed);
        play_hour(&mut run);
        text(&run)
    });
    assert_eq!(nights[0], nights[1]);
    nights.sort();
    assert_ne!(nights[0], nights[2], "a different seed must change the night");
}

#[test]
fn a_saved_night_continues_as_if_it_was_never_stored() {
    let mut run = run_at_market();
    let mut loaded: Run = serde_json::from_str(&text(&run)).unwrap();
    for run in [&mut run, &mut loaded] {
        run.act(Action::Depart).unwrap();
        play_hour(run);
    }
    assert_eq!(text(&run), text(&loaded));
}

#[test]
fn a_save_from_the_middle_of_an_hour_restarts_that_hour() {
    let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, 3);
    for step in 0..120 {
        run.tick(walk(step));
    }
    let mut loaded: Run = serde_json::from_str(&text(&run)).unwrap();
    assert!(loaded.world.is_none());
    loaded.resume();
    let world = loaded.world.as_ref().expect("the hour starts again");
    assert_eq!((world.hour, world.time), (1, 0.0));
}

#[test]
fn the_ferryman_gives_no_credit() {
    let mut run = run_at_market();
    run.deben = 0;
    let before = text(&run);
    assert_eq!(run.act(Action::Buy(0)), Err(Refusal::TooPoor));
    assert_eq!(run.act(Action::CallWares), Err(Refusal::TooPoor));
    assert_eq!(run.act(Action::Inscribe(0)), Err(Refusal::TooPoor));
    assert_eq!(run.act(Action::Buy(99)), Err(Refusal::NoSuchThing));
    assert_eq!(run.act(Action::TakeRite(0)), Err(Refusal::WrongStage));
    assert_eq!(text(&run), before, "a refused action must not change the run");
}

#[test]
fn buying_and_inscribing_cost_what_the_market_says() {
    let mut run = run_at_market();
    run.deben = 1000;
    let Stage::Market(market) = run.stage.clone() else { unreachable!() };
    let price = run.price_of(market.wares[0].goods);
    run.act(Action::Buy(0)).unwrap();
    assert_eq!(run.deben, 1000 - price);
    assert_eq!(run.act(Action::Buy(0)), Err(Refusal::NoSuchThing), "it is sold");

    let before = run.deben;
    let rank = run.arms[0].rank;
    let price = run.inscribe_price(0).unwrap();
    run.act(Action::Inscribe(0)).unwrap();
    assert_eq!((run.arms[0].rank, run.deben), (rank + 1, before - price));

    run.arms[0].rank = 3;
    assert_eq!(run.act(Action::Inscribe(0)), Err(Refusal::AlreadyBest));
}

#[test]
fn locked_wares_survive_a_call_and_the_next_hour() {
    let mut run = run_at_market();
    run.deben = 100;
    let Stage::Market(market) = run.stage.clone() else { unreachable!() };
    let wanted = market.wares[2].goods;
    run.act(Action::Lock(2)).unwrap();
    run.act(Action::CallWares).unwrap();
    let Stage::Market(market) = run.stage.clone() else { unreachable!() };
    assert_eq!(market.wares[0].goods, wanted);
    assert_eq!(market.wares.len(), 4);

    // The walker may fall in hour two. The ware must be there if it does not.
    run.act(Action::Depart).unwrap();
    reach_market(&mut run);
    if let Stage::Market(market) = &run.stage {
        assert_eq!(market.wares[0].goods, wanted);
    }
}

#[test]
fn weapons_of_one_god_earn_favour_and_lose_it_when_sold() {
    let mut run = run_at_market();
    run.arms = vec![Held { weapon: WeaponId::Khopesh, rank: 0 }];
    let alone = run.stats()[Stat::Might];
    run.arms.push(Held { weapon: WeaponId::LionessClaws, rank: 0 });
    let favoured = run.stats()[Stat::Might];
    assert!(favoured > alone);
    let (deben, value) = (run.deben, run.sell_value(1));
    run.act(Action::Sell(1)).unwrap();
    assert!((run.stats()[Stat::Might] - alone).abs() < 1e-4);
    assert_eq!(run.deben, deben + value);
}

#[test]
fn every_strip_holds_one_weapon() {
    let mut run = run_at_market();
    while run.has_free_strip() {
        run.arms.push(Held { weapon: WeaponId::ReedPen, rank: 0 });
    }
    assert_eq!(run.arms.len(), usize::from(run.strips()));
    let goods = duat_core::run::Goods::Weapon(Held { weapon: WeaponId::Khopesh, rank: 0 });
    assert_eq!(run.refusal_for(goods), Some(Refusal::NoFreeStrip));
}

#[test]
fn a_heavy_heart_brings_ammit_and_a_light_one_brings_boons() {
    for (heart, heavy) in [(0, false), (9, true)] {
        let run = (0..80).find_map(|seed| {
            let mut run = Run::new(HeroId::Ankhu, WeaponId::Khopesh, 0, seed);
            // Strong enough to walk through the first three hours.
            run.rites[Stat::Ward] = 400.0;
            run.rites[Stat::Linen] = 400.0;
            loop {
                match &run.stage {
                    Stage::Judgement(_) => return Some(run),
                    Stage::Over(_) => return None,
                    Stage::Hour => play_hour(&mut run),
                    Stage::Rites { .. } => run.act(Action::TakeRite(0)).unwrap(),
                    Stage::Chest(_) => run.act(Action::MeltRelic).unwrap(),
                    Stage::Market(_) => {
                        run.heart = heart;
                        run.act(Action::Depart).unwrap();
                    }
                }
            }
        });
        let mut run = run.expect("a mummy this tough reaches the scales");
        assert_eq!(run.hour, 3);
        match run.stage.clone() {
            Stage::Judgement(Verdict::TooHeavy) => {
                assert!(heavy);
                run.act(Action::AcceptVerdict).unwrap();
                assert!(run.ammit_hunts());
            }
            Stage::Judgement(Verdict::Justified(boons)) => {
                assert!(!heavy);
                assert!(boons[0] != boons[1] && boons[1] != boons[2] && boons[0] != boons[2]);
                run.act(Action::TakeBoon(1)).unwrap();
                assert_eq!(run.count_of(boons[1]), 1);
                assert!(!run.ammit_hunts());
            }
            stage => panic!("unexpected {stage:?}"),
        }
        assert!(matches!(run.stage, Stage::Market(_)));
    }
}
