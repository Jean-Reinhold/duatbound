//! Which drawing, size and colour belongs to each thing of the simulation.

use duat_core::content::foes::FoeKind;
use duat_core::content::gods::God;
use duat_core::content::heroes::HeroId;
use duat_core::content::hours::Realm;
use duat_core::content::weapons::{Beast, ShotLook, WeaponId};
use duat_core::world::{BoltLook, Loot};
use glam::Vec2;

// The build script makes one constant for each drawing. This table uses most.
#[allow(clippy::wildcard_imports)]
use crate::atlas::*;
use crate::gl::Color;

pub const INK: Color = Color::rgb(0x1a_12_24);
pub const LINEN: Color = Color::rgb(0xf3_e6_c4);
pub const LINEN_SHADE: Color = Color::rgb(0xc9_b2_82);
pub const GOLD: Color = Color::rgb(0xf4_b8_3a);
pub const SUN: Color = Color::rgb(0xff_d8_7a);
pub const FAIENCE: Color = Color::rgb(0x7f_e3_cf);
pub const CARNELIAN: Color = Color::rgb(0xe8_54_3a);
pub const POISON: Color = Color::rgb(0xa8_dc_48);
pub const EMBER: Color = Color::rgb(0xff_8a_2e);
pub const SAND: Color = Color::rgb(0xd9_ae_72);
pub const STORM: Color = Color::rgb(0x9f_c4_ff);
pub const VIOLET: Color = Color::rgb(0xa8_78_d8);
pub const WATER: Color = Color::rgb(0x5f_b8_d8);

pub struct FoeLook {
    pub sprite: Sprite,
    /// Height of a frame in world units.
    pub size: f32,
    /// The eye in each frame, in atlas pixels from its corner.
    pub eyes: [Vec2; 2],
    pub glow: Color,
    /// Steps per second at normal speed.
    pub pace: f32,
    /// Height above the ground.
    pub lift: f32,
}

