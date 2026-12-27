//! Makes the choices between the hours: level-ups, relics, boons and items.

use duat_core::content::relics::{Power, RelicId};
use duat_core::content::weapons::Pattern;
use duat_core::run::{Action, Goods, Run, Stage, Verdict};
use duat_core::stats::{Mod, Stat};

/// Takes one action in the current stage.
pub fn choose(run: &mut Run) {
    let action = match &run.stage {
        Stage::LevelUp { cards, .. } => {
            let scores = cards.map(|card| worth(run, &[(card.stat, card.amount)]));
            Action::TakeLevelUp(best(&scores))
        }
        Stage::Chest(relic) => {
            if relic_worth(run, *relic) > 4.0 {
                Action::TakeRelic
            } else {
                Action::SellRelic
            }
        }
        Stage::Judgement(Verdict::Justified(boons)) => {
            Action::TakeBoon(best(&boons.map(|boon| relic_worth(run, boon))))
        }
        Stage::Judgement(Verdict::Guilty) => Action::AcceptVerdict,
        Stage::Market(_) => shop(run),
        Stage::Hour | Stage::Over(_) => return,
    };
    // A refusal here would repeat for ever, so it must be loud.
    if let Err(refusal) = run.act(action) {
        panic!("the bot was refused {action:?}: {}", refusal.text());
    }
}

fn best(scores: &[f32]) -> usize {
    (0..scores.len()).max_by(|&a, &b| scores[a].total_cmp(&scores[b])).unwrap_or(0)
}

fn shop(run: &Run) -> Action {
    let Stage::Market(market) = &run.stage else { return Action::Depart };
    let mut options: Vec<(f32, Action, i32)> = Vec::new();
    for (index, ware) in market.wares.iter().enumerate() {
        if ware.sold || run.refusal_for(ware.goods).is_some() {
            continue;
        }
        let price = run.price_of(ware.goods);
        let value = match ware.goods {
            Goods::Relic(relic) => relic_worth(run, relic),
            Goods::Weapon(held) => {
                let god = f32::from(run.devotion(held.weapon.def().god));
                16.0 + 9.0 * f32::from(held.rank) + 4.0 * god
            }
        };
        options.push((value / price as f32, Action::Buy(index), price));
    }
    for slot in 0..run.arms.len() {
        if let Some(price) = run.upgrade_price(slot) {
            let value = 15.0 + 9.0 * f32::from(run.arms[slot].rank);
            options.push((value / price as f32, Action::Upgrade(slot), price));
        }
    }
    let affordable = options
        .iter()
        .filter(|(value, _, price)| *price <= run.gold && *value > 0.28)
        .max_by(|(a, ..), (b, ..)| a.total_cmp(b));
    if let Some((_, action, _)) = affordable {
        return *action;
    }
    let call = run.ware_reroll_price();
    if run.gold > call + 18 + 3 * i32::from(run.hour) && market.rerolls < 6 {
        return Action::RerollWares;
    }
    Action::Depart
}

fn relic_worth(run: &Run, relic: RelicId) -> f32 {
    let def = relic.def();
    let power = match def.power {
        None => 0.0,
        Some(Power::ExtraSlot) => 26.0,
        Some(Power::SecondLife) => 34.0,
        Some(Power::RaiseAll) => 14.0 * run.arms.len() as f32,
        Some(Power::Windfall) => 9.0,
        Some(Power::Harvest | Power::Interest) => 26.0 - 2.0 * f32::from(run.hour),
        Some(Power::GateBonus | Power::ExtraLevelUp) => 40.0 - 2.0 * f32::from(run.hour),
        Some(Power::BossBane | Power::Tempest | Power::FallenStar) => 20.0,
        Some(_) => 11.0,
    };
    worth(run, def.mods) + power - 3.0 * def.sin as f32
}

/// Value of stats for this mummy, in the worth of about one gold each.
fn worth(run: &Run, mods: &[Mod]) -> f32 {
    let arms = run.arms.len().max(1) as f32;
    let share = |stat: Stat| {
        run.arms.iter().filter(|held| held.weapon.def().school == stat).count() as f32 / arms
    };
    let ranged = run
        .arms
        .iter()
        .filter(|held| !matches!(held.weapon.def().pattern, Pattern::Servant { .. }))
        .count() as f32
        / arms;
    mods.iter()
        .map(|&(stat, amount)| {
            let each = match stat {
                Stat::Health => 1.7,
                Stat::Regeneration => 22.0,
                Stat::Armor => 3.0,
                Stat::Dodge => 1.6,
                Stat::Speed => 1.1,
                Stat::Strength => 0.15 + 1.4 * share(Stat::Strength),
                Stat::Magic => 0.2 + 1.2 * share(Stat::Magic),
                Stat::AttackSpeed => 1.4,
                Stat::Critical => 1.2,
                Stat::Range => 0.7 * ranged,
                Stat::LifeSteal => 45.0,
                Stat::Luck => 0.9 - 0.06 * f32::from(run.hour),
            };
            each * amount
        })
        .sum()
}
