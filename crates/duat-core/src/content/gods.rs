//! Patron gods. Two or more weapons of the same god earn a bonus.

use super::ids;
use crate::stats::{Mod, Stat};

ids!(God, GodDef, GODS, [Horus, Sekhmet, Ra, Thoth, Anubis, Sobek, Set, Bastet]);

pub struct GodDef {
    pub id: God,
    pub name: &'static str,
    pub domain: &'static str,
    pub glyph: char,
    /// Granted once for every weapon of this god after the first.
    pub bonus: &'static [Mod],
}

pub static GODS: [GodDef; 8] = [
    GodDef {
        id: God::Horus,
        name: "Horus",
        domain: "the falcon",
        glyph: '\u{13143}',
        bonus: &[(Stat::Range, 6.0), (Stat::Critical, 4.0)],
    },
    GodDef {
        id: God::Sekhmet,
        name: "Sekhmet",
        domain: "the red lioness",
        glyph: '\u{130EC}',
        bonus: &[(Stat::Strength, 7.0), (Stat::LifeSteal, 2.0)],
    },
    GodDef {
        id: God::Ra,
        name: "Ra",
        domain: "the sun",
        glyph: '\u{131F6}',
        bonus: &[(Stat::Magic, 8.0), (Stat::Regeneration, 2.0)],
    },
    GodDef {
        id: God::Thoth,
        name: "Thoth",
        domain: "the ibis",
        glyph: '\u{1315D}',
        bonus: &[(Stat::AttackSpeed, 6.0), (Stat::Luck, 6.0)],
    },
    GodDef {
        id: God::Anubis,
        name: "Anubis",
        domain: "the jackal",
        glyph: '\u{130E2}',
        bonus: &[(Stat::Strength, 4.0), (Stat::Magic, 4.0), (Stat::Health, 2.0)],
    },
    GodDef {
        id: God::Sobek,
        name: "Sobek",
        domain: "the crocodile",
        glyph: '\u{1318A}',
        bonus: &[(Stat::Health, 5.0), (Stat::Armor, 2.0)],
    },
    GodDef {
        id: God::Set,
        name: "Set",
        domain: "the storm",
        glyph: '\u{130E9}',
        bonus: &[(Stat::Magic, 5.0), (Stat::Critical, 5.0)],
    },
    GodDef {
        id: God::Bastet,
        name: "Bastet",
        domain: "the cat",
        glyph: '\u{130E0}',
        bonus: &[(Stat::Dodge, 4.0), (Stat::Speed, 4.0)],
    },
];
