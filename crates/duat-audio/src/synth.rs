//! The few voices that every sound is made of.

use std::f32::consts::{PI, TAU};

use crate::SAMPLE_RATE;

pub const RATE: f32 = SAMPLE_RATE as f32;

pub fn samples(seconds: f32) -> usize {
    (seconds * RATE) as usize
}

/// Frequency of a MIDI note. 69 is A4.
pub fn pitch(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

/// A sine of a phase in turns, close enough for the ear and much faster.
pub fn sine(phase: f32) -> f32 {
    let x = 2.0 * (phase - (phase + 0.5).floor());
    let y = 4.0 * x * (1.0 - x.abs());
    0.225 * (y * y.abs() - y) + y
}

/// White noise from -1 to 1, the same for the same seed.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761) | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / 2_147_483_648.0 - 1.0
    }

    /// A value between two others.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() * 0.5 + 0.5)
    }
}

/// A state variable filter that stays stable while its frequency moves.
#[derive(Default)]
pub struct Filter {
    first: f32,
    second: f32,
}

impl Filter {
    /// Returns the low and the band output.
    pub fn step(&mut self, input: f32, hertz: f32, width: f32) -> (f32, f32) {
        let g = (PI * (hertz / RATE).min(0.45)).tan();
        let k = width;
        let a = 1.0 / (1.0 + g * (g + k));
        let band = a * (self.first + g * (input - self.second));
        let low = self.second + g * band;
        self.first = 2.0 * band - self.first;
        self.second = 2.0 * low - self.second;
        (low, band * k)
    }
}

/// Rises for `attack` of the length, then falls away.
fn swell(along: f32, attack: f32) -> f32 {
    if along < attack {
        (along / attack.max(1e-4)).sqrt()
    } else {
        let left = 1.0 - (along - attack) / (1.0 - attack);
        left * left
    }
}

/// Air, sand or cloth: noise through a band that glides from one pitch to another.
pub fn air(seconds: f32, from: f32, to: f32, width: f32, attack: f32, seed: u32) -> Vec<f32> {
    let count = samples(seconds);
    let mut noise = Noise::new(seed);
    let mut filter = Filter::default();
    (0..count)
        .map(|index| {
            let along = index as f32 / count as f32;
            let hertz = from * (to / from).powf(along);
            filter.step(noise.next(), hertz, width).1 * swell(along, attack)
        })
        .collect()
}

/// Dull noise below a frequency that falls: rubble, water, dust.
pub fn rumble(seconds: f32, from: f32, to: f32, attack: f32, seed: u32) -> Vec<f32> {
    let count = samples(seconds);
    let mut noise = Noise::new(seed);
    let mut filter = Filter::default();
    (0..count)
        .map(|index| {
            let along = index as f32 / count as f32;
            let hertz = from * (to / from).powf(along);
            filter.step(noise.next(), hertz, 1.2).0 * swell(along, attack) * 2.0
        })
        .collect()
}

/// A tone whose pitch glides while it dies away: drums, drops, thuds.
pub fn glide(seconds: f32, from: f32, to: f32, decay: f32) -> Vec<f32> {
    let count = samples(seconds);
    let mut phase = 0.0;
    (0..count)
        .map(|index| {
            let time = index as f32 / RATE;
            let bend = (-time * 5.0 / seconds).exp();
            phase += (to + (from - to) * bend) / RATE;
            sine(phase) * (-time * decay).exp()
        })
        .collect()
}

/// A struck body: a sum of tones that ring and fade, each at its own rate.
/// `modes` holds the ratio to the base, the loudness, and the decay per second.
pub fn strike(seconds: f32, base: f32, modes: &[(f32, f32, f32)]) -> Vec<f32> {
    let mut out = vec![0.0; samples(seconds)];
    for &(ratio, loudness, decay) in modes {
        let turn = TAU * base * ratio / RATE;
        if turn >= PI * 0.9 {
            continue;
        }
        // A two pole resonator rings on its own, without a sine for every sample.
        let shrink = (-decay / RATE).exp();
        let (feed, damp) = (2.0 * shrink * turn.cos(), shrink * shrink);
        let (mut last, mut before) = (0.0, -turn.sin() * loudness / shrink);
        for sample in &mut out {
            let now = feed * last - damp * before;
            before = last;
            last = now;
            *sample += now;
        }
    }
    out
}

pub const BRONZE: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 9.0),
    (2.76, 0.6, 14.0),
    (5.40, 0.32, 22.0),
    (8.93, 0.12, 34.0),
    (1.51, 0.25, 11.0),
];
pub const CLAY: [(f32, f32, f32); 4] =
    [(1.0, 1.0, 42.0), (1.58, 0.6, 55.0), (2.41, 0.4, 70.0), (3.76, 0.2, 95.0)];
