//! The twelve virtues that describe a mummy, and the formulas that use them.

use std::ops::{AddAssign, Index, IndexMut};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Linen,
    Mending,
    Ward,
    Grace,
    Stride,
    Might,
    Heka,
    Haste,
    Keen,
    Reach,
    Siphon,
    Fortune,
}

impl Stat {
    pub const COUNT: usize = 12;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Linen,
        Self::Mending,
        Self::Ward,
        Self::Grace,
        Self::Stride,
        Self::Might,
        Self::Heka,
        Self::Haste,
        Self::Keen,
        Self::Reach,
        Self::Siphon,
        Self::Fortune,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Linen => "Linen",
            Self::Mending => "Mending",
            Self::Ward => "Ward",
            Self::Grace => "Grace",
            Self::Stride => "Stride",
            Self::Might => "Might",
            Self::Heka => "Heka",
            Self::Haste => "Haste",
            Self::Keen => "Keen",
            Self::Reach => "Reach",
            Self::Siphon => "Siphon",
            Self::Fortune => "Fortune",
        }
    }

    /// The hieroglyph that stands for the stat in the interface.
    pub const fn glyph(self) -> char {
        match self {
            Self::Linen => '\u{1339B}',
            Self::Mending => '\u{132F9}',
            Self::Ward => '\u{13383}',
            Self::Grace => '\u{130E0}',
            Self::Stride => '\u{130BB}',
            Self::Might => '\u{130A1}',
            Self::Heka => '\u{13093}',
            Self::Haste => '\u{130D7}',
            Self::Keen => '\u{13080}',
            Self::Reach => '\u{13314}',
            Self::Siphon => '\u{13090}',
            Self::Fortune => '\u{13124}',
        }
    }

    pub const fn unit(self) -> &'static str {
        match self {
            Self::Linen | Self::Mending | Self::Ward => "",
            _ => "%",
        }
    }

    pub const fn help(self) -> &'static str {
        match self {
            Self::Linen => "Your health. You unravel at zero.",
            Self::Mending => "Linen restored every 10 seconds.",
            Self::Ward => "Reduces the damage you take. 30 Ward halves it.",
            Self::Grace => "Chance to evade a hit. The limit is 60%.",
            Self::Stride => "Movement speed.",
            Self::Might => "Damage of blades, bows and beasts.",
            Self::Heka => "Damage of magic, fire and venom.",
            Self::Haste => "Attack speed of every weapon.",
            Self::Keen => "Extra chance for a critical strike.",
            Self::Reach => "Range of weapons and size of blasts.",
            Self::Siphon => "Chance for a hit to restore 1 linen.",
            Self::Fortune => "More deben, more chests, better wares.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats([f32; Stat::COUNT]);

/// One line of a relic, rite or favour, for example `(Stat::Might, 5.0)`.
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

    pub fn max_linen(&self) -> f32 {
        (BASE_LINEN + self[Stat::Linen]).round().max(1.0)
    }

    /// Linen restored per second.
    pub fn mending_rate(&self) -> f32 {
        self[Stat::Mending].max(0.0) / 10.0
    }

    /// Factor on incoming damage. Negative Ward raises it.
    pub fn damage_taken(&self) -> f32 {
        let ward = self[Stat::Ward];
        if ward >= 0.0 { 30.0 / (30.0 + ward) } else { 2.0 - 30.0 / (30.0 - ward) }
    }

    pub fn evasion(&self) -> f32 {
        (self[Stat::Grace] / 100.0).clamp(0.0, 0.6)
    }

    pub fn stride_factor(&self) -> f32 {
        (1.0 + self[Stat::Stride] / 100.0).clamp(0.4, 2.0)
    }

    pub fn power(&self, school: Stat) -> f32 {
        (1.0 + self[school] / 100.0).max(0.1)
    }

    pub fn haste_factor(&self) -> f32 {
        (1.0 + self[Stat::Haste] / 100.0).max(0.25)
    }

    pub fn reach_factor(&self) -> f32 {
        (1.0 + self[Stat::Reach] / 100.0).clamp(0.5, 2.5)
    }

    pub fn fortune_factor(&self) -> f32 {
        (1.0 + self[Stat::Fortune] / 100.0).max(0.2)
    }
}

pub const BASE_LINEN: f32 = 24.0;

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
    fn ward_is_continuous_and_monotonic_through_zero() {
        let mut last = f32::INFINITY;
        for ward in -60..=60 {
            let taken = Stats::of(&[(Stat::Ward, ward as f32)]).damage_taken();
            assert!(taken < last, "ward {ward} must reduce damage further");
            last = taken;
        }
        assert!((Stats::default().damage_taken() - 1.0).abs() < 1e-6);
        assert!((Stats::of(&[(Stat::Ward, 30.0)]).damage_taken() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn extreme_curses_never_break_a_formula() {
        let cursed = Stats([-500.0; Stat::COUNT]);
        assert!(cursed.max_linen() >= 1.0);
        assert!(cursed.stride_factor() > 0.0);
        assert!(cursed.haste_factor() > 0.0);
        assert!(cursed.power(Stat::Might) > 0.0);
        assert!(cursed.evasion() >= 0.0);
        assert!(cursed.damage_taken() < 2.0);
    }
}
