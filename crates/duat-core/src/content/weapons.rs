//! The twenty-four weapons, three for each patron god.

use super::gods::God;
use super::ids;
use crate::stats::{Stat, Stats};

ids!(
    WeaponId,
    WeaponDef,
    WEAPONS,
    [
        FalconBow,
        HuntingStick,
        WedjatEye,
        Khopesh,
        LionessClaws,
        RedBeer,
        SunDisk,
        EmberCenser,
        NoonSpear,
        ReedPen,
        BreathScroll,
        SenetSticks,
        EmbalmersHook,
        CrackedCanopic,
        JackalWhistle,
        NileHarpoon,
        CrocodileJaws,
        FloodVase,
        StormSceptre,
        GaleFan,
        SkyIronDagger,
        Sistrum,
        TempleCats,
        IvoryDarts,
    ]
);

pub const RANKS: usize = 4;

/// A value for each rank, from I to IV.
pub type ByRank<T> = [T; RANKS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotLook {
    Arrow,
    Stick,
    Ember,
    Ink,
    Glyph,
    Senet,
    Harpoon,
    Wave,
    Dart,
    Jar,
    Beer,
    Scarab,
    Flame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beast {
    Jackal,
    Cat,
    Shabti,
    Ba,
}

/// What a hit leaves on a foe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Inflict {
    /// Share of the hit dealt again as fire over two seconds.
    Burn(f32),
    /// Stacks of poison. Each stack bites every half second.
    Poison(f32),
    /// Speed factor and seconds.
    Slow(f32, f32),
}

/// How a weapon attacks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    /// Swings through an arc around the mummy.
    Sweep { arc: f32, time: f32 },
    /// Stabs in a line and returns.
    Thrust { width: f32, time: f32 },
    /// Looses projectiles.
    Volley {
        look: ShotLook,
        speed: f32,
        count: ByRank<u8>,
        /// Rolls between one and `count` projectiles for every throw.
        gamble: bool,
        spread: f32,
        pierce: ByRank<u8>,
        homing: f32,
        radius: f32,
    },
    /// Flies out, passes through everything, and returns.
    Boomerang { speed: f32, count: ByRank<u8> },
    /// Circles the mummy without pause.
    Orbit { count: ByRank<u8>, radius: f32, spin: f32 },
    /// Rings out around the mummy.
    Pulse,
    /// Jumps from foe to foe.
    Chain { jumps: ByRank<u8> },
    /// Arcs over the front line and bursts. `pool` slows and hurts for a time.
    Lob { look: ShotLook, blast: f32, pool: bool },
    /// Burns everything along a ray.
    Beam { width: f32 },
    /// Keeps beasts that hunt on their own.
    Servant { beast: Beast, count: ByRank<u8> },
}

pub struct WeaponDef {
    pub id: WeaponId,
    pub name: &'static str,
    pub god: God,
    /// `Stat::Strength` or `Stat::Magic`: the stat that scales the damage.
    pub school: Stat,
    pub damage: ByRank<f32>,
    /// Seconds between attacks without the stat.
    pub cooldown: ByRank<f32>,
    pub range: f32,
    /// Chance of a critical strike in percent, before the stat.
    pub crit: f32,
    pub crit_factor: f32,
    /// Negative values pull.
    pub knock: f32,
    /// Added to the stat of the mummy for hits of this weapon.
    pub life_steal: f32,
    pub inflict: Option<Inflict>,
    pub pattern: Pattern,
    pub price: i32,
    pub blurb: &'static str,
}

impl WeaponDef {
    /// Damage per second against a single foe, to compare weapons. Weapons that
    /// hit crowds do more than this.
    pub fn damage_per_second(&self, rank: u8, stats: &Stats) -> f32 {
        let rank = usize::from(rank);
        let speed = stats.attack_speed_factor();
        let mut rate = speed / self.cooldown[rank];
        let hits = match self.pattern {
            Pattern::Volley { count, gamble: true, .. } => {
                f32::midpoint(1.0, f32::from(count[rank]))
            }
            Pattern::Volley { count, .. } | Pattern::Servant { count, .. } => {
                f32::from(count[rank])
            }
            // Once on the way out and once on the way back.
            Pattern::Boomerang { count, .. } => 2.0 * f32::from(count[rank]),
            // Every disk passes a foe once in each turn.
            Pattern::Orbit { count, spin, .. } => {
                rate = spin * speed.sqrt() / std::f32::consts::TAU;
                f32::from(count[rank])
            }
            _ => 1.0,
        };
        let burn = match self.inflict {
            Some(Inflict::Burn(share)) => 1.0 + share,
            _ => 1.0,
        };
        let critical = ((self.crit + stats[Stat::Critical]) / 100.0).clamp(0.0, 1.0);
        let critical = 1.0 + critical * (self.crit_factor - 1.0);
        self.damage[rank] * stats.power(self.school) * hits * burn * critical * rate
    }

