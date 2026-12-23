//! Difficulty. Each seal opens after a dawn on the one before it.

#[derive(Debug)]
pub struct SealDef {
    pub name: &'static str,
    pub text: &'static str,
    pub foe_life: f32,
    pub foe_damage: f32,
    pub foe_speed: f32,
    pub spawn_rate: f32,
    /// Added to the elites of every hour from the second on.
    pub extra_elites: u8,
    /// Seconds before a boss acts again, relative to the open gate.
    pub boss_patience: f32,
}

pub const TOP_SEAL: u8 = 5;

pub static SEALS: [SealDef; TOP_SEAL as usize + 1] = [
    SealDef {
        name: "Open Gate",
        text: "The night as it was written.",
        foe_life: 1.0,
        foe_damage: 1.0,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    SealDef {
        name: "Seal of Clay",
        text: "Foes have 15% more life.",
        foe_life: 1.15,
        foe_damage: 1.0,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    SealDef {
        name: "Seal of Copper",
        text: "Foes have 20% more life and deal 15% more damage.",
        foe_life: 1.2,
        foe_damage: 1.15,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    SealDef {
        name: "Seal of Basalt",
        text: "One more elite each hour. Bosses rest less.",
        foe_life: 1.25,
        foe_damage: 1.2,
        foe_speed: 1.03,
        spawn_rate: 1.05,
        extra_elites: 1,
        boss_patience: 0.8,
    },
    SealDef {
        name: "Seal of Gold",
        text: "Foes are faster and more of them come.",
        foe_life: 1.35,
        foe_damage: 1.3,
        foe_speed: 1.07,
        spawn_rate: 1.15,
        extra_elites: 1,
        boss_patience: 0.75,
    },
    SealDef {
        name: "Seal of Apep",
        text: "The serpent knows your name.",
        foe_life: 1.5,
        foe_damage: 1.45,
        foe_speed: 1.1,
        spawn_rate: 1.25,
        extra_elites: 2,
        boss_patience: 0.65,
    },
];

pub fn seal(number: u8) -> &'static SealDef {
    &SEALS[usize::from(number.min(TOP_SEAL))]
}
