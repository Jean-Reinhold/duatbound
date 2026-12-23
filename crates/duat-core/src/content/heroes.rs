//! The ten mummies a player can wake.

use super::ids;
use super::weapons::WeaponId;
use crate::stats::{Mod, Stat};

ids!(
    HeroId,
    HeroDef,
    HEROES,
    [Ankhu, Merit, Senbi, Ipy, Nefru, Hori, Djau, Henut, Kawit, Nameless]
);

/// The rule that only this mummy has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    /// Linen scraps restore more.
    Embalmed,
    /// The light of the barque is wider and stronger.
    Lamplighter,
    /// Close weapons reach farther and throw farther. No other weapons.
    Bull,
    /// Survives killing blows a few times each night.
    NineLives,
    /// Every level-up also teaches magic.
    Scribe,
    /// One more ware in the market, and richer foes.
    Thief,
    /// Stronger with every lost scrap of linen.
    Unravelled,
    /// Poison jumps from the dead to the living.
    Charmer,
    /// Commands one more beast for every weapon that calls them.
    TwinSouled,
    /// Relics count for more.
    Unnamed,
}

/// What the player must do before the hero can be chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlock {
    Always,
    ReachHour(u8),
    SlayTotal(u32),
    HoldGold(i32),
    SlayAmmit,
    EndHourBelow(u8),
    Win,
}

impl Unlock {
    pub fn text(self) -> String {
        match self {
            Self::Always => String::new(),
            Self::ReachHour(hour) => format!("Reach hour {hour}."),
            Self::SlayTotal(count) => format!("Defeat {count} enemies in total."),
            Self::HoldGold(amount) => format!("Hold {amount} gold at once."),
            Self::SlayAmmit => "Defeat Ammit.".into(),
            Self::EndHourBelow(health) => format!("Finish an hour with {health} health or less."),
            Self::Win => "Survive a whole night.".into(),
        }
    }
}

pub struct HeroDef {
    pub id: HeroId,
    pub name: &'static str,
    pub title: &'static str,
    pub gift: Gift,
    /// The gift in the words of the interface.
    pub gift_text: &'static str,
    pub mods: &'static [Mod],
    /// Weapons the hero can hold.
    pub slots: u8,
    /// Sin at the start of a run.
    pub sin: i32,
    pub arms: &'static [WeaponId],
    pub unlock: Unlock,
}

