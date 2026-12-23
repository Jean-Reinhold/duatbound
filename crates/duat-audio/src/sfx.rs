//! The effects. Each is a small recipe of a few voices.

use crate::synth::{
    BELL, BRONZE, CLAY, GONG, Mix, Noise, WOOD, air, glide, grains, pitch, pluck, rumble, strike,
    voice,
};

macro_rules! effects {
    ($($name:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Sfx { $($name),+ }

        impl Sfx {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];
        }
    };
}

effects!(
    // Weapons
    Bow,
    Throw,
    Slash,
    Claw,
    Thrust,
    Bite,
    Ink,
    Chant,
    Rattle,
    Gust,
    Beam,
    Spark,
    Pour,
    Toss,
    JarBreak,
    Splash,
    Ember,
    // Blows and deaths
    Hit,
    HitHeavy,
    Critical,
    FoeDies,
    FoeDiesBig,
    GildedDies,
    BossComes,
    BossRages,
    BossFalls,
    // The mummy
    Hurt,
    Dodge,
    Block,
    Rewrap,
    Dash,
    Risen,
    Fall,
    // Loot
    Gold,
    GoldBig,
    Bread,
    Chest,
    // The arena
    Warn,
    FoeShot,
    Slam,
    Fire,
    Emerge,
    Jaws,
    Barque,
    Eclipse,
    HourStarts,
    HourEnds,
    LastSeconds,
    // The interface
    UiMove,
    UiPick,
    UiBuy,
    UiRefuse,
    UiReroll,
    UiLock,
    Upgrade,
    LevelUp,
    Justified,
    Guilty,
    Dawn,
);

/// Notes of the mode of the music, from D4.
const D4: f32 = 62.0;
const F4_SHARP: f32 = 66.0;
const A4: f32 = 69.0;
const D5: f32 = 74.0;

