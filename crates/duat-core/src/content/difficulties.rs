//! Difficulty. Each level opens after a win on the one before it.

#[derive(Debug)]
pub struct DifficultyDef {
    pub name: &'static str,
    pub text: &'static str,
    pub foe_life: f32,
    pub foe_damage: f32,
    pub foe_speed: f32,
    pub spawn_rate: f32,
    /// Added to the elites of every hour from the second on.
    pub extra_elites: u8,
    /// Seconds before a boss acts again, relative to the normal game.
    pub boss_patience: f32,
}

pub const TOP_DIFFICULTY: u8 = 5;

pub static DIFFICULTIES: [DifficultyDef; TOP_DIFFICULTY as usize + 1] = [
    DifficultyDef {
        name: "Normal",
        text: "The standard game. Start here.",
        foe_life: 1.0,
        foe_damage: 1.0,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    DifficultyDef {
        name: "Hard",
        text: "Enemies have 15% more health and hit 10% harder.",
        foe_life: 1.15,
        foe_damage: 1.1,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    DifficultyDef {
        name: "Very hard",
        text: "Enemies have 30% more health and hit 25% harder.",
        foe_life: 1.3,
        foe_damage: 1.25,
        foe_speed: 1.0,
        spawn_rate: 1.0,
        extra_elites: 0,
        boss_patience: 1.0,
    },
    DifficultyDef {
        name: "Brutal",
        text: "Tougher still. One more golden enemy every hour, and bosses rest less.",
        foe_life: 1.5,
        foe_damage: 1.4,
        foe_speed: 1.03,
        spawn_rate: 1.05,
        extra_elites: 1,
        boss_patience: 0.8,
    },
    DifficultyDef {
        name: "Nightmare",
        text: "Enemies are faster, more of them come, and they hit 60% harder.",
        foe_life: 1.75,
        foe_damage: 1.6,
        foe_speed: 1.07,
        spawn_rate: 1.15,
        extra_elites: 1,
        boss_patience: 0.75,
    },
    DifficultyDef {
        name: "Apep",
        text: "Twice the health, almost twice the damage, and no rest.",
        foe_life: 2.0,
        foe_damage: 1.85,
        foe_speed: 1.1,
        spawn_rate: 1.25,
        extra_elites: 2,
        boss_patience: 0.65,
    },
];

/// The practice yard. Everybody hits softly there, and the boss takes its time.
pub static PRACTICE: DifficultyDef = DifficultyDef {
    name: "Practice",
    text: "",
    foe_life: 1.0,
    foe_damage: 0.5,
    foe_speed: 1.0,
    spawn_rate: 1.0,
    extra_elites: 0,
    boss_patience: 1.5,
};

pub fn difficulty(number: u8) -> &'static DifficultyDef {
    &DIFFICULTIES[usize::from(number.min(TOP_DIFFICULTY))]
}
