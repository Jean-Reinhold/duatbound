//! The twelve hours of the night, after the regions of the Amduat.

use super::foes::FoeKind;

/// A rule that changes the arena for one hour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Omen {
    /// Streams cross the arena. Walkers slow down in them.
    Flood,
    /// Light reaches less far, and shades hunt.
    Darkness,
    /// Wind pushes the mummy.
    Gale,
    /// The ground erupts in marked places.
    FirePits,
}

impl Omen {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Flood => "Rivers cross the arena. Water slows you and your enemies.",
            Self::Darkness => "It is dark. Shades stay invisible until they are close.",
            Self::Gale => "Strong wind pushes you around.",
            Self::FirePits => "Fire bursts out of the ground. Leave the marked circles.",
        }
    }
}

/// Look of the arena. The renderer maps it to a palette and a floor pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Realm {
    Desert,
    River,
    Tomb,
    Abyss,
    Fire,
    Spine,
}

#[derive(Debug)]
pub struct HourDef {
    pub name: &'static str,
    pub line: &'static str,
    pub realm: Realm,
    pub omen: Option<Omen>,
    /// Seconds until the boss comes. Without a boss, the hour is over then.
    pub seconds: f32,
    /// Packs per second, averaged over the countdown.
    pub rate: f32,
    /// Living foes at which spawning pauses.
    pub crowd: usize,
    pub elites: u8,
    pub boss: Option<FoeKind>,
    pub foes: &'static [(FoeKind, f32)],
}

pub const LAST_HOUR: u8 = 12;

/// The heart is weighed after these hours.
pub const WEIGHINGS: [u8; 3] = [3, 6, 9];