impl Sfx {
    /// Mono samples. The same effect always gives the same samples.
    pub fn render(self) -> Vec<f32> {
        let mix = Mix::default();
        match self {
            Self::Bow => mix
                .add(0.0, 1.0, &pluck(0.18, 118.0, 0.7, 1))
                .add(0.01, 0.5, &air(0.15, 1900.0, 900.0, 0.7, 0.1, 2))
                .done(0.6),
            Self::Throw => mix.add(0.0, 1.0, &air(0.17, 850.0, 1500.0, 0.6, 0.35, 3)).done(0.5),
            Self::Slash => mix
                .add(0.0, 1.0, &air(0.2, 2100.0, 650.0, 0.6, 0.25, 4))
                .add(0.02, 0.10, &strike(0.16, 1250.0, &BRONZE))
                .done(0.6),
            Self::Claw => mix
                .add(0.0, 0.8, &air(0.08, 2400.0, 1300.0, 0.6, 0.2, 5))
                .add(0.03, 0.9, &air(0.08, 2200.0, 1200.0, 0.6, 0.2, 6))
                .add(0.06, 1.0, &air(0.09, 2000.0, 1000.0, 0.6, 0.2, 7))
                .done(0.5),
            Self::Thrust => mix
                .add(0.0, 1.0, &air(0.13, 1100.0, 2200.0, 0.6, 0.4, 8))
                .add(0.05, 0.08, &strike(0.1, 1500.0, &BRONZE))
                .done(0.5),
            Self::Bite => mix
                .add(0.0, 0.8, &strike(0.12, 330.0, &WOOD))
                .add(0.035, 1.0, &strike(0.16, 235.0, &WOOD))
                .add(0.03, 0.8, &glide(0.16, 170.0, 70.0, 20.0))
                .done(0.7),
            Self::Ink => mix
                .add(0.0, 1.0, &glide(0.07, 1050.0, 620.0, 45.0))
                .add(0.0, 0.3, &air(0.05, 1500.0, 900.0, 0.8, 0.1, 9))
                .done(0.42),
            Self::Chant => mix
                .add(0.0, 1.0, &voice(0.34, 147.0, 155.0, (560.0, 1050.0), 0.15, 10))
                .add(0.0, 0.7, &voice(0.34, 220.0, 220.0, (560.0, 1050.0), 0.1, 11))
                .done(0.5),
            Self::Rattle => {
                let mut mix = mix;
                for step in 0..6 {
                    let shake = air(0.045, 3500.0, 2900.0, 0.5, 0.08, 20 + step);
                    let ring = strike(0.07, 1650.0 + 170.0 * step as f32, &BRONZE);
                    let at = step as f32 * 0.032;
                    mix = mix.add(at, 0.8, &shake).add(at, 0.22, &ring);
                }
                mix.done(0.42)
            }
            Self::Gust => mix
                .add(0.0, 1.0, &air(0.42, 380.0, 950.0, 0.8, 0.3, 12))
                .add(0.0, 0.7, &rumble(0.36, 420.0, 160.0, 0.2, 13))
                .done(0.6),
            Self::Beam => mix
                .add(0.0, 0.6, &strike(0.36, 587.0, &BELL))
                .add(0.0, 0.4, &strike(0.36, 880.0, &BELL))
                .add(0.0, 0.8, &air(0.3, 2600.0, 1500.0, 0.3, 0.1, 14))
                .done(0.5),
            Self::Spark => mix
                .add(0.0, 1.0, &grains(0.24, 420.0, 2300.0, 15))
                .add(0.0, 0.5, &glide(0.12, 1500.0, 190.0, 26.0))
                .done(0.55),
            Self::Pour => mix
                .add(0.0, 1.0, &rumble(0.46, 900.0, 260.0, 0.25, 16))
                .add(0.06, 0.3, &glide(0.09, 300.0, 520.0, 26.0))
                .add(0.17, 0.25, &glide(0.09, 340.0, 610.0, 26.0))
                .done(0.55),
            Self::Toss => mix.add(0.0, 1.0, &air(0.16, 480.0, 900.0, 0.7, 0.4, 17)).done(0.45),
            Self::JarBreak => {
                let mut noise = Noise::new(18);
                let mut mix = mix.add(0.0, 0.9, &rumble(0.2, 1700.0, 300.0, 0.03, 19)).add(
                    0.0,
                    0.9,
                    &glide(0.18, 150.0, 60.0, 18.0),
                );
                for step in 0..9 {
                    let shard = strike(0.12, noise.between(680.0, 2100.0), &CLAY);
                    mix = mix.add(step as f32 * 0.021, noise.between(0.2, 0.5), &shard);
                }
                mix.done(0.75)
            }
            Self::Splash => mix
                .add(0.0, 1.0, &rumble(0.32, 1500.0, 330.0, 0.05, 21))
                .add(0.05, 0.4, &glide(0.1, 260.0, 540.0, 24.0))
                .add(0.12, 0.3, &glide(0.1, 330.0, 700.0, 26.0))
                .done(0.6),
            Self::Ember => mix
                .add(0.0, 0.8, &air(0.28, 720.0, 380.0, 0.8, 0.12, 22))
                .add(0.0, 0.5, &grains(0.28, 90.0, 1700.0, 23))
                .done(0.5),

            Self::Hit => mix
                .add(0.0, 1.0, &glide(0.08, 230.0, 95.0, 42.0))
                .add(0.0, 0.6, &rumble(0.06, 1300.0, 420.0, 0.02, 24))
                .done(0.6),
            Self::HitHeavy => mix
                .add(0.0, 1.0, &glide(0.16, 180.0, 58.0, 22.0))
                .add(0.0, 0.7, &rumble(0.11, 1500.0, 300.0, 0.02, 25))
                .done(0.75),
            Self::Critical => mix
                .add(0.0, 1.0, &glide(0.12, 210.0, 70.0, 26.0))
                .add(0.0, 0.7, &rumble(0.08, 1900.0, 500.0, 0.02, 26))
                .add(0.0, 0.32, &strike(0.24, pitch(D5 + 12.0), &BRONZE))
                .done(0.75),
            Self::FoeDies => mix
                .add(0.0, 1.0, &rumble(0.3, 1500.0, 260.0, 0.05, 27))
                .add(0.02, 0.35, &grains(0.26, 170.0, 1250.0, 28))
                .done(0.55),
            Self::FoeDiesBig => mix
                .add(0.0, 1.0, &rumble(0.52, 1100.0, 130.0, 0.04, 29))
                .add(0.0, 1.0, &glide(0.3, 130.0, 42.0, 11.0))
                .add(0.05, 0.4, &grains(0.44, 200.0, 900.0, 30))
                .done(0.75),
            Self::GildedDies => {
                let mut noise = Noise::new(31);
                let mut mix = mix.add(0.0, 1.0, &Self::FoeDiesBig.render());
                for step in 0..8 {
                    let coin = strike(0.3, noise.between(1300.0, 2300.0), &BRONZE);
                    mix = mix.add(0.05 + step as f32 * 0.045, 0.2, &coin);
                }
                mix.done(0.85)
            }
            Self::BossComes => mix
                .add(0.0, 1.0, &voice(1.7, 62.0, 46.0, (330.0, 720.0), 0.7, 32))
                .add(0.0, 0.8, &strike(1.9, 55.0, &GONG))
                .add(0.0, 0.7, &rumble(1.5, 240.0, 80.0, 0.2, 33))
                .done(0.9),
            Self::BossRages => mix
                .add(0.0, 1.0, &voice(1.0, 98.0, 58.0, (420.0, 950.0), 0.9, 34))
                .add(0.0, 0.9, &glide(0.5, 120.0, 38.0, 7.0))
                .done(0.9),
            Self::BossFalls => mix
                .add(0.0, 1.0, &rumble(2.2, 900.0, 50.0, 0.03, 35))
                .add(0.0, 1.0, &glide(0.9, 95.0, 30.0, 4.0))
                .add(0.1, 0.5, &grains(1.8, 230.0, 800.0, 36))
                .add(0.35, 0.5, &strike(2.0, 73.4, &GONG))
                .done(0.9),

            Self::Hurt => {
                // Cloth tears in a quick row of threads.
                let mut mix = mix.add(0.0, 1.0, &glide(0.16, 160.0, 62.0, 20.0));
                for step in 0..9 {
                    let from = 1300.0 + 130.0 * step as f32;
                    let thread = air(0.022, from, 2300.0, 0.7, 0.1, 40 + step);
                    mix = mix.add(0.015 + step as f32 * 0.013, 0.95, &thread);
                }
                mix.done(0.8)
            }
            Self::Dodge => mix.add(0.0, 1.0, &air(0.19, 1000.0, 2500.0, 0.5, 0.3, 50)).done(0.45),
            Self::Block => mix
                .add(0.0, 0.8, &strike(0.5, 392.0, &BELL))
                .add(0.0, 1.0, &glide(0.16, 200.0, 80.0, 20.0))
                .add(0.0, 0.4, &strike(0.2, 900.0, &CLAY))
                .done(0.7),
            Self::Rewrap => mix
                .add(0.0, 0.9, &air(0.15, 700.0, 1900.0, 0.6, 0.55, 51))
                .add(0.05, 0.8, &pluck(0.4, pitch(D4), 0.4, 52))
                .add(0.13, 0.9, &pluck(0.45, pitch(A4), 0.4, 53))
                .done(0.7),
            Self::Dash => mix
                .add(0.0, 1.0, &rumble(0.16, 2200.0, 500.0, 0.1, 54))
                .add(0.12, 0.8, &air(0.18, 500.0, 1700.0, 0.8, 0.5, 55))
                .done(0.6),
            Self::Risen => {
                let throat = (520.0, 1150.0);
                let (low, high) = (pitch(D4 - 12.0), pitch(A4 - 12.0));
                mix.add(0.0, 0.7, &voice(1.4, low, low, throat, 0.1, 56))
                    .add(0.1, 0.6, &voice(1.3, high, high, throat, 0.1, 57))
                    .add(0.0, 0.8, &air(0.7, 400.0, 2400.0, 0.5, 0.8, 58))
                    .add(0.55, 0.6, &strike(1.2, pitch(D5), &BELL))
                    .done(0.85)
            }
            Self::Fall => mix
                .add(0.0, 0.9, &voice(1.7, pitch(D4), pitch(D4 - 14.0), (480.0, 980.0), 0.25, 59))
                .add(0.0, 0.8, &rumble(1.5, 1300.0, 120.0, 0.1, 60))
                .add(0.0, 0.9, &glide(0.5, 120.0, 40.0, 7.0))
                .done(0.85),

            Self::Gold => mix.add(0.0, 1.0, &strike(0.17, 1568.0, &BRONZE)).done(0.42),
            Self::GoldBig => mix
                .add(0.0, 1.0, &strike(0.28, 1175.0, &BRONZE))
                .add(0.05, 0.8, &strike(0.3, 1568.0, &BRONZE))
                .done(0.5),
            Self::Bread => mix
                .add(0.0, 0.9, &pluck(0.35, pitch(F4_SHARP), 0.35, 61))
                .add(0.08, 1.0, &pluck(0.4, pitch(D5), 0.35, 62))
                .done(0.6),
            Self::Chest => mix
                .add(0.0, 1.0, &strike(0.16, 260.0, &WOOD))
                .add(0.10, 0.6, &strike(0.8, pitch(D5), &BELL))
                .add(0.18, 0.6, &strike(0.8, pitch(D5 + 4.0), &BELL))
                .add(0.26, 0.7, &strike(0.9, pitch(D5 + 7.0), &BELL))
                .done(0.75),

            Self::Warn => mix
                .add(0.0, 1.0, &strike(0.08, 520.0, &CLAY))
                .add(0.07, 0.8, &strike(0.09, 640.0, &CLAY))
                .done(0.42),
            Self::FoeShot => mix
                .add(0.0, 1.0, &glide(0.14, 480.0, 210.0, 22.0))
                .add(0.0, 0.6, &air(0.12, 1300.0, 700.0, 0.7, 0.1, 63))
                .done(0.5),
            Self::Slam => mix
                .add(0.0, 1.0, &glide(0.55, 105.0, 32.0, 7.0))
                .add(0.0, 0.9, &rumble(0.42, 1000.0, 110.0, 0.02, 64))
                .add(0.05, 0.3, &grains(0.4, 150.0, 700.0, 65))
                .done(0.9),
            Self::Fire => mix
                .add(0.0, 1.0, &air(0.5, 260.0, 720.0, 0.9, 0.18, 66))
                .add(0.0, 0.5, &grains(0.5, 110.0, 1500.0, 67))
                .add(0.0, 0.7, &glide(0.3, 110.0, 48.0, 10.0))
                .done(0.7),
            Self::Emerge => mix
                .add(0.0, 1.0, &rumble(0.62, 260.0, 1500.0, 0.55, 68))
                .add(0.12, 1.0, &glide(0.4, 120.0, 36.0, 8.0))
                .done(0.85),
            Self::Jaws => mix
                .add(0.0, 1.0, &strike(0.2, 190.0, &WOOD))
                .add(0.0, 1.0, &glide(0.32, 130.0, 40.0, 10.0))
                .add(0.0, 0.7, &voice(0.36, 88.0, 60.0, (380.0, 800.0), 0.8, 69))
                .done(0.9),
            Self::Barque => {
                let mut mix = mix.add(0.0, 0.25, &air(1.6, 2100.0, 3000.0, 0.3, 0.4, 70));
                for (step, note) in [D5, D5 + 4.0, D5 + 7.0, D5 + 12.0].into_iter().enumerate() {
                    mix = mix.add(step as f32 * 0.13, 0.7, &strike(1.6, pitch(note), &BELL));
                }
                mix.done(0.6)
            }
            Self::Eclipse => mix
                .add(0.0, 1.0, &air(1.3, 1500.0, 130.0, 0.6, 0.7, 71))
                .add(0.3, 1.0, &strike(1.8, 51.9, &GONG))
                .add(0.3, 0.7, &strike(1.8, 55.0, &GONG))
                .done(0.85),
            Self::HourStarts => mix
                .add(0.0, 1.0, &strike(2.8, 73.4, &GONG))
                .add(0.0, 0.4, &strike(2.2, 146.8, &GONG))
                .add(0.0, 0.5, &glide(0.3, 120.0, 60.0, 11.0))
                .done(0.85),
            Self::HourEnds => mix
                .add(0.0, 0.8, &strike(1.6, 146.8, &GONG))
                .add(0.05, 0.6, &pluck(1.0, pitch(D4), 0.45, 72))
                .add(0.17, 0.6, &pluck(1.0, pitch(F4_SHARP), 0.45, 73))
                .add(0.29, 0.7, &pluck(1.2, pitch(A4), 0.45, 74))
                .add(0.41, 0.8, &pluck(1.3, pitch(D5), 0.45, 75))
                .done(0.8),
            Self::LastSeconds => mix.add(0.0, 1.0, &strike(0.11, 760.0, &WOOD)).done(0.6),

            Self::UiMove => mix.add(0.0, 1.0, &strike(0.04, 980.0, &CLAY)).done(0.16),
            Self::UiPick => mix
                .add(0.0, 1.0, &strike(0.1, 620.0, &CLAY))
                .add(0.0, 0.4, &strike(0.08, 1240.0, &WOOD))
                .done(0.45),
            Self::UiBuy => mix
                .add(0.0, 0.9, &strike(0.25, 1318.0, &BRONZE))
                .add(0.06, 0.9, &strike(0.25, 1568.0, &BRONZE))
                .add(0.12, 1.0, &strike(0.32, 1976.0, &BRONZE))
                .done(0.5),
            Self::UiRefuse => mix
                .add(0.0, 1.0, &strike(0.12, 210.0, &WOOD))
                .add(0.11, 1.0, &strike(0.14, 165.0, &WOOD))
                .done(0.6),
            Self::UiReroll => {
                let mut noise = Noise::new(76);
                let mut mix = mix;
                for step in 0..5 {
                    let stick = strike(0.09, noise.between(520.0, 980.0), &WOOD);
                    mix = mix.add(step as f32 * 0.048, noise.between(0.6, 1.0), &stick);
                }
                mix.done(0.5)
            }
            Self::UiLock => mix
                .add(0.0, 0.7, &strike(0.06, 880.0, &WOOD))
                .add(0.06, 1.0, &strike(0.09, 560.0, &WOOD))
                .done(0.5),
            Self::Upgrade => mix
                .add(0.0, 0.6, &strike(0.12, 1100.0, &CLAY))
                .add(0.11, 0.7, &strike(0.12, 1180.0, &CLAY))
                .add(0.22, 0.7, &strike(0.5, pitch(D5), &BRONZE))
                .add(0.22, 0.5, &strike(0.6, pitch(D5 + 7.0), &BELL))
                .done(0.65),
            Self::LevelUp => mix
                .add(0.0, 0.8, &glide(0.3, 140.0, 62.0, 11.0))
                .add(0.0, 0.8, &pluck(0.8, pitch(D4), 0.5, 77))
                .add(0.11, 0.8, &pluck(0.8, pitch(F4_SHARP), 0.5, 78))
                .add(0.22, 0.9, &pluck(0.9, pitch(A4), 0.5, 79))
                .add(0.33, 0.5, &strike(0.9, pitch(D5), &BELL))
                .done(0.75),
            Self::Justified => mix
                .add(0.0, 0.7, &strike(1.9, pitch(D4), &BELL))
                .add(0.12, 0.6, &strike(1.8, pitch(F4_SHARP), &BELL))
                .add(0.24, 0.6, &strike(1.7, pitch(A4), &BELL))
                .add(0.40, 0.7, &strike(1.6, pitch(D5), &BELL))
                .done(0.75),
            Self::Guilty => mix
                .add(0.0, 1.0, &strike(2.0, 73.4, &GONG))
                .add(0.0, 0.8, &strike(2.0, 77.8, &GONG))
                .add(0.25, 0.7, &voice(1.3, 74.0, 55.0, (340.0, 760.0), 0.7, 80))
                .done(0.85),
            Self::Dawn => {
                let mut mix = mix.add(0.0, 0.5, &air(3.4, 260.0, 2300.0, 0.4, 0.85, 81));
                let chord = [D4 - 12.0, A4 - 12.0, D4, F4_SHARP, A4, D5, D5 + 4.0, D5 + 7.0];
                for (step, note) in chord.into_iter().enumerate() {
                    let at = step as f32 * 0.27;
                    mix = mix.add(at, 0.55, &strike(4.6 - at, pitch(note), &BELL)).add(
                        at,
                        0.35,
                        &pluck(2.2, pitch(note), 0.4, 82 + step as u32),
                    );
                }
                mix.add(0.0, 0.5, &strike(4.4, 73.4, &GONG)).done(0.85)
            }
        }
    }
}
