//! A whole night: hours, and the choices between them.
//!
//! After every hour the run goes through a fixed order of stages: level-ups,
//! chests, the weighing of the heart, and the shop.

use serde::{Deserialize, Serialize};

use crate::content::foes::FoeKind;
use crate::content::gods::God;
use crate::content::heroes::{Gift, HeroId};
use crate::content::hours::{LAST_HOUR, WEIGHINGS};
use crate::content::jars::{JAR_OPENS_AT, Jar, LevelUp};
use crate::content::relics::{Power, RELICS, RelicId, Tier};
use crate::content::weapons::{RANKS, WeaponDef, WeaponId};
use crate::rng::Rng;
use crate::stats::{NEVER, Stat, Stats};
use crate::world::{Healing, Held, Input, Loadout, World};

/// Weapon slots that no relic can exceed.
pub const MOST_SLOTS: u8 = 6;

/// Sin that is still forgiven at each weighing.
pub const SIN_LIMITS: [i32; 3] = [1, 3, 5];

const WARES: usize = 4;

/// Gold in the shop of the tutorial. It pays for the bow and for an upgrade.
const PRACTICE_GOLD: i32 = 60;

/// Grows when a stat gets another unit. A run of version 0.1.0 has no such
/// number, which reads as zero.
const UNITS: u8 = 1;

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
    /// Times the player paid for other wares in this shop.
    pub rerolls: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    /// The gods offer three boons.
    Justified([RelicId; 3]),
    /// Ammit hunts in the next hour.
    Guilty,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage {
    Hour,
    LevelUp {
        cards: [LevelUp; 4],
        rerolls: u8,
    },
    Chest(RelicId),
    Judgement(Verdict),
    Market(Market),
    /// The night is over. `true` is a dawn.
    Over(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    TakeLevelUp(usize),
    /// Pays for four other bonuses.
    RerollLevelUp,
    TakeRelic,
    /// Sells the relic of a chest.
    SellRelic,
    TakeBoon(usize),
    AcceptVerdict,
    Buy(usize),
    Lock(usize),
    /// Pays for other wares.
    RerollWares,
    Upgrade(usize),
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
    NoFreeSlot,
    CannotHold,
    AlreadyBest,
    LastWeapon,
}

impl Refusal {
    pub const fn text(self) -> &'static str {
        match self {
            Self::WrongStage | Self::NoSuchThing => "That does not work now.",
            Self::TooPoor => "Not enough gold.",
            Self::NoFreeSlot => "No free weapon slot. Sell a weapon first.",
            Self::CannotHold => "This mummy cannot hold that weapon.",
            Self::AlreadyBest => "You cannot hold more of this relic.",
            Self::LastWeapon => "You need at least one weapon.",
        }
    }

    /// Two or three words, for a button that does not work now.
    pub const fn label(self) -> &'static str {
        match self {
            Self::WrongStage | Self::NoSuchThing => "Not now",
            Self::TooPoor => "Not enough gold",
            Self::NoFreeSlot => "No free slot",
            Self::CannotHold => "Cannot hold it",
            Self::AlreadyBest => "Limit reached",
            Self::LastWeapon => "Last weapon",
        }
    }
}

/// Numbers for the last screen and for the progress.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub slain: u32,
    pub earned: i32,
    pub most_gold: i32,
    pub health_lost: f32,
    /// Health restored, by its source.
    #[serde(default)]
    pub healed: [f32; Healing::COUNT],
    pub seconds: f32,
    pub damage: Vec<(WeaponId, f32)>,
    /// Foes slain, by kind.
    pub foes: Vec<(FoeKind, u32)>,
    pub ammit_slain: bool,
    /// Least health left at the end of an hour.
    pub closest_call: Option<u8>,
}