pub const WOOD: [(f32, f32, f32); 3] = [(1.0, 1.0, 48.0), (2.57, 0.4, 75.0), (4.2, 0.18, 110.0)];
pub const GONG: [(f32, f32, f32); 8] = [
    (1.0, 1.0, 1.1),
    (1.48, 0.6, 1.5),
    (2.03, 0.55, 1.7),
    (2.61, 0.42, 2.3),
    (3.44, 0.32, 3.0),
    (4.17, 0.22, 3.8),
    (5.43, 0.16, 5.0),
    (6.79, 0.1, 6.5),
];
pub const BELL: [(f32, f32, f32); 5] =
    [(0.5, 0.35, 2.0), (1.0, 1.0, 2.6), (2.0, 0.5, 3.6), (3.01, 0.26, 5.0), (4.2, 0.12, 7.5)];

/// A plucked string after Karplus and Strong.
pub fn pluck(seconds: f32, hertz: f32, bright: f32, seed: u32) -> Vec<f32> {
    let period = RATE / hertz;
    let length = period as usize;
    let rest = period - length as f32;
    let mut noise = Noise::new(seed);
    let mut soft = 0.0;
    // The pick is noise, softened for a quieter touch.
    let mut string: Vec<f32> = (0..=length)
        .map(|_| {
            soft += (noise.next() - soft) * bright;
            soft
        })
        .collect();
    let mean = string.iter().sum::<f32>() / string.len() as f32;
    for point in &mut string {
        *point -= mean;
    }
    // Low strings ring longer than high ones.
    let keep = 0.5_f32.powf(1.0 / (hertz * 0.42 * (220.0 / hertz).powf(0.35)));
    let (mut place, mut last) = (0, 0.0);
    (0..samples(seconds))
        .map(|_| {
            let next = (place + 1) % string.len();
            let here = string[place] * (1.0 - rest) + string[next] * rest;
            let out = string[place];
            string[place] = (here * 0.5 + last * 0.5) * keep;
            last = here;
            place = next;
            out
        })
        .collect()
}

/// Single grains through a band: fire, gravel, sparks.
pub fn grains(seconds: f32, each_second: f32, hertz: f32, seed: u32) -> Vec<f32> {
    let count = samples(seconds);
    let mut noise = Noise::new(seed);
    let mut filter = Filter::default();
    let mut grain = 0.0;
    (0..count)
        .map(|index| {
            let along = index as f32 / count as f32;
            if noise.next() * 0.5 + 0.5 < each_second * (1.0 - along) / RATE {
                grain = noise.between(0.5, 1.0);
            }
            grain *= 0.985;
            filter.step(noise.next() * grain, hertz, 0.9).1 * 3.0
        })
        .collect()
}

/// A voice without words: a rich tone through two resonances of a throat.
pub fn voice(
    seconds: f32,
    from: f32,
    to: f32,
    throat: (f32, f32),
    rough: f32,
    seed: u32,
) -> Vec<f32> {
    let count = samples(seconds);
    let mut noise = Noise::new(seed);
    let (mut low, mut high) = (Filter::default(), Filter::default());
    let mut phase = 0.0_f32;
    (0..count)
        .map(|index| {
            let along = index as f32 / count as f32;
            let time = index as f32 / RATE;
            let shake = 1.0 + 0.02 * sine(time * 5.3) + rough * 0.05 * sine(time * 31.0);
            phase = (phase + from * (to / from).powf(along) * shake / RATE).fract();
            let source = (phase * 2.0 - 1.0) + noise.next() * rough;
            let shape =
                low.step(source, throat.0, 0.25).1 + high.step(source, throat.1, 0.25).1 * 0.6;
            shape * swell(along, 0.18)
        })
        .collect()
}

/// Layers that start at different times.
#[derive(Default)]
pub struct Mix(Vec<f32>);

impl Mix {
    pub fn add(mut self, at: f32, loudness: f32, part: &[f32]) -> Self {
        let start = samples(at);
        if self.0.len() < start + part.len() {
            self.0.resize(start + part.len(), 0.0);
        }
        for (sample, add) in self.0[start..].iter_mut().zip(part) {
            *sample += add * loudness;
        }
        self
    }

    /// Removes the offset, softens both ends, and sets the loudest point.
    pub fn done(self, peak: f32) -> Vec<f32> {
        let mut out = self.0;
        let (mut last_in, mut last_out) = (0.0, 0.0);
        for sample in &mut out {
            let now = 0.994 * (last_out + *sample - last_in);
            last_in = *sample;
            last_out = now;
            *sample = now;
        }
        soften(&mut out);
        let most = out.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
        let gain = if most > 0.0 { peak / most } else { 0.0 };
        for sample in &mut out {
            *sample *= gain;
        }
        out
    }
}

/// Fades both ends to exact silence, so that no speaker clicks.
fn soften(out: &mut [f32]) {
    let count = out.len();
    let (rise, fall) = (samples(0.002).min(count / 2), samples(0.03).min(count / 2));
    for (index, sample) in out.iter_mut().take(rise).enumerate() {
        *sample *= index as f32 / rise as f32;
    }
    for (index, sample) in out.iter_mut().rev().take(fall).enumerate() {
        *sample *= index as f32 / fall as f32;
    }
}
