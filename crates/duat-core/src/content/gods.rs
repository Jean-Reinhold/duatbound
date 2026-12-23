//! Patron gods. Weapons of the same god earn the god's favour.

use super::ids;
use crate::stats::{Mod, Stat};

ids!(God, GodDef, GODS, [Horus, Sekhmet, Ra, Thoth, Anubis, Sobek, Set, Bastet]);

pub struct GodDef {
    pub id: God,
    pub name: &'static str,
    pub domain: &'static str,
    pub glyph: char,
    /// Granted once for every weapon of this god after the first.
    pub favour: &'static [Mod],
}

pub static GODS: [GodDef; 8] = [
    GodDef {
        id: God::Horus,
        name: "Horus",
        domain: "the falcon",
        glyph: '\u{13143}',
        favour: &[(Stat::Reach, 6.0), (Stat::Keen, 4.0)],
    },
    GodDef {
        id: God::Sekhmet,
        name: "Sekhmet",
        domain: "the red lioness",
        glyph: '\u{130EC}',
        favour: &[(Stat::Might, 7.0), (Stat::Siphon, 2.0)],
    },
    GodDef {
        id: God::Ra,
        name: "Ra",
        domain: "the sun",
        glyph: '\u{131F6}',
        favour: &[(Stat::Heka, 8.0), (Stat::Mending, 2.0)],
    },
    GodDef {
        id: God::Thoth,
        name: "Thoth",
        domain: "the ibis",
        glyph: '\u{1315D}',
        favour: &[(Stat::Haste, 6.0), (Stat::Fortune, 6.0)],
    },
    GodDef {
        id: God::Anubis,
        name: "Anubis",
        domain: "the jackal",
        glyph: '\u{130E2}',
        favour: &[(Stat::Might, 4.0), (Stat::Heka, 4.0), (Stat::Linen, 2.0)],
    },
    GodDef {
        id: God::Sobek,
        name: "Sobek",
        domain: "the crocodile",
        glyph: '\u{1318A}',
        favour: &[(Stat::Linen, 5.0), (Stat::Ward, 2.0)],
    },
    GodDef {
        id: God::Set,
        name: "Set",
        domain: "the storm",
        glyph: '\u{130E9}',
        favour: &[(Stat::Heka, 5.0), (Stat::Keen, 5.0)],
    },
    GodDef {
        id: God::Bastet,
        name: "Bastet",
        domain: "the cat",
        glyph: '\u{130E0}',
        favour: &[(Stat::Grace, 4.0), (Stat::Stride, 4.0)],
    },
];
