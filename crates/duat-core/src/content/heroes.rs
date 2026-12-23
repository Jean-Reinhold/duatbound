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
    /// Every rite also teaches magic.
    Scribe,
    /// One more ware in the market, and richer foes.
    Thief,
    /// Stronger with every lost scrap of linen.
    Unravelled,
    /// Venom jumps from the dead to the living.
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
    HoldDeben(i32),
    SlayAmmit,
    EndHourBelow(u8),
    SeeDawn,
}

impl Unlock {
    pub fn text(self) -> String {
        match self {
            Self::Always => String::new(),
            Self::ReachHour(hour) => format!("Reach hour {hour}."),
            Self::SlayTotal(count) => format!("Slay {count} foes in total."),
            Self::HoldDeben(amount) => format!("Hold {amount} deben at once."),
            Self::SlayAmmit => "Slay Ammit.".into(),
            Self::EndHourBelow(linen) => format!("End an hour with {linen} linen or less."),
            Self::SeeDawn => "See the dawn once.".into(),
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
    /// Linen strips. Each holds one weapon.
    pub strips: u8,
    /// Weight of the heart at dusk.
    pub heart: i32,
    pub arms: &'static [WeaponId],
    pub unlock: Unlock,
}

pub static HEROES: [HeroDef; 10] = [
    HeroDef {
        id: HeroId::Ankhu,
        name: "Ankhu",
        title: "First of the Wrapped",
        gift: Gift::Embalmed,
        gift_text: "A linen scrap restores 80% of the damage instead of 50%.",
        mods: &[(Stat::Linen, 4.0), (Stat::Stride, 3.0)],
        strips: 4,
        heart: 0,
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
        gift_text: "The light of the barque is 40% wider and twice as strong for her.",
        mods: &[(Stat::Heka, 10.0), (Stat::Might, -10.0), (Stat::Fortune, 10.0)],
        strips: 4,
        heart: 0,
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
        gift_text: "Close weapons gain 20% range and double knockback. He holds no others.",
        mods: &[
            (Stat::Linen, 12.0),
            (Stat::Might, 15.0),
            (Stat::Ward, 3.0),
            (Stat::Stride, -8.0),
        ],
        strips: 4,
        heart: 0,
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
        gift_text: "Three times each night, a killing blow leaves her at half linen.",
        mods: &[
            (Stat::Linen, -10.0),
            (Stat::Stride, 15.0),
            (Stat::Grace, 12.0),
            (Stat::Keen, 8.0),
        ],
        strips: 3,
        heart: 0,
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
        gift_text: "Every rite also grants 3 Heka.",
        mods: &[(Stat::Might, -35.0), (Stat::Linen, -4.0), (Stat::Haste, 6.0)],
        strips: 4,
        heart: 0,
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
        gift_text: "The market shows one more ware. Foes drop 25% more deben.",
        mods: &[(Stat::Fortune, 15.0), (Stat::Grace, 5.0), (Stat::Might, -5.0)],
        strips: 4,
        heart: 3,
        arms: &[
            WeaponId::SkyIronDagger,
            WeaponId::SenetSticks,
            WeaponId::HuntingStick,
            WeaponId::CrackedCanopic,
        ],
        unlock: Unlock::HoldDeben(200),
    },
    HeroDef {
        id: HeroId::Djau,
        name: "Djau",
        title: "The Unravelled",
        gift: Gift::Unravelled,
        gift_text: "Gains 1% damage for every 1% of linen he has lost.",
        mods: &[(Stat::Linen, 8.0), (Stat::Siphon, 3.0), (Stat::Mending, -100.0)],
        strips: 4,
        heart: 0,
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
        gift_text: "Every hit adds venom. The venom of a dead foe jumps to the nearest one.",
        mods: &[(Stat::Might, -15.0), (Stat::Heka, 5.0), (Stat::Stride, 4.0)],
        strips: 4,
        heart: 0,
        arms: &[
            WeaponId::IvoryDarts,
            WeaponId::Sistrum,
            WeaponId::RedBeer,
            WeaponId::LionessClaws,
        ],
        unlock: Unlock::SlayAmmit,
    },
    HeroDef {
        id: HeroId::Kawit,
        name: "Kawit",
        title: "Of the Two Souls",
        gift: Gift::TwinSouled,
        gift_text: "Every weapon that calls beasts calls one more. Beasts are 30% faster.",
        mods: &[(Stat::Linen, -4.0), (Stat::Fortune, 8.0), (Stat::Haste, -8.0)],
        strips: 4,
        heart: 0,
        arms: &[WeaponId::JackalWhistle, WeaponId::TempleCats],
        unlock: Unlock::ReachHour(9),
    },
    HeroDef {
        id: HeroId::Nameless,
        name: "The Nameless",
        title: "Struck from Every Wall",
        gift: Gift::Unnamed,
        gift_text: "Relics grant and take 50% more. Rites grant half.",
        mods: &[(Stat::Linen, -6.0), (Stat::Might, -10.0), (Stat::Heka, -10.0)],
        strips: 5,
        heart: 2,
        arms: &[
            WeaponId::HuntingStick,
            WeaponId::CrackedCanopic,
            WeaponId::NoonSpear,
            WeaponId::StormSceptre,
        ],
        unlock: Unlock::SeeDawn,
    },
];
