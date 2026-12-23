//! A whole night: hours, and the choices between them.
//!
//! After every hour the run walks through a fixed order of stages: rites for
//! new levels, chests, the weighing of the heart, and the market.

use serde::{Deserialize, Serialize};

use crate::content::gods::God;
use crate::content::heroes::{Gift, HeroId};
use crate::content::hours::{LAST_HOUR, WEIGHINGS};
use crate::content::jars::{Jar, Rite, SEALS_OPEN_AT};
use crate::content::relics::{Power, RELICS, RelicId, Tier};
use crate::content::weapons::{RANKS, WeaponDef, WeaponId};
use crate::rng::Rng;
use crate::stats::{Stat, Stats};
use crate::world::{Held, Input, Loadout, World};

/// Linen strips that no relic can exceed.
pub const MOST_STRIPS: u8 = 6;

/// Weight that Ma'at's feather balances at each weighing.
pub const FEATHER: [i32; 3] = [1, 3, 5];

const WARES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owned {
    pub relic: RelicId,
    pub count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goods {
    Weapon(Held),
    Relic(RelicId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ware {
    pub goods: Goods,
    pub locked: bool,
    pub sold: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Market {
    pub wares: Vec<Ware>,
    /// New wares asked for since the ferryman landed.
    pub calls: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    /// The gods offer three boons.
    Justified([RelicId; 3]),
    /// Ammit hunts in the next hour.
    TooHeavy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage {
    Hour,
    Rites {
        cards: [Rite; 4],
        calls: u8,
    },
    Chest(RelicId),
    Judgement(Verdict),
    Market(Market),
    /// The night is over. `true` is a dawn.
    Over(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    TakeRite(usize),
    /// Pays for four new rites.
    CallRites,
    KeepRelic,
    /// Turns the relic of a chest into deben.
    MeltRelic,
    TakeBoon(usize),
    AcceptVerdict,
    Buy(usize),
    Lock(usize),
    /// Pays for new wares.
    CallWares,
    Inscribe(usize),
    Sell(usize),
    Depart,
    /// Goes on past the dawn, into a second night.
    SailOn,
}

/// Why an action was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    WrongStage,
    NoSuchThing,
    TooPoor,
    NoFreeStrip,
    CannotHold,
    AlreadyBest,
}

impl Refusal {
    pub const fn text(self) -> &'static str {
        match self {
            Self::WrongStage | Self::NoSuchThing => "That is not possible now.",
            Self::TooPoor => "Not enough deben.",
            Self::NoFreeStrip => "No free linen strip. Sell a weapon first.",
            Self::CannotHold => "This mummy cannot hold that weapon.",
            Self::AlreadyBest => "It cannot get any better.",
        }
    }
}

/// Numbers for the last screen and for the chronicle.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub slain: u32,
    pub earned: i32,
    pub most_deben: i32,
    pub linen_lost: f32,
    pub linen_rewrapped: f32,
    pub seconds: f32,
    pub damage: Vec<(WeaponId, f32)>,
    pub ammit_slain: bool,
    /// Least linen left at the end of an hour.
    pub closest_call: Option<u8>,
}

/// What the player still has to go through before the market.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Queue {
    rites: u8,
    chests: u8,
    weighing: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub hero: HeroId,
    pub seal: u8,
    /// The hour being played, or the last one played.
    pub hour: u8,
    pub deben: i32,
    pub level: u16,
    /// Ka gathered toward the next level.
    pub ka: f32,
    pub arms: Vec<Held>,
    pub relics: Vec<Owned>,
    /// Sum of all rites taken.
    pub rites: Stats,
    /// Rites placed in each canopic jar.
    pub jars: [u8; 4],
    pub heart: i32,
    pub lives: u8,
    pub tally: Tally,
    pub stage: Stage,
    queue: Queue,
    ammit_hunts: bool,
    /// Wares the player locked, kept for the next market.
    kept: Vec<Ware>,
    rng: Rng,
    /// The hour in progress. Saves are made between hours, so it is not stored.
    #[serde(skip)]
    pub world: Option<Box<World>>,
}

impl Run {
    pub fn new(hero: HeroId, weapon: WeaponId, seal: u8, seed: u64) -> Self {
        let def = hero.def();
        let mut run = Self {
            hero,
            seal,
            hour: 1,
            deben: 0,
            level: 1,
            ka: 0.0,
            arms: vec![Held { weapon, rank: 0 }],
            relics: Vec::new(),
            rites: Stats::default(),
            jars: [0; 4],
            heart: def.heart,
            lives: if def.gift == Gift::NineLives { 3 } else { 0 },
            tally: Tally::default(),
            stage: Stage::Hour,
            queue: Queue::default(),
            ammit_hunts: false,
            kept: Vec::new(),
            rng: Rng::new(seed),
            world: None,
        };
        run.start_hour();
        run
    }

    /// Ka needed for the next level.
    pub fn ka_needed(&self) -> f32 {
        let level = f32::from(self.level);
        9.0 + 5.5 * level + 0.55 * level * level
    }

    pub fn strips(&self) -> u8 {
        (self.hero.def().strips + self.count_power(Power::ExtraStrip)).min(MOST_STRIPS)
    }

    pub fn has_free_strip(&self) -> bool {
        self.arms.len() < usize::from(self.strips())
    }

    /// Open seals of a jar, zero to two.
    pub fn open_seals(&self, jar: Jar) -> u8 {
        SEALS_OPEN_AT.iter().filter(|&&at| self.jars[jar as usize] >= at).count() as u8
    }

    pub fn count_of(&self, relic: RelicId) -> u8 {
        self.relics.iter().find(|owned| owned.relic == relic).map_or(0, |owned| owned.count)
    }

    fn count_power(&self, power: Power) -> u8 {
        self.relics
            .iter()
            .filter(|owned| owned.relic.def().power == Some(power))
            .map(|owned| owned.count)
            .sum()
    }

    /// Weapons held for a god.
    pub fn devotion(&self, god: God) -> u8 {
        self.arms.iter().filter(|held| held.weapon.def().god == god).count() as u8
    }

    /// All stats, computed from their sources every time.
    pub fn stats(&self) -> Stats {
        let hero = self.hero.def();
        let mut stats = Stats::of(hero.mods);
        stats += self.rites;
        let relic_factor = if hero.gift == Gift::Unnamed { 1.5 } else { 1.0 };
        for owned in &self.relics {
            stats.add(owned.relic.def().mods, relic_factor * f32::from(owned.count));
        }
        for &god in God::ALL {
            let steps = self.devotion(god).saturating_sub(1);
            stats.add(god.def().favour, f32::from(steps));
        }
        stats
    }

    /// The feather for the next weighing, and the hour of that weighing.
    pub fn next_weighing(&self) -> Option<(u8, i32)> {
        let played = if self.stage == Stage::Hour || self.queue.weighing {
            self.hour
        } else {
            self.hour + 1
        };
        WEIGHINGS.iter().zip(FEATHER).find(|(hour, _)| **hour >= played).map(|(h, f)| (*h, f))
    }

    pub fn ammit_hunts(&self) -> bool {
        self.ammit_hunts
    }

    pub fn rites_left(&self) -> u8 {
        self.queue.rites
    }

    pub fn chests_left(&self) -> u8 {
        self.queue.chests
    }

    fn loadout(&self) -> Loadout {
        let mut powers = [0; Power::COUNT];
        for owned in &self.relics {
            if let Some(power) = owned.relic.def().power {
                powers[power as usize] += owned.count;
            }
        }
        let mut open_seals = [0; 4];
        for &jar in Jar::ALL {
            open_seals[jar as usize] = self.open_seals(jar);
        }
        Loadout {
            hero: self.hero,
            stats: self.stats(),
            arms: self.arms.clone(),
            powers,
            open_seals,
            lives: self.lives,
        }
    }

    fn start_hour(&mut self) {
        if self.count_power(Power::GateRite) > 0 {
            let jar = self.rng.pick(Jar::ALL);
            let rite = Rite::roll(jar, 2, &mut self.rng);
            self.place_rite(rite);
        }
        let rng = self.rng.fork();
        let world = World::new(self.hour, self.seal, self.loadout(), self.ammit_hunts, rng);
        self.world = Some(Box::new(world));
        self.stage = Stage::Hour;
    }

    /// Restarts the clock of an hour after a save was loaded during it.
    pub fn resume(&mut self) {
        if self.stage == Stage::Hour && self.world.is_none() {
            self.start_hour();
        }
    }

    /// Advances the hour by one step. Does nothing in the other stages.
    pub fn tick(&mut self, input: Input) {
        let Some(world) = &mut self.world else { return };
        // One step late, so that the caller can still read the last events.
        if world.is_done() {
            self.finish_hour();
        } else {
            world.step(input);
        }
    }

    fn finish_hour(&mut self) {
        let Some(world) = self.world.take() else { return };
        let gains = &world.gains;
        self.tally.slain += gains.slain;
        self.tally.linen_lost += gains.linen_lost;
        self.tally.linen_rewrapped += gains.linen_rewrapped;
        self.tally.seconds += world.time;
        for (held, dealt) in self.arms.iter().zip(&gains.damage) {
            match self.tally.damage.iter_mut().find(|(weapon, _)| *weapon == held.weapon) {
                Some((_, total)) => *total += dealt,
                None => self.tally.damage.push((held.weapon, *dealt)),
            }
        }
        self.lives = world.load.lives;
        if gains.ankh_broken {
            self.relics.retain(|owned| owned.relic != RelicId::Ankh);
        }
        self.earn(gains.deben);
        if world.is_lost() {
            self.stage = Stage::Over(false);
            return;
        }
        let left = world.player.linen.ceil() as u8;
        self.tally.closest_call =
            Some(self.tally.closest_call.map_or(left, |least| least.min(left)));

        if self.ammit_hunts {
            self.ammit_hunts = false;
            if gains.ammit_slain {
                self.tally.ammit_slain = true;
                self.heart /= 2;
            }
        }
        self.queue.chests = gains.chests;
        self.gain_ka(gains.ka);
        if self.count_power(Power::ExtraRite) > 0 {
            self.queue.rites += 1;
        }
        self.pay_the_hour();
        self.queue.weighing = WEIGHINGS.contains(&self.hour);
        if self.hour == LAST_HOUR {
            self.stage = Stage::Over(true);
            return;
        }
        self.advance();
    }

    fn earn(&mut self, amount: i32) {
        self.deben += amount;
        self.tally.earned += amount;
        self.tally.most_deben = self.tally.most_deben.max(self.deben);
    }

    fn gain_ka(&mut self, amount: f32) {
        self.ka += amount;
        while self.ka >= self.ka_needed() {
            self.ka -= self.ka_needed();
            self.level += 1;
            self.queue.rites += 1;
        }
    }

    /// Relics that pay deben when an hour ends.
    fn pay_the_hour(&mut self) {
        if self.count_power(Power::Interest) > 0 {
            let interest = (self.deben as f32 * 0.08) as i32;
            self.earn(interest.min(25));
        }
        if self.count_power(Power::Harvest) > 0 {
            self.earn(10 + 2 * i32::from(self.hour));
        }
    }

    /// Moves to the next stage that still has something to do.
    fn advance(&mut self) {
        self.stage = if self.queue.rites > 0 {
            Stage::Rites { cards: self.deal_rites(), calls: 0 }
        } else if self.queue.chests > 0 {
            Stage::Chest(self.roll_relic(0.6))
        } else if self.queue.weighing {
            Stage::Judgement(self.weigh())
        } else {
            Stage::Market(self.open_market())
        };
    }

    // Rites

    fn deal_rites(&mut self) -> [Rite; 4] {
        [Jar::Imsety, Jar::Hapi, Jar::Duamutef, Jar::Qebehsenuef].map(|jar| {
            let tier = self.roll_tier(0.0) as u8;
            Rite::roll(jar, tier, &mut self.rng)
        })
    }

    pub fn rite_call_price(&self) -> i32 {
        let Stage::Rites { calls, .. } = self.stage else { return 0 };
        1 + i32::from(self.hour) / 2 + i32::from(calls) * (1 + i32::from(self.hour) / 3)
    }

    /// Adds a rite to its jar. The Nameless learns half as much.
    fn place_rite(&mut self, rite: Rite) {
        let gift = self.hero.def().gift;
        let factor = if gift == Gift::Unnamed { 0.5 } else { 1.0 };
        self.rites[rite.stat] += rite.amount * factor;
        if gift == Gift::Scribe {
            self.rites[Stat::Heka] += 3.0;
        }
        self.jars[rite.jar as usize] = self.jars[rite.jar as usize].saturating_add(1);
    }

    // Relics

    /// Rolls a tier. `luck` moves the odds toward the better ones.
    fn roll_tier(&mut self, luck: f32) -> Tier {
        let hour = f32::from(self.hour);
        let fortune = self.stats().fortune_factor() * (1.0 + luck);
        let weights = [
            100.0,
            (6.0 + 9.0 * hour) * fortune,
            (6.5 * (hour - 2.0)).max(0.0) * fortune,
            (2.3 * (hour - 5.0)).max(0.0) * fortune,
        ];
        match self.rng.weighted(weights.into_iter()) {
            Some(1) => Tier::Faience,
            Some(2) => Tier::Gold,
            Some(3) => Tier::Divine,
            _ => Tier::Clay,
        }
    }

    fn can_own(&self, relic: RelicId) -> bool {
        let def = relic.def();
        let strips_full = def.power == Some(Power::ExtraStrip) && self.strips() >= MOST_STRIPS;
        (def.cap == 0 || self.count_of(relic) < def.cap) && !strips_full
    }

    fn roll_relic(&mut self, luck: f32) -> RelicId {
        let tier = self.roll_tier(luck);
        let offered: Vec<RelicId> = match &self.stage {
            Stage::Market(market) => market
                .wares
                .iter()
                .filter_map(|ware| match ware.goods {
                    Goods::Relic(relic) => Some(relic),
                    Goods::Weapon(_) => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let pool: Vec<RelicId> = RELICS
            .iter()
            .filter(|def| def.tier == tier && self.can_own(def.id) && !offered.contains(&def.id))
            .map(|def| def.id)
            .collect();
        // Clay relics have no cap, so only a tier full of capped relics runs dry.
        if pool.is_empty() { RelicId::BarleyLoaf } else { self.rng.pick(&pool) }
    }

    fn gain_relic(&mut self, relic: RelicId) {
        match self.relics.iter_mut().find(|owned| owned.relic == relic) {
            Some(owned) => owned.count += 1,
            None => self.relics.push(Owned { relic, count: 1 }),
        }
        let def = relic.def();
        self.heart = (self.heart + def.weight).max(0);
        match def.power {
            Some(Power::Windfall) => self.earn(40),
            Some(Power::RaiseAll) => {
                for held in &mut self.arms {
                    held.rank = (held.rank + 1).min(RANKS as u8 - 1);
                }
            }
            _ => {}
        }
    }

    pub fn melt_value(&self, relic: RelicId) -> i32 {
        (relic.def().price as f32 * self.inflation() * 0.4).round() as i32
    }

    // Judgement

    fn weigh(&mut self) -> Verdict {
        let index = WEIGHINGS.iter().position(|&hour| hour == self.hour).unwrap_or(0);
        if self.heart > FEATHER[index] {
            self.ammit_hunts = true;
            return Verdict::TooHeavy;
        }
        let mut pool: Vec<RelicId> = RELICS
            .iter()
            .filter(|def| def.tier == Tier::Boon && self.can_own(def.id))
            .map(|def| def.id)
            .collect();
        // Eight boons and three weighings always leave enough to choose from.
        let mut draw = || pool.swap_remove(self.rng.below(pool.len()));
        Verdict::Justified([draw(), draw(), draw()])
    }

    // Market

    fn inflation(&self) -> f32 {
        1.0 + 0.1 * (f32::from(self.hour) - 1.0)
    }

    fn market_factor(&self) -> f32 {
        self.inflation() * 0.88_f32.powi(i32::from(self.count_power(Power::Discount)))
    }

    fn weapon_value(def: &WeaponDef, rank: u8) -> f32 {
        const RANK_FACTOR: [f32; RANKS] = [1.0, 2.0, 3.7, 6.4];
        def.price as f32 * RANK_FACTOR[usize::from(rank)]
    }

    pub fn price_of(&self, goods: Goods) -> i32 {
        let base = match goods {
            Goods::Weapon(held) => Self::weapon_value(held.weapon.def(), held.rank),
            Goods::Relic(relic) => relic.def().price as f32,
        };
        (base * self.market_factor()).round().max(1.0) as i32
    }

    /// Price to raise a held weapon by one rank, or `None` at the last rank.
    pub fn inscribe_price(&self, slot: usize) -> Option<i32> {
        let held = self.arms.get(slot)?;
        if usize::from(held.rank) + 1 >= RANKS {
            return None;
        }
        let def = held.weapon.def();
        let step = Self::weapon_value(def, held.rank + 1) - Self::weapon_value(def, held.rank);
        Some((step * 1.15 * self.market_factor()).round() as i32)
    }

    pub fn sell_value(&self, slot: usize) -> i32 {
        self.arms.get(slot).map_or(0, |held| {
            let value = Self::weapon_value(held.weapon.def(), held.rank);
            (value * self.inflation() * 0.45).round() as i32
        })
    }

    pub fn ware_call_price(&self) -> i32 {
        let Stage::Market(market) = &self.stage else { return 0 };
        let hour = i32::from(self.hour);
        1 + hour / 2 + i32::from(market.calls) * (1 + hour / 3)
    }

    fn ware_count(&self) -> usize {
        WARES + usize::from(self.hero.def().gift == Gift::Thief)
    }

    fn open_market(&mut self) -> Market {
        let mut wares = std::mem::take(&mut self.kept);
        wares.truncate(self.ware_count());
        self.stage = Stage::Market(Market { wares, calls: 0 });
        self.fill_market();
        let Stage::Market(market) = std::mem::replace(&mut self.stage, Stage::Hour) else {
            unreachable!("the stage was set above")
        };
        market
    }

    fn fill_market(&mut self) {
        // The first markets make sure that a new mummy finds weapons.
        let promised = if self.hour <= 2 { 2 } else { 0 };
        loop {
            let Stage::Market(market) = &self.stage else { return };
            let weapons =
                market.wares.iter().filter(|ware| matches!(ware.goods, Goods::Weapon(_))).count();
            if market.wares.len() >= self.ware_count() {
                return;
            }
            let goods = if weapons < promised || self.rng.chance(0.34) {
                Goods::Weapon(self.roll_weapon())
            } else {
                Goods::Relic(self.roll_relic(0.0))
            };
            if let Stage::Market(market) = &mut self.stage {
                market.wares.push(Ware { goods, locked: false, sold: false });
            }
        }
    }

    pub fn can_hold(&self, weapon: WeaponId) -> bool {
        self.hero.def().gift != Gift::Bull || weapon.def().is_melee()
    }

    fn roll_weapon(&mut self) -> Held {
        // Gods remember their own: a third of the weapons follow the favour.
        let devoted = self.rng.chance(0.35);
        let pool: Vec<WeaponId> = WeaponId::ALL
            .iter()
            .copied()
            .filter(|&weapon| {
                self.can_hold(weapon) && (!devoted || self.devotion(weapon.def().god) > 0)
            })
            .collect();
        let weapon = if pool.is_empty() {
            let all: Vec<WeaponId> =
                WeaponId::ALL.iter().copied().filter(|&weapon| self.can_hold(weapon)).collect();
            self.rng.pick(&all)
        } else {
            self.rng.pick(&pool)
        };
        let rank = match self.roll_tier(0.0) {
            Tier::Clay => 0,
            Tier::Faience => 1,
            Tier::Gold => 2,
            Tier::Divine | Tier::Boon => 3,
        };
        // A rank cannot come before its hour, so that luck does not decide the night.
        let most = match self.hour {
            0..=2 => 0,
            3..=5 => 1,
            6..=8 => 2,
            _ => 3,
        };
        Held { weapon, rank: rank.min(most) }
    }

    fn pay(&mut self, price: i32) -> Result<(), Refusal> {
        if self.deben < price {
            return Err(Refusal::TooPoor);
        }
        self.deben -= price;
        Ok(())
    }

    // Actions

    pub fn act(&mut self, action: Action) -> Result<(), Refusal> {
        match (action, self.stage.clone()) {
            (Action::TakeRite(index), Stage::Rites { cards, .. }) => {
                let rite = *cards.get(index).ok_or(Refusal::NoSuchThing)?;
                self.place_rite(rite);
                self.queue.rites -= 1;
                self.advance();
            }
            (Action::CallRites, Stage::Rites { calls, .. }) => {
                self.pay(self.rite_call_price())?;
                let cards = self.deal_rites();
                self.stage = Stage::Rites { cards, calls: calls.saturating_add(1) };
            }
            (Action::KeepRelic, Stage::Chest(relic)) => {
                self.gain_relic(relic);
                self.queue.chests -= 1;
                self.advance();
            }
            (Action::MeltRelic, Stage::Chest(relic)) => {
                self.earn(self.melt_value(relic));
                self.queue.chests -= 1;
                self.advance();
            }
            (Action::TakeBoon(index), Stage::Judgement(Verdict::Justified(boons))) => {
                let boon = *boons.get(index).ok_or(Refusal::NoSuchThing)?;
                self.gain_relic(boon);
                self.queue.weighing = false;
                self.advance();
            }
            (Action::AcceptVerdict, Stage::Judgement(Verdict::TooHeavy)) => {
                self.queue.weighing = false;
                self.advance();
            }
            (Action::Buy(index), Stage::Market(market)) => {
                let ware = *market.wares.get(index).ok_or(Refusal::NoSuchThing)?;
                self.buy(index, ware)?;
            }
            (Action::Lock(index), Stage::Market(_)) => {
                let ware = self.ware_mut(index).ok_or(Refusal::NoSuchThing)?;
                if ware.sold {
                    return Err(Refusal::NoSuchThing);
                }
                ware.locked = !ware.locked;
            }
            (Action::CallWares, Stage::Market(_)) => {
                self.pay(self.ware_call_price())?;
                if let Stage::Market(market) = &mut self.stage {
                    market.wares.retain(|ware| ware.locked && !ware.sold);
                    market.calls = market.calls.saturating_add(1);
                }
                self.fill_market();
            }
            (Action::Inscribe(slot), Stage::Market(_)) => {
                if slot >= self.arms.len() {
                    return Err(Refusal::NoSuchThing);
                }
                let price = self.inscribe_price(slot).ok_or(Refusal::AlreadyBest)?;
                self.pay(price)?;
                self.arms[slot].rank += 1;
            }
            (Action::Sell(slot), Stage::Market(_)) => {
                if slot >= self.arms.len() {
                    return Err(Refusal::NoSuchThing);
                }
                let value = self.sell_value(slot);
                self.arms.remove(slot);
                self.deben += value;
            }
            (Action::Depart, Stage::Market(market)) => {
                self.kept =
                    market.wares.into_iter().filter(|ware| ware.locked && !ware.sold).collect();
                self.hour += 1;
                self.start_hour();
            }
            (Action::SailOn, Stage::Over(true)) if self.hour >= LAST_HOUR => {
                self.advance();
            }
            _ => return Err(Refusal::WrongStage),
        }
        Ok(())
    }

    fn ware_mut(&mut self, index: usize) -> Option<&mut Ware> {
        match &mut self.stage {
            Stage::Market(market) => market.wares.get_mut(index),
            _ => None,
        }
    }

    /// Whether the mummy could take the ware, leaving the price aside.
    pub fn refusal_for(&self, goods: Goods) -> Option<Refusal> {
        match goods {
            Goods::Weapon(held) if !self.can_hold(held.weapon) => Some(Refusal::CannotHold),
            Goods::Weapon(_) if !self.has_free_strip() => Some(Refusal::NoFreeStrip),
            Goods::Weapon(_) => None,
            Goods::Relic(relic) => (!self.can_own(relic)).then_some(Refusal::AlreadyBest),
        }
    }

    fn buy(&mut self, index: usize, ware: Ware) -> Result<(), Refusal> {
        if ware.sold {
            return Err(Refusal::NoSuchThing);
        }
        if let Some(refusal) = self.refusal_for(ware.goods) {
            return Err(refusal);
        }
        self.pay(self.price_of(ware.goods))?;
        match ware.goods {
            Goods::Weapon(held) => self.arms.push(held),
            Goods::Relic(relic) => self.gain_relic(relic),
        }
        if let Some(ware) = self.ware_mut(index) {
            ware.sold = true;
            ware.locked = false;
        }
        Ok(())
    }
}