    /// Weapons that need the mummy close to its target.
    pub fn is_melee(&self) -> bool {
        matches!(self.pattern, Pattern::Sweep { .. } | Pattern::Thrust { .. })
    }
}

const BASE: WeaponDef = WeaponDef {
    id: WeaponId::FalconBow,
    name: "",
    god: God::Horus,
    school: Stat::Strength,
    damage: [0.0; 4],
    cooldown: [1.0; 4],
    range: 100.0,
    crit: 4.0,
    crit_factor: 2.0,
    knock: 60.0,
    life_steal: 0.0,
    inflict: None,
    pattern: Pattern::Pulse,
    price: 18,
    blurb: "",
};

pub static WEAPONS: [WeaponDef; 24] = [
    WeaponDef {
        id: WeaponId::FalconBow,
        name: "Falcon Bow",
        god: God::Horus,
        damage: [12.0, 18.0, 27.0, 41.0],
        cooldown: [0.92, 0.85, 0.77, 0.68],
        range: 380.0,
        crit: 8.0,
        pattern: Pattern::Volley {
            look: ShotLook::Arrow,
            speed: 640.0,
            count: [1, 1, 1, 1],
            gamble: false,
            spread: 0.0,
            pierce: [1, 1, 2, 2],
            homing: 0.0,
            radius: 6.0,
        },
        blurb: "Shoots one arrow at the nearest enemy.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::HuntingStick,
        name: "Hunting Stick",
        god: God::Horus,
        damage: [8.0, 12.0, 18.0, 27.0],
        cooldown: [1.45, 1.35, 1.25, 1.1],
        range: 250.0,
        crit: 5.0,
        knock: 70.0,
        pattern: Pattern::Boomerang { speed: 430.0, count: [1, 1, 2, 2] },
        price: 19,
        blurb: "Flies out, turns, and hits again on the way back.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::WedjatEye,
        name: "Wedjat Eye",
        god: God::Horus,
        school: Stat::Magic,
        damage: [15.0, 23.0, 35.0, 53.0],
        cooldown: [1.9, 1.78, 1.65, 1.48],
        range: 330.0,
        knock: 20.0,
        pattern: Pattern::Beam { width: 15.0 },
        price: 21,
        blurb: "A ray that hits every enemy in a line.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::Khopesh,
        name: "Khopesh",
        god: God::Sekhmet,
        damage: [13.0, 20.0, 30.0, 45.0],
        cooldown: [1.05, 0.98, 0.9, 0.8],
        range: 112.0,
        crit: 5.0,
        knock: 130.0,
        pattern: Pattern::Sweep { arc: 2.7, time: 0.24 },
        price: 18,
        blurb: "Cuts in a wide arc and pushes enemies back.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::LionessClaws,
        name: "Lioness Claws",
        god: God::Sekhmet,
        damage: [6.0, 9.0, 13.5, 20.0],
        cooldown: [0.44, 0.41, 0.38, 0.34],
        range: 86.0,
        crit: 10.0,
        knock: 30.0,
        life_steal: 0.1,
        pattern: Pattern::Sweep { arc: 1.4, time: 0.13 },
        price: 19,
        blurb: "Very fast at close range. Every hit heals you a little.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::RedBeer,
        name: "Jug of Red Beer",
        god: God::Sekhmet,
        school: Stat::Magic,
        damage: [9.0, 14.0, 21.0, 32.0],
        cooldown: [2.3, 2.15, 2.0, 1.8],
        range: 320.0,
        knock: 40.0,
        inflict: Some(Inflict::Slow(0.6, 1.5)),
        pattern: Pattern::Lob { look: ShotLook::Beer, blast: 78.0, pool: true },
        price: 20,
        blurb: "Leaves a pool that slows and hurts enemies.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::SunDisk,
        name: "Sun Disk",
        god: God::Ra,
        school: Stat::Magic,
        damage: [8.0, 10.5, 14.0, 20.0],
        cooldown: [0.55, 0.52, 0.48, 0.44],
        range: 96.0,
        knock: 45.0,
        inflict: Some(Inflict::Burn(0.5)),
        pattern: Pattern::Orbit { count: [1, 2, 3, 3], radius: 92.0, spin: 2.9 },
        price: 21,
        blurb: "Circles around you and burns what it touches.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::EmberCenser,
        name: "Ember Censer",
        god: God::Ra,
        school: Stat::Magic,
        damage: [3.5, 5.0, 7.5, 11.0],
        cooldown: [0.95, 0.88, 0.8, 0.7],
        range: 165.0,
        crit: 2.0,
        knock: 20.0,
        inflict: Some(Inflict::Burn(1.0)),
        pattern: Pattern::Volley {
            look: ShotLook::Ember,
            speed: 330.0,
            count: [4, 5, 6, 7],
            gamble: false,
            spread: 0.85,
            pierce: [1, 1, 2, 2],
            homing: 0.0,
            radius: 9.0,
        },
        price: 19,
        blurb: "Sprays a short cone of fire.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::NoonSpear,
        name: "Spear of Noon",
        god: God::Ra,
        damage: [14.0, 21.0, 32.0, 48.0],
        cooldown: [1.1, 1.02, 0.94, 0.84],
        range: 165.0,
        crit: 6.0,
        knock: 90.0,
        inflict: Some(Inflict::Burn(0.35)),
        pattern: Pattern::Thrust { width: 17.0, time: 0.26 },
        blurb: "Stabs through a whole line of enemies.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::ReedPen,
        name: "Reed Pen",
        god: God::Thoth,
        school: Stat::Magic,
        damage: [6.0, 9.0, 13.0, 19.0],
        cooldown: [0.42, 0.39, 0.36, 0.32],
        range: 330.0,
        crit: 5.0,
        knock: 20.0,
        pattern: Pattern::Volley {
            look: ShotLook::Ink,
            speed: 560.0,
            count: [1, 1, 1, 1],
            gamble: false,
            spread: 0.0,
            pierce: [0, 0, 1, 1],
            homing: 1.6,
            radius: 6.0,
        },
        blurb: "Fires quick drops of magic ink.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::BreathScroll,
        name: "Scroll of Breathings",
        god: God::Thoth,
        school: Stat::Magic,
        damage: [7.5, 9.5, 12.5, 16.5],
        cooldown: [1.5, 1.42, 1.34, 1.22],
        range: 420.0,
        knock: 30.0,
        pattern: Pattern::Volley {
            look: ShotLook::Glyph,
            speed: 300.0,
            count: [3, 4, 5, 6],
            gamble: false,
            spread: 2.2,
            pierce: [0, 0, 0, 0],
            homing: 6.5,
            radius: 10.0,
        },
        price: 20,
        blurb: "Sends out signs that chase enemies.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::SenetSticks,
        name: "Senet Sticks",
        god: God::Thoth,
        damage: [9.5, 14.0, 21.0, 31.0],
        cooldown: [1.05, 0.98, 0.9, 0.8],
        range: 270.0,
        crit: 7.0,
        pattern: Pattern::Volley {
            look: ShotLook::Senet,
            speed: 480.0,
            count: [4, 5, 5, 6],
            gamble: true,
            spread: 0.5,
            pierce: [0, 1, 1, 2],
            homing: 0.0,
            radius: 8.0,
        },
        blurb: "Throws a random number of sticks.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::EmbalmersHook,
        name: "Embalmer's Hook",
        god: God::Anubis,
        damage: [12.0, 18.0, 27.0, 41.0],
        cooldown: [1.2, 1.12, 1.03, 0.92],
        range: 185.0,
        crit: 9.0,
        knock: -120.0,
        pattern: Pattern::Thrust { width: 16.0, time: 0.3 },
        blurb: "Hooks distant enemies and pulls them in.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::CrackedCanopic,
        name: "Cracked Canopic Jar",
        god: God::Anubis,
        school: Stat::Magic,
        damage: [19.0, 29.0, 44.0, 66.0],
        cooldown: [2.3, 2.15, 2.0, 1.8],
        range: 330.0,
        knock: 160.0,
        pattern: Pattern::Lob { look: ShotLook::Jar, blast: 84.0, pool: false },
        price: 21,
        blurb: "Explodes and throws enemies apart.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::JackalWhistle,
        name: "Jackal Whistle",
        god: God::Anubis,
        school: Stat::Magic,
        damage: [8.0, 11.0, 15.0, 21.0],
        cooldown: [0.75, 0.72, 0.68, 0.62],
        range: 340.0,
        crit: 5.0,
        knock: 50.0,
        pattern: Pattern::Servant { beast: Beast::Jackal, count: [1, 2, 2, 3] },
        price: 22,
        blurb: "Calls spirit jackals that hunt for you.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::NileHarpoon,
        name: "Nile Harpoon",
        god: God::Sobek,
        damage: [22.0, 33.0, 49.0, 72.0],
        cooldown: [1.65, 1.55, 1.45, 1.3],
        range: 420.0,
        crit: 6.0,
        knock: 230.0,
        pattern: Pattern::Volley {
            look: ShotLook::Harpoon,
            speed: 580.0,
            count: [1, 1, 1, 1],
            gamble: false,
            spread: 0.0,
            pierce: [2, 3, 4, 6],
            homing: 0.0,
            radius: 11.0,
        },
        price: 21,
        blurb: "One heavy throw that goes through a crowd.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::CrocodileJaws,
        name: "Crocodile Jaws",
        god: God::Sobek,
        damage: [27.0, 41.0, 62.0, 93.0],
        cooldown: [1.7, 1.58, 1.45, 1.28],
        range: 100.0,
        crit: 5.0,
        knock: 60.0,
        life_steal: 0.3,
        pattern: Pattern::Thrust { width: 40.0, time: 0.28 },
        price: 20,
        blurb: "A slow, huge bite right in front of you. It heals you too.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::FloodVase,
        name: "Vase of the Flood",
        god: God::Sobek,
        school: Stat::Magic,
        damage: [10.0, 15.0, 22.0, 33.0],
        cooldown: [1.75, 1.64, 1.52, 1.36],
        range: 300.0,
        crit: 2.0,
        knock: 170.0,
        pattern: Pattern::Volley {
            look: ShotLook::Wave,
            speed: 260.0,
            count: [1, 1, 1, 2],
            gamble: false,
            spread: 1.2,
            pierce: [99, 99, 99, 99],
            homing: 0.0,
            radius: 30.0,
        },
        price: 20,
        blurb: "A slow wave that carries enemies away.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::StormSceptre,
        name: "Storm Sceptre",
        god: God::Set,
        school: Stat::Magic,
        damage: [12.0, 17.0, 25.0, 37.0],
        cooldown: [1.4, 1.3, 1.2, 1.05],
        range: 290.0,
        crit: 6.0,
        knock: 25.0,
        pattern: Pattern::Chain { jumps: [2, 3, 4, 6] },
        price: 21,
        blurb: "Lightning that jumps between enemies.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::GaleFan,
        name: "Fan of Gales",
        god: God::Set,
        school: Stat::Magic,
        damage: [8.0, 12.0, 18.0, 27.0],
        cooldown: [1.6, 1.5, 1.38, 1.22],
        range: 132.0,
        crit: 3.0,
        knock: 260.0,
        pattern: Pattern::Pulse,
        blurb: "Blows away everything around you.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::SkyIronDagger,
        name: "Sky-iron Dagger",
        god: God::Set,
        damage: [7.0, 10.5, 16.0, 24.0],
        cooldown: [0.6, 0.55, 0.5, 0.44],
        range: 108.0,
        crit: 25.0,
        crit_factor: 2.6,
        knock: 30.0,
        pattern: Pattern::Thrust { width: 12.0, time: 0.15 },
        price: 19,
        blurb: "Quick stabs with many critical hits.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::Sistrum,
        name: "Sistrum",
        god: God::Bastet,
        school: Stat::Magic,
        damage: [6.0, 9.0, 13.5, 20.0],
        cooldown: [1.15, 1.07, 0.98, 0.86],
        range: 118.0,
        knock: 30.0,
        inflict: Some(Inflict::Slow(0.65, 1.2)),
        pattern: Pattern::Pulse,
        blurb: "Its rattle hurts and slows everyone near you.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::TempleCats,
        name: "Temple Cats",
        god: God::Bastet,
        damage: [9.5, 13.0, 18.0, 25.0],
        cooldown: [0.55, 0.52, 0.48, 0.42],
        range: 320.0,
        crit: 15.0,
        knock: 20.0,
        pattern: Pattern::Servant { beast: Beast::Cat, count: [1, 2, 2, 3] },
        price: 21,
        blurb: "Calls cats that attack for you.",
        ..BASE
    },
    WeaponDef {
        id: WeaponId::IvoryDarts,
        name: "Ivory Darts",
        god: God::Bastet,
        damage: [4.5, 6.5, 9.5, 14.0],
        cooldown: [0.82, 0.76, 0.7, 0.62],
        range: 250.0,
        crit: 12.0,
        knock: 25.0,
        pattern: Pattern::Volley {
            look: ShotLook::Dart,
            speed: 520.0,
            count: [3, 3, 4, 5],
            gamble: false,
            spread: 0.42,
            pierce: [0, 0, 0, 1],
            homing: 0.0,
            radius: 6.0,
        },
        blurb: "Throws a fan of darts.",
        ..BASE
    },
];
