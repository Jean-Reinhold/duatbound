//! The four canopic jars. Every rite fills one of them.

use super::ids;
use crate::rng::Rng;
use crate::stats::Stat;

ids!(Jar, JarDef, JARS, [Imsety, Hapi, Duamutef, Qebehsenuef]);

/// Rites in a jar at which its first and second seal open.
pub const SEALS_OPEN_AT: [u8; 2] = [3, 7];

pub struct JarDef {
    pub id: Jar,
    pub name: &'static str,
    pub organ: &'static str,
    pub glyph: char,
    pub stats: [Stat; 3],
    /// What the first and the second seal grant.
    pub powers: [&'static str; 2],
}

pub static JARS: [JarDef; 4] = [
    JarDef {
        id: Jar::Imsety,
        name: "Imsety",
        organ: "liver",
        glyph: '\u{1303E}',
        stats: [Stat::Linen, Stat::Mending, Stat::Ward],
        powers: [
            "Linen scraps stay twice as long and restore 20% more.",
            "Once each hour, a killing blow leaves you at 30% linen.",
        ],
    },
    JarDef {
        id: Jar::Hapi,
        name: "Hapi",
        organ: "lungs",
        glyph: '\u{130F7}',
        stats: [Stat::Stride, Stat::Grace, Stat::Haste],
        powers: [
            "After you evade or rewrap, gain 35% Stride for 2 seconds.",
            "Every 9 seconds you hold a breath that stops one hit.",
        ],
    },
    JarDef {
        id: Jar::Duamutef,
        name: "Duamutef",
        organ: "stomach",
        glyph: '\u{130E5}',
        stats: [Stat::Might, Stat::Keen, Stat::Siphon],
        powers: [
            "Critical strikes restore 1 linen, up to twice a second.",
            "Common foes below 15% life die at once.",
        ],
    },
    JarDef {
        id: Jar::Qebehsenuef,
        name: "Qebehsenuef",
        organ: "bowels",
        glyph: '\u{13143}',
        stats: [Stat::Heka, Stat::Reach, Stat::Fortune],
        powers: [
            "Deben and scraps come to you from twice as far.",
            "One strike in eight hits a second time.",
        ],
    },
];

/// A stat offered when the mummy gains a level.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rite {
    pub jar: Jar,
    pub stat: Stat,
    pub amount: f32,
    /// Zero to three. Higher tiers grant more.
    pub tier: u8,
}

/// Amount of a common rite. Each tier adds the same again, less a little.
const fn base_amount(stat: Stat) -> f32 {
    match stat {
        Stat::Linen | Stat::Stride | Stat::Grace | Stat::Keen => 3.0,
        Stat::Mending | Stat::Siphon => 2.0,
        Stat::Ward => 1.0,
        Stat::Might | Stat::Haste | Stat::Reach => 5.0,
        Stat::Heka => 6.0,
        Stat::Fortune => 7.0,
    }
}

const TIER_FACTOR: [f32; 4] = [1.0, 1.7, 2.5, 3.5];

impl Rite {
    pub fn roll(jar: Jar, tier: u8, rng: &mut Rng) -> Self {
        let stat = rng.pick(&jar.def().stats);
        let amount = (base_amount(stat) * TIER_FACTOR[usize::from(tier)]).round();
        Self { jar, stat, amount, tier }
    }
}