pub fn foe(kind: FoeKind) -> FoeLook {
    let look = |sprite, size, eyes: [(f32, f32); 2], glow, pace, lift| FoeLook {
        sprite,
        size,
        eyes: eyes.map(Vec2::from),
        glow,
        pace,
        lift,
    };
    match kind {
        FoeKind::Scarab => {
            look(FOES_SCARAB, 58.0, [(103.0, 71.0), (103.0, 68.0)], CARNELIAN, 9.0, 0.0)
        }
        FoeKind::Locust => {
            look(FOES_LOCUST, 50.0, [(87.0, 74.0), (87.0, 69.0)], CARNELIAN, 16.0, 20.0)
        }
        FoeKind::Asp => look(FOES_ASP, 60.0, [(98.0, 66.0), (99.0, 68.0)], GOLD, 6.0, 0.0),
        FoeKind::Shabti => look(FOES_SHABTI, 74.0, [(74.0, 37.0), (79.0, 37.0)], LINEN, 5.0, 0.0),
        FoeKind::Jackal => look(FOES_JACKAL, 72.0, [(94.0, 42.5), (94.0, 41.5)], GOLD, 8.0, 0.0),
        FoeKind::Scorpion => {
            look(FOES_SCORPION, 68.0, [(81.0, 81.0), (81.0, 81.0)], CARNELIAN, 8.0, 0.0)
        }
        FoeKind::BaBird => {
            look(FOES_BA_BIRD, 68.0, [(98.0, 51.0), (98.0, 46.0)], VIOLET, 7.0, 26.0)
        }
        FoeKind::IbisScribe => {
            look(FOES_IBIS_SCRIBE, 80.0, [(74.0, 30.0), (74.0, 28.0)], STORM, 5.0, 0.0)
        }
        FoeKind::Crocodile => {
            look(FOES_CROCODILE, 104.0, [(78.5, 81.0), (67.0, 80.5)], POISON, 5.0, 0.0)
        }
        FoeKind::JarMimic => {
            look(FOES_JAR_MIMIC, 68.0, [(74.0, 48.5), (78.0, 54.5)], CARNELIAN, 6.0, 0.0)
        }
        FoeKind::Shade => look(FOES_SHADE, 76.0, [(75.0, 25.0), (75.0, 26.0)], STORM, 3.0, 4.0),
        FoeKind::Guardian => {
            look(FOES_GUARDIAN, 118.0, [(76.0, 27.5), (76.0, 27.5)], EMBER, 3.0, 0.0)
        }
        FoeKind::ApepPriest => {
            look(FOES_APEP_PRIEST, 80.0, [(77.0, 43.5), (77.0, 42.5)], POISON, 5.0, 0.0)
        }
        FoeKind::SandWraith => {
            look(FOES_SAND_WRAITH, 78.0, [(74.0, 29.5), (74.0, 30.5)], EMBER, 5.0, 8.0)
        }
        FoeKind::Uraeus => look(FOES_URAEUS, 72.0, [(72.0, 21.5), (72.0, 19.5)], EMBER, 3.0, 0.0),
        FoeKind::GateBaboon => {
            look(BOSSES_GATE_BABOON, 158.0, [(166.0, 98.0), (116.0, 68.0)], GOLD, 5.0, 0.0)
        }
        FoeKind::RedHippo => {
            look(BOSSES_RED_HIPPO, 182.0, [(186.0, 105.5), (137.0, 101.5)], GOLD, 4.0, 0.0)
        }
        FoeKind::Double => {
            look(BOSSES_DOUBLE, 132.0, [(141.0, 63.5), (195.0, 76.0)], CARNELIAN, 6.0, 0.0)
        }
        FoeKind::WalkingSerpent => {
            look(BOSSES_WALKING_SERPENT, 192.0, [(189.0, 39.5), (155.7, 31.8)], CARNELIAN, 5.0, 0.0)
        }
        FoeKind::Colossus => {
            look(BOSSES_COLOSSUS, 212.0, [(188.0, 86.0), (183.0, 103.0)], EMBER, 2.4, 0.0)
        }
        FoeKind::BlackSun => {
            look(BOSSES_BLACK_SUN, 200.0, [(134.0, 137.5), (136.0, 122.0)], SUN, 2.0, 20.0)
        }
        FoeKind::Khamsin => {
            look(BOSSES_KHAMSIN, 218.0, [(160.0, 69.5), (163.0, 68.5)], GOLD, 3.0, 6.0)
        }
        FoeKind::ScorpionQueen => {
            look(BOSSES_SCORPION_QUEEN, 200.0, [(182.0, 64.0), (179.0, 102.0)], CARNELIAN, 6.0, 0.0)
        }
        FoeKind::LastOarsman => {
            look(BOSSES_LAST_OARSMAN, 214.0, [(148.0, 63.0), (136.0, 90.0)], GOLD, 3.0, 0.0)
        }
        FoeKind::Drowned => {
            look(BOSSES_DROWNED, 192.0, [(144.0, 76.0), (142.0, 78.0)], SUN, 3.0, 0.0)
        }
        FoeKind::PitKeeper => {
            look(BOSSES_PIT_KEEPER, 176.0, [(136.0, 59.0), (156.0, 108.0)], EMBER, 6.0, 0.0)
        }
        FoeKind::Ammit => {
            look(BOSSES_AMMIT, 172.0, [(158.0, 104.0), (148.0, 89.0)], CARNELIAN, 5.0, 0.0)
        }
        FoeKind::Apep => {
            look(BOSSES_APEP_HEAD, 132.0, [(156.0, 98.0), (144.0, 72.0)], POISON, 1.0, 0.0)
        }
        FoeKind::ApepCoil => {
            look(BOSSES_APEP_COIL, 66.0, [(64.0, 64.0), (64.0, 64.0)], POISON, 1.0, 0.0)
        }
    }
}

/// Height of a hero in world units.
pub const HERO_SIZE: f32 = 80.0;