pub static HEROES: [HeroDef; 10] = [
    HeroDef {
        id: HeroId::Ankhu,
        name: "Ankhu",
        title: "First of the Wrapped",
        gift: Gift::Embalmed,
        gift_text: "Linen scraps give back 35% of the health you lost, instead of 20%.",
        mods: &[(Stat::Health, 4.0), (Stat::Speed, 3.0)],
        slots: 4,
        sin: 0,
        arms: &[
            WeaponId::Khopesh,
            WeaponId::FalconBow,
            WeaponId::ReedPen,
            WeaponId::SkyIronDagger,
            WeaponId::Sistrum,
        ],
        unlock: Unlock::Always,
    },
    HeroDef {
        id: HeroId::Merit,
        name: "Merit",
        title: "Lamplighter of the River",
        gift: Gift::Lamplighter,
        gift_text: "The light of the sun boat is 40% wider and helps her twice as much.",
        mods: &[(Stat::Magic, 10.0), (Stat::Strength, -10.0), (Stat::Luck, 10.0)],
        slots: 4,
        sin: 0,
        arms: &[
            WeaponId::EmberCenser,
            WeaponId::SunDisk,
            WeaponId::WedjatEye,
            WeaponId::BreathScroll,
        ],
        unlock: Unlock::Always,
    },
    HeroDef {
        id: HeroId::Senbi,
        name: "Senbi",
        title: "Bull of the Quarry",
        gift: Gift::Bull,
        gift_text: "Melee weapons reach 20% farther and push twice as hard. He cannot use other weapons.",
        mods: &[
            (Stat::Health, 12.0),
            (Stat::Strength, 15.0),
            (Stat::Armor, 3.0),
            (Stat::Speed, -8.0),
        ],
        slots: 4,
        sin: 0,
        arms: &[
            WeaponId::Khopesh,
            WeaponId::NoonSpear,
            WeaponId::CrocodileJaws,
            WeaponId::EmbalmersHook,
        ],
        unlock: Unlock::ReachHour(4),
    },
    HeroDef {
        id: HeroId::Ipy,
        name: "Ipy",
        title: "Cat of the Temple",
        gift: Gift::NineLives,
        gift_text: "Comes back from death three times in every run, each time with half her health.",
        mods: &[
            (Stat::Health, -10.0),
            (Stat::Speed, 15.0),
            (Stat::Dodge, 12.0),
            (Stat::Critical, 8.0),
        ],
        slots: 3,
        sin: 0,
        arms: &[
            WeaponId::LionessClaws,
            WeaponId::IvoryDarts,
            WeaponId::TempleCats,
            WeaponId::SkyIronDagger,
        ],
        unlock: Unlock::SlayTotal(600),
    },
    HeroDef {
        id: HeroId::Nefru,
        name: "Nefru",
        title: "The Last Scribe",
        gift: Gift::Scribe,
        gift_text: "Every level-up also gives 3% Magic.",
        mods: &[(Stat::Strength, -35.0), (Stat::Health, -4.0), (Stat::AttackSpeed, 6.0)],
        slots: 4,
        sin: 0,
        arms: &[
            WeaponId::ReedPen,
            WeaponId::BreathScroll,
            WeaponId::StormSceptre,
            WeaponId::FloodVase,
        ],
        unlock: Unlock::ReachHour(6),
    },
    HeroDef {
        id: HeroId::Hori,
        name: "Hori",
        title: "Robber of Tombs",
        gift: Gift::Thief,
        gift_text: "The shop has one more item. Enemies drop 25% more gold.",
        mods: &[(Stat::Luck, 15.0), (Stat::Dodge, 5.0), (Stat::Strength, -5.0)],
        slots: 4,
        sin: 3,
        arms: &[
            WeaponId::SkyIronDagger,
            WeaponId::SenetSticks,
            WeaponId::HuntingStick,
            WeaponId::CrackedCanopic,
        ],
        unlock: Unlock::HoldGold(200),
    },
    HeroDef {
        id: HeroId::Djau,
        name: "Djau",
        title: "The Unravelled",
        gift: Gift::Unravelled,
        gift_text: "Deals 1% more damage for every 1% of health he is missing. He does not regenerate.",
        mods: &[(Stat::Health, 8.0), (Stat::LifeSteal, 3.0), (Stat::Regeneration, -100.0)],
        slots: 4,
        sin: 0,
        arms: &[
            WeaponId::LionessClaws,
            WeaponId::Khopesh,
            WeaponId::GaleFan,
            WeaponId::NileHarpoon,
        ],
        unlock: Unlock::EndHourBelow(5),
    },
    HeroDef {
        id: HeroId::Henut,
        name: "Henut",
        title: "Charmer of Serpents",
        gift: Gift::Charmer,
        gift_text: "Every hit poisons. When a poisoned enemy dies, its poison jumps to the next one.",
        mods: &[(Stat::Strength, -15.0), (Stat::Magic, 5.0), (Stat::Speed, 4.0)],
        slots: 4,
        sin: 0,
        arms: &[WeaponId::IvoryDarts, WeaponId::Sistrum, WeaponId::RedBeer, WeaponId::LionessClaws],
        unlock: Unlock::SlayAmmit,
    },
    HeroDef {
        id: HeroId::Kawit,
        name: "Kawit",
        title: "Of the Two Souls",
        gift: Gift::TwinSouled,
        gift_text: "Every weapon that calls beasts calls one more. Beasts are 30% faster.",
        mods: &[(Stat::Health, -4.0), (Stat::Luck, 8.0), (Stat::AttackSpeed, -8.0)],
        slots: 4,
        sin: 0,
        arms: &[WeaponId::JackalWhistle, WeaponId::TempleCats],
        unlock: Unlock::ReachHour(9),
    },
    HeroDef {
        id: HeroId::Nameless,
        name: "The Nameless",
        title: "Struck from Every Wall",
        gift: Gift::Unnamed,
        gift_text: "Relics are 50% stronger, for good and for bad. Level-ups are half as strong.",
        mods: &[(Stat::Health, -6.0), (Stat::Strength, -10.0), (Stat::Magic, -10.0)],
        slots: 5,
        sin: 2,
        arms: &[
            WeaponId::HuntingStick,
            WeaponId::CrackedCanopic,
            WeaponId::NoonSpear,
            WeaponId::StormSceptre,
        ],
        unlock: Unlock::Win,
    },
];
