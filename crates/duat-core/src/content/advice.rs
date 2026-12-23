//! Advice for things that a player meets for the first time during a run. The
//! tutorial covers the basics, this covers the rest.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Advice {
    Linen,
    Boat,
    Golden,
    Chest,
    Boss,
}

impl Advice {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Linen => "The hit tore off a scrap of linen. Pick it up, and you heal.",
            Self::Boat => "The sun boat is here. In its light you attack faster and heal.",
            Self::Golden => "A golden enemy is near. It is tough, but it always drops a chest.",
            Self::Chest => "You found a chest. You can open it after this hour.",
            Self::Boss => "The boss of this hour is here. Defeat it, and the hour is over.",
        }
    }
}
