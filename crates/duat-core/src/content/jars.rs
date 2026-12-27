//! The four canopic jars. Every level-up fills one of them.

use super::ids;
use crate::rng::Rng;
use crate::stats::Stat;

ids!(Jar, JarDef, JARS, [Imsety, Hapi, Duamutef, Qebehsenuef]);

/// Level-ups in a jar at which it grants its first and its second power.
pub const JAR_OPENS_AT: [u8; 2] = [3, 7];

pub struct JarDef {
    pub id: Jar,
    pub name: &'static str,
    /// The son of Horus who guards it.
    pub guardian: &'static str,
    pub glyph: char,
    pub stats: [Stat; 3],
    /// The first and the second power.
    pub powers: [&'static str; 2],
}

pub static JARS: [JarDef; 4] = [
    JarDef {
        id: Jar::Imsety,
        name: "Body",
        guardian: "Imsety",
        glyph: '\u{1303E}',
        stats: [Stat::Health, Stat::Regeneration, Stat::Armor],
        powers: [
            "Linen scraps last twice as long and give back 10% more of the lost health.",
            "Once every hour, you survive a deadly hit with 30% health.",
        ],
    },
    JarDef {
        id: Jar::Hapi,
        name: "Breath",
        guardian: "Hapi",
        glyph: '\u{130F7}',
        stats: [Stat::Speed, Stat::Dodge, Stat::AttackSpeed],
        powers: [
            "After you dodge or pick up a scrap, you are 35% faster for 2 seconds.",
            "Every 9 seconds you get a shield that blocks one hit.",
        ],
    },
    JarDef {
        id: Jar::Duamutef,
        name: "Hunger",
        guardian: "Duamutef",
        glyph: '\u{130E5}',
        stats: [Stat::Strength, Stat::Critical, Stat::LifeSteal],
        powers: [
            "Critical hits heal 1 health, at most every 3 seconds.",
            "Normal enemies below 15% health die at once.",
        ],
    },
    JarDef {
        id: Jar::Qebehsenuef,
        name: "Spirit",
        guardian: "Qebehsenuef",
        glyph: '\u{13143}',
        stats: [Stat::Magic, Stat::Range, Stat::Luck],
        powers: ["Gold and scraps fly to you from twice as far.", "1 in 8 hits strikes twice."],
    },
];

/// A bonus offered when the mummy gains a level.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LevelUp {
    pub jar: Jar,
    pub stat: Stat,
    pub amount: f32,
    /// Zero to three. Higher tiers grant more.
    pub tier: u8,
}

/// Amount at the lowest tier.
const fn base_amount(stat: Stat) -> f32 {
    match stat {
        Stat::Health | Stat::Speed | Stat::Dodge | Stat::Critical => 3.0,
        Stat::Regeneration => 0.2,
        Stat::LifeSteal => 0.1,
        Stat::Armor => 1.0,
        Stat::Strength | Stat::AttackSpeed | Stat::Range => 5.0,
        Stat::Magic => 6.0,
        Stat::Luck => 7.0,
    }
}

const TIER_FACTOR: [f32; 4] = [1.0, 1.7, 2.5, 3.5];

impl LevelUp {
    pub fn roll(jar: Jar, tier: u8, rng: &mut Rng) -> Self {
        let stat = rng.pick(&jar.def().stats);
        let amount = base_amount(stat) * TIER_FACTOR[usize::from(tier)];
        // Healing comes in tenths of a health, everything else in whole numbers.
        let amount = match stat {
            Stat::Regeneration | Stat::LifeSteal => (amount * 10.0).round() / 10.0,
            _ => amount.round(),
        };
        Self { jar, stat, amount, tier }
    }
}