/// What the player still has to go through before the market.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Queue {
    level_ups: u8,
    chests: u8,
    weighing: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub hero: HeroId,
    pub difficulty: u8,
    /// The hour being played, or the last one played.
    pub hour: u8,
    pub gold: i32,
    pub level: u16,
    /// Ka gathered toward the next level.
    pub ka: f32,
    pub arms: Vec<Held>,
    pub relics: Vec<Owned>,
    /// Units of the amounts in this run.
    #[serde(default)]
    units: u8,
    /// Sum of all level-ups taken.
    pub learned: Stats,
    /// Level-ups in each canopic jar.
    pub jars: [u8; 4],
    pub sin: i32,
    pub lives: u8,
    pub tally: Tally,
    pub stage: Stage,
    queue: Queue,
    ammit_hunts: bool,
    /// Wares the player locked, kept for the next market.
    kept: Vec<Ware>,
    /// Kills that the progress of the player already contains.
    #[serde(default)]
    pub(crate) reported: u32,
    /// The run is in the records of the player.
    #[serde(default)]
    pub(crate) closed: bool,
    #[serde(skip)]
    practice: bool,
    rng: Rng,
    /// The hour in progress. Saves are made between hours, so it is not stored.
    #[serde(skip)]
    pub world: Option<Box<World>>,
}

impl Run {
    pub fn new(hero: HeroId, weapon: WeaponId, difficulty: u8, seed: u64) -> Self {
        let mut run = Self::blank(hero, weapon, difficulty, seed);
        run.start_hour();
        run
    }

    /// The run of the tutorial: the lessons, one level-up and one shop. It never
    /// counts, and nobody stores it.
    pub fn practice(seed: u64) -> Self {
        let mut run = Self::blank(HeroId::Ankhu, WeaponId::Khopesh, 0, seed);
        run.practice = true;
        let rng = run.rng.fork();
        run.world = Some(Box::new(World::practice(run.loadout(), rng)));
        run
    }

    pub fn is_practice(&self) -> bool {
        self.practice
    }

    fn blank(hero: HeroId, weapon: WeaponId, difficulty: u8, seed: u64) -> Self {
        let def = hero.def();
        Self {
            hero,
            difficulty,
            hour: 1,
            gold: 0,
            level: 1,
            ka: 0.0,
            arms: vec![Held { weapon, rank: 0 }],
            relics: Vec::new(),
            units: UNITS,
            learned: Stats::default(),
            jars: [0; 4],
            sin: def.sin,
            lives: if def.gift == Gift::NineLives { 3 } else { 0 },
            tally: Tally::default(),
            stage: Stage::Hour,
            queue: Queue::default(),
            ammit_hunts: false,
            kept: Vec::new(),
            reported: 0,
            closed: false,
            practice: false,
            rng: Rng::new(seed),
            world: None,
        }
    }

    /// Ka needed to go from a level to the next one.
    pub fn ka_for(level: u16) -> f32 {
        let level = f32::from(level);
        9.0 + 5.5 * level + 0.55 * level * level
    }

    pub fn slots(&self) -> u8 {
        (self.hero.def().slots + self.count_power(Power::ExtraSlot)).min(MOST_SLOTS)
    }

    pub fn has_free_slot(&self) -> bool {
        self.arms.len() < usize::from(self.slots())
    }

    /// Powers that a jar grants, zero to two.
    pub fn jar_powers(&self, jar: Jar) -> u8 {
        JAR_OPENS_AT.iter().filter(|&&at| self.jars[jar as usize] >= at).count() as u8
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
        stats += self.learned;
        let relic_factor = if hero.gift == Gift::Unnamed { 1.5 } else { 1.0 };
        for owned in &self.relics {
            stats.add(owned.relic.def().mods, relic_factor * f32::from(owned.count));
        }
        for &god in God::ALL {
            let steps = self.devotion(god).saturating_sub(1);
            stats.add(god.def().bonus, f32::from(steps));
        }
        if hero.gift == Gift::Unravelled {
            stats[Stat::Regeneration] = NEVER;
        }
        stats
    }

    /// The hour of the next weighing, and the sin that it forgives.
    pub fn next_weighing(&self) -> Option<(u8, i32)> {
        let played = if self.stage == Stage::Hour || self.queue.weighing {
            self.hour
        } else {
            self.hour + 1
        };
        WEIGHINGS.iter().zip(SIN_LIMITS).find(|(hour, _)| **hour >= played).map(|(h, f)| (*h, f))
    }

    pub fn ammit_hunts(&self) -> bool {
        self.ammit_hunts
    }

    pub fn level_ups_left(&self) -> u8 {
        self.queue.level_ups
    }

    pub fn chests_left(&self) -> u8 {
        self.queue.chests
    }