pub fn hero(id: HeroId) -> Sprite {
    match id {
        HeroId::Ankhu => HEROES_ANKHU,
        HeroId::Merit => HEROES_MERIT,
        HeroId::Senbi => HEROES_SENBI,
        HeroId::Ipy => HEROES_IPY,
        HeroId::Nefru => HEROES_NEFRU,
        HeroId::Hori => HEROES_HORI,
        HeroId::Djau => HEROES_DJAU,
        HeroId::Henut => HEROES_HENUT,
        HeroId::Kawit => HEROES_KAWIT,
        HeroId::Nameless => HEROES_NAMELESS,
    }
}

/// The glowing eye of a hero in the first frame, in atlas pixels.
pub fn hero_eye(id: HeroId) -> (Vec2, Color) {
    let (x, y, color) = match id {
        HeroId::Ankhu => (78.0, 35.0, 0x7f_e3_cf),
        HeroId::Merit => (78.0, 55.0, 0x7f_e3_cf),
        HeroId::Senbi => (77.0, 40.0, 0xf0_78_5a),
        HeroId::Ipy => (96.0, 46.0, 0xff_e0_8a),
        HeroId::Nefru => (77.0, 36.0, 0x4f_7b_e0),
        HeroId::Hori => (81.0, 34.0, 0xff_e0_8a),
        HeroId::Djau => (77.0, 35.0, 0xf0_78_5a),
        HeroId::Henut => (78.0, 35.0, 0xd3_f0_7a),
        HeroId::Kawit => (78.0, 35.0, 0x4f_7b_e0),
        HeroId::Nameless => (78.0, 35.0, 0xff_f6_dc),
    };
    (Vec2::new(x, y), Color::rgb(color))
}

/// Light and dark tone of the linen of a hero.
pub fn hero_linen(id: HeroId) -> (Color, Color) {
    match id {
        HeroId::Nameless => (Color::rgb(0x7d_5c_a0), Color::rgb(0x4b_2a_63)),
        _ => (LINEN, LINEN_SHADE),
    }
}

/// Drawing of a weapon and the length of its frame in world units.
pub fn weapon(id: WeaponId) -> (Sprite, f32) {
    match id {
        WeaponId::FalconBow => (WEAPONS_FALCON_BOW, 43.0),
        WeaponId::HuntingStick => (WEAPONS_HUNTING_STICK, 38.0),
        WeaponId::WedjatEye => (WEAPONS_WEDJAT_EYE, 38.0),
        WeaponId::Khopesh => (WEAPONS_KHOPESH, 53.0),
        WeaponId::LionessClaws => (WEAPONS_LIONESS_CLAWS, 41.0),
        WeaponId::RedBeer => (WEAPONS_RED_BEER, 38.0),
        WeaponId::SunDisk => (WEAPONS_SUN_DISK, 40.0),
        WeaponId::EmberCenser => (WEAPONS_EMBER_CENSER, 43.0),
        WeaponId::NoonSpear => (WEAPONS_NOON_SPEAR, 67.0),
        WeaponId::ReedPen => (WEAPONS_REED_PEN, 38.0),
        WeaponId::BreathScroll => (WEAPONS_BREATH_SCROLL, 40.0),
        WeaponId::SenetSticks => (WEAPONS_SENET_STICKS, 38.0),
        WeaponId::EmbalmersHook => (WEAPONS_EMBALMERS_HOOK, 62.0),
        WeaponId::CrackedCanopic => (WEAPONS_CRACKED_CANOPIC, 38.0),
        WeaponId::JackalWhistle => (WEAPONS_JACKAL_WHISTLE, 36.0),
        WeaponId::NileHarpoon => (WEAPONS_NILE_HARPOON, 62.0),
        WeaponId::CrocodileJaws => (WEAPONS_CROCODILE_JAWS, 58.0),
        WeaponId::FloodVase => (WEAPONS_FLOOD_VASE, 41.0),
        WeaponId::StormSceptre => (WEAPONS_STORM_SCEPTRE, 53.0),
        WeaponId::GaleFan => (WEAPONS_GALE_FAN, 46.0),
        WeaponId::SkyIronDagger => (WEAPONS_SKY_IRON_DAGGER, 43.0),
        WeaponId::Sistrum => (WEAPONS_SISTRUM, 41.0),
        WeaponId::TempleCats => (WEAPONS_TEMPLE_CATS, 34.0),
        WeaponId::IvoryDarts => (WEAPONS_IVORY_DARTS, 40.0),
    }
}

