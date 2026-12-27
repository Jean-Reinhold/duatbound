//! The twelve stats of a mummy, and the formulas that use them.

use std::ops::{AddAssign, Index, IndexMut};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Health,
    Regeneration,
    Armor,
    Dodge,
    Speed,
    Strength,
    Magic,
    AttackSpeed,
    Critical,
    Range,
    LifeSteal,
    Luck,
}

impl Stat {
    pub const COUNT: usize = 12;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Health,
        Self::Regeneration,
        Self::Armor,
        Self::Dodge,
        Self::Speed,
        Self::Strength,
        Self::Magic,
        Self::AttackSpeed,
        Self::Critical,
        Self::Range,
        Self::LifeSteal,
        Self::Luck,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Health => "Health",
            Self::Regeneration => "Regeneration",
            Self::Armor => "Armor",
            Self::Dodge => "Dodge",
            Self::Speed => "Speed",
            Self::Strength => "Strength",
            Self::Magic => "Magic",
            Self::AttackSpeed => "Attack speed",
            Self::Critical => "Critical chance",
            Self::Range => "Range",
            Self::LifeSteal => "Life steal",
            Self::Luck => "Luck",
        }
    }

    pub const fn unit(self) -> &'static str {
        match self {
            Self::Health | Self::Armor => "",
            Self::Regeneration => "/s",
            Self::LifeSteal => "/hit",
            _ => "%",
        }
    }

    /// What the stat does, for somebody who sees it for the first time.
    pub const fn help(self) -> &'static str {
        match self {
            Self::Health => "How much damage you can take.",
            Self::Regeneration => "Health you get back every second.",
            Self::Armor => "Lowers the damage of every hit.",
            Self::Dodge => "Chance that a hit misses you. 60% at most.",
            Self::Speed => "How fast you walk.",
            Self::Strength => "More damage with Strength weapons.",
            Self::Magic => "More damage with Magic weapons, fire and poison.",
            Self::AttackSpeed => "Every weapon attacks more often.",
            Self::Critical => "Chance that a hit deals double damage.",
            Self::Range => "Weapons reach farther, and blasts are bigger.",
            Self::LifeSteal => "Health you get back with every hit, for up to 4 hits a second.",
            Self::Luck => "More gold, more chests and better items.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats([f32; Stat::COUNT]);

/// One line of a relic or a level-up, for example `(Stat::Strength, 5.0)`.
pub type Mod = (Stat, f32);

impl Stats {
    pub fn add(&mut self, mods: &[Mod], factor: f32) {
        for &(stat, amount) in mods {
            self[stat] += amount * factor;
        }
    }

    pub fn of(mods: &[Mod]) -> Self {
        let mut stats = Self::default();
        stats.add(mods, 1.0);
        stats
    }

    pub fn max_health(&self) -> f32 {
        (BASE_HEALTH + self[Stat::Health]).round().max(1.0)
    }

    /// Health restored per second.
    pub fn regeneration_rate(&self) -> f32 {
        (BASE_REGENERATION + self[Stat::Regeneration]).max(0.0)
    }

    /// Factor on incoming damage. 30 armor halve it, negative armor raises it.
    pub fn damage_taken(&self) -> f32 {
        let armor = self[Stat::Armor];
        if armor >= 0.0 { 30.0 / (30.0 + armor) } else { 2.0 - 30.0 / (30.0 - armor) }
    }

    pub fn dodge_chance(&self) -> f32 {
        (self[Stat::Dodge] / 100.0).clamp(0.0, 0.6)
    }

    pub fn speed_factor(&self) -> f32 {
        (1.0 + self[Stat::Speed] / 100.0).clamp(0.4, 2.0)
    }

    /// Damage factor of weapons that use `school`, which is Strength or Magic.
    pub fn power(&self, school: Stat) -> f32 {
        (1.0 + self[school] / 100.0).max(0.1)
    }

    pub fn attack_speed_factor(&self) -> f32 {
        (1.0 + self[Stat::AttackSpeed] / 100.0).max(0.25)
    }

    pub fn range_factor(&self) -> f32 {
        (1.0 + self[Stat::Range] / 100.0).clamp(0.5, 2.5)
    }

    pub fn luck_factor(&self) -> f32 {
        (1.0 + self[Stat::Luck] / 100.0).max(0.2)
    }
}

pub const BASE_HEALTH: f32 = 24.0;

/// Health that a mummy without any bonus gets back in a second.
const BASE_REGENERATION: f32 = 0.2;

/// Hits in a second that Life steal heals with. A crowd takes fifty of them, and
/// nobody could die in it. The help of the stat names this number too.
pub(crate) const STEALING_HITS: f32 = 4.0;

/// An amount that no bonus makes up for.
pub const NEVER: f32 = f32::NEG_INFINITY;

impl Index<Stat> for Stats {
    type Output = f32;

    fn index(&self, stat: Stat) -> &f32 {
        &self.0[stat as usize]
    }
}

impl IndexMut<Stat> for Stats {
    fn index_mut(&mut self, stat: Stat) -> &mut f32 {
        &mut self.0[stat as usize]
    }
}

impl AddAssign for Stats {
    fn add_assign(&mut self, other: Self) {
        for (mine, theirs) in self.0.iter_mut().zip(other.0) {
            *mine += theirs;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armor_is_continuous_and_monotonic_through_zero() {
        let mut last = f32::INFINITY;
        for armor in -60..=60 {
            let taken = Stats::of(&[(Stat::Armor, armor as f32)]).damage_taken();
            assert!(taken < last, "armor {armor} must reduce damage further");
            last = taken;
        }
        assert!((Stats::default().damage_taken() - 1.0).abs() < 1e-6);
        assert!((Stats::of(&[(Stat::Armor, 30.0)]).damage_taken() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn extreme_curses_never_break_a_formula() {
        let cursed = Stats([-500.0; Stat::COUNT]);
        assert!(cursed.max_health() >= 1.0);
        assert!(cursed.speed_factor() > 0.0);
        assert!(cursed.attack_speed_factor() > 0.0);
        assert!(cursed.power(Stat::Strength) > 0.0);
        assert!(cursed.dodge_chance() >= 0.0);
        assert!(cursed.regeneration_rate() >= 0.0);
        assert!(cursed.damage_taken() < 2.0);
    }
}