pub static HOURS: [HourDef; LAST_HOUR as usize] = [
    HourDef {
        name: "The Western Gate",
        line: "The sun goes down behind you. The gate closes.",
        realm: Realm::Desert,
        omen: None,
        seconds: 30.0,
        rate: 0.55,
        crowd: 40,
        elites: 0,
        boss: Some(FoeKind::GateBaboon),
        foes: &[(FoeKind::Scarab, 10.0), (FoeKind::Locust, 2.0)],
    },
    HourDef {
        name: "The Waters of Wernes",
        line: "A river without a far bank.",
        realm: Realm::River,
        omen: Some(Omen::Flood),
        seconds: 35.0,
        rate: 0.65,
        crowd: 50,
        elites: 0,
        boss: Some(FoeKind::RedHippo),
        foes: &[(FoeKind::Scarab, 8.0), (FoeKind::Locust, 4.0), (FoeKind::Asp, 4.0)],
    },
    HourDef {
        name: "Water of the Lone Lord",
        line: "Something with your face waits on the shore.",
        realm: Realm::River,
        omen: None,
        seconds: 40.0,
        rate: 0.72,
        crowd: 60,
        elites: 1,
        boss: Some(FoeKind::Double),
        foes: &[
            (FoeKind::Scarab, 6.0),
            (FoeKind::Shabti, 5.0),
            (FoeKind::BaBird, 4.0),
            (FoeKind::Asp, 2.0),
        ],
    },
    HourDef {
        name: "Rosetau, the Sunken Road",
        line: "The boat is dragged over sand. Nobody speaks.",
        realm: Realm::Tomb,
        omen: Some(Omen::Darkness),
        seconds: 45.0,
        rate: 0.82,
        crowd: 70,
        elites: 1,
        boss: Some(FoeKind::WalkingSerpent),
        foes: &[
            (FoeKind::Asp, 5.0),
            (FoeKind::Scorpion, 5.0),
            (FoeKind::Shade, 3.0),
            (FoeKind::Scarab, 5.0),
        ],
    },
    HourDef {
        name: "The Cavern of Sokar",
        line: "The hill breathes.",
        realm: Realm::Tomb,
        omen: None,
        seconds: 45.0,
        rate: 0.8,
        crowd: 60,
        elites: 0,
        boss: Some(FoeKind::Colossus),
        foes: &[(FoeKind::Shabti, 5.0), (FoeKind::Scarab, 6.0), (FoeKind::Scorpion, 2.0)],
    },
    HourDef {
        name: "Where Two Suns Meet",
        line: "At the bottom of the night, the sun finds its own body.",
        realm: Realm::Abyss,
        omen: None,
        seconds: 50.0,
        rate: 0.98,
        crowd: 85,
        elites: 1,
        boss: Some(FoeKind::BlackSun),
        foes: &[
            (FoeKind::Jackal, 5.0),
            (FoeKind::IbisScribe, 4.0),
            (FoeKind::Shabti, 4.0),
            (FoeKind::Locust, 4.0),
        ],
    },
    HourDef {
        name: "The Sandbank",
        line: "The serpent drank the river here.",
        realm: Realm::Desert,
        omen: Some(Omen::Gale),
        seconds: 55.0,
        rate: 1.05,
        crowd: 95,
        elites: 2,
        boss: Some(FoeKind::Khamsin),
        foes: &[
            (FoeKind::Crocodile, 3.0),
            (FoeKind::Asp, 5.0),
            (FoeKind::SandWraith, 4.0),
            (FoeKind::Jackal, 4.0),
        ],
    },
    HourDef {
        name: "Vaults of the Veiled",
        line: "Ten doors. She is behind all of them.",
        realm: Realm::Tomb,
        omen: None,
        seconds: 50.0,
        rate: 1.05,
        crowd: 80,
        elites: 0,
        boss: Some(FoeKind::ScorpionQueen),
        foes: &[(FoeKind::Scorpion, 5.0), (FoeKind::Asp, 4.0), (FoeKind::Locust, 4.0)],
    },
    HourDef {
        name: "The Oarsmen's Rest",
        line: "Twelve oars, laid down. Nobody to lift them.",
        realm: Realm::Abyss,
        omen: Some(Omen::Darkness),
        seconds: 60.0,
        rate: 1.15,
        crowd: 105,
        elites: 2,
        boss: Some(FoeKind::LastOarsman),
        foes: &[
            (FoeKind::JarMimic, 4.0),
            (FoeKind::Guardian, 2.0),
            (FoeKind::BaBird, 5.0),
            (FoeKind::IbisScribe, 4.0),
            (FoeKind::Shade, 4.0),
        ],
    },
    HourDef {
        name: "The Blessed Drowned",
        line: "They float face down and wish you well.",
        realm: Realm::River,
        omen: Some(Omen::Flood),
        seconds: 60.0,
        rate: 1.25,
        crowd: 115,
        elites: 2,
        boss: Some(FoeKind::Drowned),
        foes: &[
            (FoeKind::Crocodile, 4.0),
            (FoeKind::Shade, 4.0),
            (FoeKind::ApepPriest, 2.5),
            (FoeKind::Locust, 5.0),
            (FoeKind::Asp, 4.0),
        ],
    },
    HourDef {
        name: "Pits of Fire",
        line: "Here the enemies of the sun burn, and hold no grudge against you in particular.",
        realm: Realm::Fire,
        omen: Some(Omen::FirePits),
        seconds: 60.0,
        rate: 1.32,
        crowd: 125,
        elites: 3,
        boss: Some(FoeKind::PitKeeper),
        foes: &[
            (FoeKind::Uraeus, 4.0),
            (FoeKind::Guardian, 2.5),
            (FoeKind::Jackal, 5.0),
            (FoeKind::ApepPriest, 2.0),
            (FoeKind::SandWraith, 4.0),
        ],
    },
    HourDef {
        name: "The Serpent's Spine",
        line: "Hold until dawn.",
        realm: Realm::Spine,
        omen: None,
        seconds: 50.0,
        rate: 1.1,
        crowd: 70,
        elites: 0,
        boss: Some(FoeKind::Apep),
        foes: &[
            (FoeKind::Asp, 5.0),
            (FoeKind::ApepPriest, 1.0),
            (FoeKind::Shade, 3.0),
            (FoeKind::Locust, 4.0),
        ],
    },
];

/// The yard where the ferryman teaches. Its clock starts with the last lesson.
pub static PRACTICE: HourDef = HourDef {
    name: "The Landing",
    line: "The night has not begun. The ferryman has time for you.",
    realm: Realm::Desert,
    omen: None,
    seconds: 15.0,
    rate: 0.75,
    crowd: 12,
    elites: 0,
    boss: Some(FoeKind::GateBaboon),
    foes: &[(FoeKind::Scarab, 10.0), (FoeKind::Locust, 2.0)],
};

/// The table entry for an hour. Hours after the twelfth repeat the second half.
pub fn hour(number: u8) -> &'static HourDef {
    let last = LAST_HOUR as usize;
    let index = usize::from(number.max(1)) - 1;
    if index < last { &HOURS[index] } else { &HOURS[last / 2 + (index - last) % (last / 2)] }
}

/// Factor on the life of foes at an hour.
pub fn life_scale(number: u8) -> f32 {
    let past = f32::from(number) - 1.0;
    let beyond = (f32::from(number) - f32::from(LAST_HOUR)).max(0.0);
    (1.0 + 0.30 * past + 0.062 * past * past) * 1.18_f32.powf(beyond)
}

/// Factor on the damage of foes at an hour.
pub fn damage_scale(number: u8) -> f32 {
    let past = f32::from(number) - 1.0;
    let beyond = (f32::from(number) - f32::from(LAST_HOUR)).max(0.0);
    (1.0 + 0.13 * past) * 1.06_f32.powf(beyond)
}