/// How a projectile turns while it flies.
#[derive(Clone, Copy, Debug)]
pub enum Turning {
    /// Points where it flies.
    Along,
    /// Turns per second.
    Spins(f32),
    Upright,
}

pub struct ShotDrawing {
    pub sprite: Sprite,
    pub size: f32,
    pub turning: Turning,
    pub light: Color,
    /// Zero for solid things, one for pure light.
    pub glow: f32,
}

pub fn shot(look: ShotLook) -> ShotDrawing {
    use Turning::{Along, Spins, Upright};
    let (sprite, size, turning, light, glow) = match look {
        ShotLook::Arrow => (SHOTS_ARROW, 34.0, Along, SUN, 0.0),
        ShotLook::Stick => (SHOTS_STICK, 36.0, Spins(2.6), SUN, 0.0),
        ShotLook::Ember => (SHOTS_EMBER, 26.0, Along, EMBER, 0.6),
        ShotLook::Ink => (SHOTS_INK, 26.0, Along, STORM, 0.0),
        ShotLook::Glyph => (SHOTS_GLYPH, 30.0, Upright, SUN, 0.3),
        ShotLook::Senet => (SHOTS_SENET, 28.0, Along, LINEN, 0.0),
        ShotLook::Harpoon => (SHOTS_HARPOON, 52.0, Along, FAIENCE, 0.0),
        ShotLook::Wave => (SHOTS_WAVE, 74.0, Along, WATER, 0.15),
        ShotLook::Dart => (SHOTS_DART, 26.0, Along, LINEN, 0.0),
        ShotLook::Jar => (SHOTS_JAR, 32.0, Spins(1.5), FAIENCE, 0.0),
        ShotLook::Beer => (SHOTS_BEER, 32.0, Spins(1.5), CARNELIAN, 0.0),
        ShotLook::Scarab => (SHOTS_SCARAB, 32.0, Along, GOLD, 0.2),
        ShotLook::Flame => (SHOTS_FLAME, 30.0, Along, EMBER, 0.6),
    };
    ShotDrawing { sprite, size, turning, light, glow }
}

pub fn bolt(look: BoltLook) -> (Sprite, f32, Color) {
    match look {
        BoltLook::Flame => (SHOTS_BOLT_FLAME, 30.0, EMBER),
        BoltLook::Drop => (SHOTS_BOLT_DROP, 28.0, WATER),
        BoltLook::Ink => (SHOTS_BOLT_INK, 27.0, VIOLET),
        BoltLook::Sting => (SHOTS_BOLT_STING, 26.0, CARNELIAN),
        BoltLook::Glyph => (SHOTS_BOLT_GLYPH, 32.0, VIOLET),
        BoltLook::Shard => (SHOTS_BOLT_SHARD, 26.0, CARNELIAN),
        BoltLook::Poison => (SHOTS_BOLT_VENOM, 28.0, POISON),
    }
}

pub fn beast(beast: Beast) -> (Sprite, f32, f32) {
    match beast {
        Beast::Jackal => (BEASTS_JACKAL, 64.0, 9.0),
        Beast::Cat => (BEASTS_CAT, 52.0, 8.0),
        Beast::Shabti => (BEASTS_SHABTI, 58.0, 6.0),
        Beast::Ba => (BEASTS_BA, 54.0, 7.0),
    }
}

pub fn loot(loot: Loot) -> (Sprite, f32, Color) {
    match loot {
        Loot::Gold(20) => (LOOT_DEBEN_20, 34.0, SUN),
        Loot::Gold(5) => (LOOT_DEBEN_5, 28.0, LINEN),
        Loot::Gold(_) => (LOOT_DEBEN_1, 23.0, EMBER),
        Loot::Bread => (LOOT_BREAD, 32.0, SUN),
        Loot::Chest => (LOOT_CHEST, 52.0, SUN),
    }
}

