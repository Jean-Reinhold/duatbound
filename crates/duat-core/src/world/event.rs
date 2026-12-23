//! What happened in a step. The shell turns events into sound and light.

use glam::Vec2;

use crate::content::foes::FoeKind;
use crate::content::weapons::WeaponId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    Blow,
    Critical,
    Fire,
    Venom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BurstKind {
    Jar,
    Beer,
    Grave,
    Venom,
    Star,
    Sand,
    Slam,
    Fire,
    Emerge,
    Jaws,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loot {
    Deben(i32),
    Bread,
    Chest,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Fired {
        weapon: WeaponId,
        at: Vec2,
        aim: f32,
    },
    Pulse {
        weapon: WeaponId,
        at: Vec2,
        radius: f32,
    },
    Arc {
        from: Vec2,
        to: Vec2,
    },
    Ray {
        from: Vec2,
        to: Vec2,
        width: f32,
    },
    Struck {
        at: Vec2,
        amount: f32,
        kind: HitKind,
    },
    Slain {
        kind: FoeKind,
        at: Vec2,
        radius: f32,
        gilded: bool,
    },
    /// A foe that falls to sand when the hour ends.
    Crumbled {
        kind: FoeKind,
        at: Vec2,
        radius: f32,
    },
    Burst {
        kind: BurstKind,
        at: Vec2,
        radius: f32,
    },
    FoeShot {
        kind: FoeKind,
        at: Vec2,
    },
    /// A foe shows that it is about to attack.
    Warned {
        kind: FoeKind,
        at: Vec2,
    },
    Hurt {
        amount: f32,
        from: Vec2,
    },
    Evaded,
    Blocked,
    Rewrapped {
        amount: f32,
    },
    Stepped {
        from: Vec2,
        to: Vec2,
    },
    /// The mummy survived a killing blow.
    Risen,
    Fell,
    Picked {
        loot: Loot,
        at: Vec2,
    },
    BarqueComes,
    /// Apep swallows the barque.
    Eclipse,
    BossComes(FoeKind),
    BossRages(FoeKind),
    BossFalls {
        kind: FoeKind,
        at: Vec2,
    },
    HourEnds,
}