    pub(crate) fn loadout(&self) -> Loadout {
        let mut powers = [0; Power::COUNT];
        for owned in &self.relics {
            if let Some(power) = owned.relic.def().power {
                powers[power as usize] += owned.count;
            }
        }
        let mut jar_powers = [0; 4];
        for &jar in Jar::ALL {
            jar_powers[jar as usize] = self.jar_powers(jar);
        }
        Loadout {
            hero: self.hero,
            stats: self.stats(),
            arms: self.arms.clone(),
            powers,
            jar_powers,
            lives: self.lives,
        }
    }

    /// Goes on into a new hour. Only here the Book of Gates gives its bonus, and
    /// not when a stored run starts its hour again.
    fn begin_hour(&mut self) {
        if self.count_power(Power::GateBonus) > 0 {
            let jar = self.rng.pick(Jar::ALL);
            let bonus = LevelUp::roll(jar, 2, &mut self.rng);
            self.take_level_up(bonus);
        }
        self.start_hour();
    }

    fn start_hour(&mut self) {
        let rng = self.rng.fork();
        let world = World::new(self.hour, self.difficulty, self.loadout(), self.ammit_hunts, rng);
        self.world = Some(Box::new(world));
        self.stage = Stage::Hour;
    }

    /// Brings a stored run up to date. In version 0.1.0, Regeneration was health
    /// in 30 seconds, and Life steal was a chance in percent.
    pub fn renew(&mut self) {
        if self.units == UNITS {
            return;
        }
        self.units = UNITS;
        let worth = |stat| match stat {
            Stat::Regeneration => 0.1,
            Stat::LifeSteal => 0.05,
            _ => 1.0,
        };
        for stat in Stat::ALL {
            self.learned[stat] *= worth(stat);
        }
        if let Stage::LevelUp { cards, .. } = &mut self.stage {
            for card in cards {
                card.amount *= worth(card.stat);
            }
        }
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

    /// Ends the run where it stands. What the mummy did until now still counts.
    pub fn give_up(&mut self) {
        if let Some(world) = self.world.take() {
            self.write_down(&world);
        }
        self.stage = Stage::Over(false);
    }

    /// Adds the numbers of an hour to the tally.
    fn write_down(&mut self, world: &World) {
        let gains = &world.gains;
        self.tally.slain += gains.slain;
        self.tally.health_lost += gains.health_lost;
        for (sum, healed) in self.tally.healed.iter_mut().zip(gains.healed) {
            *sum += healed;
        }
        self.tally.seconds += world.time;
        for (held, dealt) in self.arms.iter().zip(&gains.damage) {
            match self.tally.damage.iter_mut().find(|(weapon, _)| *weapon == held.weapon) {
                Some((_, total)) => *total += dealt,
                None => self.tally.damage.push((held.weapon, *dealt)),
            }
        }
        for &(kind, count) in &gains.foes {
            match self.tally.foes.iter_mut().find(|(known, _)| *known == kind) {
                Some((_, total)) => *total += count,
                None => self.tally.foes.push((kind, count)),
            }
        }
    }

    fn finish_hour(&mut self) {
        let Some(world) = self.world.take() else { return };
        self.write_down(&world);
        let gains = &world.gains;
        self.lives = world.load.lives;
        if gains.ankh_broken {
            self.relics.retain(|owned| owned.relic != RelicId::Ankh);
        }
        self.earn(gains.gold);
        if world.is_lost() {
            self.stage = Stage::Over(false);
            return;
        }
        let left = world.player.health.ceil() as u8;
        self.tally.closest_call =
            Some(self.tally.closest_call.map_or(left, |least| least.min(left)));

        if self.ammit_hunts {
            self.ammit_hunts = false;
            if gains.ammit_slain {
                self.tally.ammit_slain = true;
                self.sin /= 2;
            }
        }
        self.queue.chests = gains.chests;
        self.gain_ka(gains.ka);
        if self.count_power(Power::ExtraLevelUp) > 0 {
            self.queue.level_ups += 1;
        }
        self.pay_the_hour();
        self.queue.weighing = WEIGHINGS.contains(&self.hour);
        if self.practice {
            // One level-up and the shop, whatever happened in the yard.
            self.queue = Queue { level_ups: 1, ..Queue::default() };
            self.gold = self.gold.max(PRACTICE_GOLD);
        }
        if self.hour == LAST_HOUR {
            self.stage = Stage::Over(true);
            return;
        }
        self.advance();
    }

    fn earn(&mut self, amount: i32) {
        self.gold += amount;
        self.tally.earned += amount;
        self.tally.most_gold = self.tally.most_gold.max(self.gold);
    }

    fn gain_ka(&mut self, amount: f32) {
        self.ka += amount;
        while self.ka >= Self::ka_for(self.level) {
            self.ka -= Self::ka_for(self.level);
            self.level += 1;
            self.queue.level_ups += 1;
        }
    }

    /// Relics that pay gold when an hour ends.
    fn pay_the_hour(&mut self) {
        if self.count_power(Power::Interest) > 0 {
            let interest = (self.gold as f32 * 0.08) as i32;
            self.earn(interest.min(25));
        }
        if self.count_power(Power::Harvest) > 0 {
            self.earn(10 + 2 * i32::from(self.hour));
        }
    }

    /// Moves to the next stage that still has something to do.
    fn advance(&mut self) {
        self.stage = if self.queue.level_ups > 0 {
            Stage::LevelUp { cards: self.deal_level_ups(), rerolls: 0 }
        } else if self.queue.chests > 0 {
            Stage::Chest(self.roll_relic(0.6))
        } else if self.queue.weighing {
            Stage::Judgement(self.weigh())
        } else {
            Stage::Market(self.open_market())
        };
    }

    // Level-ups

    fn deal_level_ups(&mut self) -> [LevelUp; 4] {
        [Jar::Imsety, Jar::Hapi, Jar::Duamutef, Jar::Qebehsenuef].map(|jar| {
            let tier = self.roll_tier(0.0) as u8;
            LevelUp::roll(jar, tier, &mut self.rng)
        })
    }

    pub fn level_up_reroll_price(&self) -> i32 {
        let Stage::LevelUp { rerolls, .. } = self.stage else { return 0 };
        1 + i32::from(self.hour) / 2 + i32::from(rerolls) * (1 + i32::from(self.hour) / 3)
    }

    /// Takes a bonus into its jar. The Nameless learns half as much.
    fn take_level_up(&mut self, bonus: LevelUp) {
        let gift = self.hero.def().gift;
        let factor = if gift == Gift::Unnamed { 0.5 } else { 1.0 };
        self.learned[bonus.stat] += bonus.amount * factor;
        if gift == Gift::Scribe {
            self.learned[Stat::Magic] += 3.0;
        }
        self.jars[bonus.jar as usize] = self.jars[bonus.jar as usize].saturating_add(1);
    }

    // Relics

    /// Rolls a tier. `luck` moves the odds toward the better ones.
    fn roll_tier(&mut self, luck: f32) -> Tier {
        let hour = f32::from(self.hour);
        let fortune = self.stats().luck_factor() * (1.0 + luck);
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
        let slots_full = def.power == Some(Power::ExtraSlot) && self.slots() >= MOST_SLOTS;
        (def.cap == 0 || self.count_of(relic) < def.cap) && !slots_full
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
        self.sin = (self.sin + def.sin).max(0);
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

    pub fn relic_value(&self, relic: RelicId) -> i32 {
        (relic.def().price as f32 * self.inflation() * 0.4).round() as i32
    }

    // Judgement

    fn weigh(&mut self) -> Verdict {
        let index = WEIGHINGS.iter().position(|&hour| hour == self.hour).unwrap_or(0);
        if self.sin > SIN_LIMITS[index] {
            self.ammit_hunts = true;
            return Verdict::Guilty;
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
        1.0 + 0.14 * (f32::from(self.hour) - 1.0)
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
    pub fn upgrade_price(&self, slot: usize) -> Option<i32> {
        let held = self.arms.get(slot)?;
        if usize::from(held.rank) + 1 >= RANKS {
            return None;
        }
        let def = held.weapon.def();
        let step = Self::weapon_value(def, held.rank + 1) - Self::weapon_value(def, held.rank);
        Some((step * 1.15 * self.market_factor()).round() as i32)
    }

    /// Without any weapon, the boss of the next hour could not fall.
    pub fn can_sell(&self) -> bool {
        self.arms.len() > 1
    }

    pub fn sell_value(&self, slot: usize) -> i32 {
        self.arms.get(slot).map_or(0, |held| {
            let value = Self::weapon_value(held.weapon.def(), held.rank);
            (value * self.inflation() * 0.45).round() as i32
        })
    }

    pub fn ware_reroll_price(&self) -> i32 {
        let Stage::Market(market) = &self.stage else { return 0 };
        let hour = i32::from(self.hour);
        1 + hour / 2 + i32::from(market.rerolls) * (1 + hour / 3)
    }

    fn ware_count(&self) -> usize {
        WARES + usize::from(self.hero.def().gift == Gift::Thief)
    }

    fn open_market(&mut self) -> Market {
        let mut wares =
            if self.practice { practice_wares() } else { std::mem::take(&mut self.kept) };
        wares.truncate(self.ware_count());
        self.stage = Stage::Market(Market { wares, rerolls: 0 });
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
        // A third of the weapons belong to a god whose weapons the player holds.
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
        if self.gold < price {
            return Err(Refusal::TooPoor);
        }
        self.gold -= price;
        Ok(())
    }

    // Actions

    pub fn act(&mut self, action: Action) -> Result<(), Refusal> {
        match (action, self.stage.clone()) {
            (Action::TakeLevelUp(index), Stage::LevelUp { cards, .. }) => {
                let bonus = *cards.get(index).ok_or(Refusal::NoSuchThing)?;
                self.take_level_up(bonus);
                self.queue.level_ups -= 1;
                self.advance();
            }
            (Action::RerollLevelUp, Stage::LevelUp { rerolls, .. }) => {
                self.pay(self.level_up_reroll_price())?;
                let cards = self.deal_level_ups();
                self.stage = Stage::LevelUp { cards, rerolls: rerolls.saturating_add(1) };
            }
            (Action::TakeRelic, Stage::Chest(relic)) => {
                self.gain_relic(relic);
                self.queue.chests -= 1;
                self.advance();
            }
            (Action::SellRelic, Stage::Chest(relic)) => {
                self.earn(self.relic_value(relic));
                self.queue.chests -= 1;
                self.advance();
            }
            (Action::TakeBoon(index), Stage::Judgement(Verdict::Justified(boons))) => {
                let boon = *boons.get(index).ok_or(Refusal::NoSuchThing)?;
                self.gain_relic(boon);
                self.queue.weighing = false;
                self.advance();
            }
            (Action::AcceptVerdict, Stage::Judgement(Verdict::Guilty)) => {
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
            (Action::RerollWares, Stage::Market(_)) => {
                self.pay(self.ware_reroll_price())?;
                if let Stage::Market(market) = &mut self.stage {
                    market.wares.retain(|ware| ware.locked && !ware.sold);
                    market.rerolls = market.rerolls.saturating_add(1);
                }
                self.fill_market();
            }
            (Action::Upgrade(slot), Stage::Market(_)) => {
                if slot >= self.arms.len() {
                    return Err(Refusal::NoSuchThing);
                }
                let price = self.upgrade_price(slot).ok_or(Refusal::AlreadyBest)?;
                self.pay(price)?;
                self.arms[slot].rank += 1;
            }
            (Action::Sell(slot), Stage::Market(_)) => {
                if slot >= self.arms.len() {
                    return Err(Refusal::NoSuchThing);
                }
                if !self.can_sell() {
                    return Err(Refusal::LastWeapon);
                }
                let value = self.sell_value(slot);
                self.arms.remove(slot);
                self.gold += value;
            }
            (Action::Depart, Stage::Market(_)) if self.practice => self.stage = Stage::Over(true),
            (Action::Depart, Stage::Market(market)) => {
                self.kept =
                    market.wares.into_iter().filter(|ware| ware.locked && !ware.sold).collect();
                self.hour += 1;
                self.begin_hour();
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
            Goods::Weapon(_) if !self.has_free_slot() => Some(Refusal::NoFreeSlot),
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

/// The shop of the tutorial never changes, so that the ferryman can explain it.
fn practice_wares() -> Vec<Ware> {
    [
        Goods::Weapon(Held { weapon: WeaponId::FalconBow, rank: 0 }),
        Goods::Relic(RelicId::BarleyLoaf),
        Goods::Relic(RelicId::ReedSandals),
        Goods::Relic(RelicId::StolenRing),
    ]
    .map(|goods| Ware { goods, locked: false, sold: false })
    .to_vec()
}