/// Colour of sparks and pulses of the weapons of a god.
pub fn god(god: God) -> Color {
    match god {
        God::Horus => SUN,
        God::Sekhmet => CARNELIAN,
        God::Ra => EMBER,
        God::Thoth => STORM,
        God::Anubis => VIOLET,
        God::Sobek => WATER,
        God::Set => STORM,
        God::Bastet => FAIENCE,
    }
}

/// Light and dressing of an arena.
pub struct RealmLook {
    /// Index in the floor shader.
    pub floor: i32,
    pub ambient: [f32; 3],
    pub dust: Color,
    /// Drawings that lie on the ground.
    pub litter: &'static [(Sprite, f32)],
    /// Drawings that stand outside the rim.
    pub walls: &'static [(Sprite, f32)],
}

pub fn realm(realm: Realm) -> RealmLook {
    match realm {
        Realm::Desert => RealmLook {
            floor: 0,
            ambient: [0.66, 0.52, 0.56],
            dust: SAND,
            litter: &[
                (PROPS_SKULL_OX, 54.0),
                (PROPS_RIBS, 76.0),
                (PROPS_POT_SHARDS, 46.0),
                (PROPS_DUNE_GRASS, 50.0),
                (PROPS_BURIED_FACE, 92.0),
            ],
            walls: &[(PROPS_OBELISK, 190.0), (PROPS_COLUMN, 210.0)],
        },
        Realm::River => RealmLook {
            floor: 1,
            ambient: [0.44, 0.54, 0.62],
            dust: Color::rgb(0x8a_9a_7c),
            litter: &[
                (PROPS_REEDS, 66.0),
                (PROPS_LOTUS_PADS, 60.0),
                (PROPS_OAR_BROKEN, 74.0),
                (PROPS_POT_SHARDS, 46.0),
            ],
            walls: &[(PROPS_COLUMN, 210.0), (PROPS_REEDS, 96.0)],
        },
        Realm::Tomb => RealmLook {
            floor: 2,
            ambient: [0.47, 0.39, 0.38],
            dust: Color::rgb(0xb8_9a_74),
            litter: &[
                (PROPS_SLAB_CRACKED, 70.0),
                (PROPS_CANOPIC_ROW, 64.0),
                (PROPS_POT_SHARDS, 46.0),
                (PROPS_OFFERING_TABLE, 66.0),
            ],
            walls: &[(PROPS_COLUMN, 210.0), (PROPS_STATUE_ANUBIS, 160.0)],
        },
        Realm::Abyss => RealmLook {
            floor: 3,
            ambient: [0.40, 0.45, 0.72],
            dust: Color::rgb(0x6a_80_c0),
            litter: &[
                (PROPS_STAR_LOTUS, 58.0),
                (PROPS_DROWNED_HAND, 66.0),
                (PROPS_OAR_BROKEN, 74.0),
            ],
            walls: &[(PROPS_STATUE_ANUBIS, 160.0), (PROPS_OBELISK, 190.0)],
        },
        Realm::Fire => RealmLook {
            floor: 4,
            ambient: [0.60, 0.38, 0.34],
            dust: Color::rgb(0x90_60_58),
            litter: &[
                (PROPS_BURNT_POST, 74.0),
                (PROPS_EMBER_ROCK, 58.0),
                (PROPS_SKULL_OX, 54.0),
                (PROPS_RIBS, 76.0),
            ],
            walls: &[(PROPS_COLUMN, 210.0), (PROPS_BURNT_POST, 110.0)],
        },
        Realm::Spine => RealmLook {
            floor: 5,
            ambient: [0.42, 0.36, 0.56],
            dust: Color::rgb(0x7a_60_90),
            litter: &[(PROPS_SERPENT_SCALE, 60.0), (PROPS_RIBS, 76.0)],
            walls: &[(PROPS_SERPENT_SCALE, 120.0), (PROPS_OBELISK, 190.0)],
        },
    }
}
