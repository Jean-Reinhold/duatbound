//! The echo of a stone chamber, for a convolution reverb.

use crate::synth::{Filter, Noise, samples};

/// Left and right side of the echo, about two seconds long.
pub fn chamber() -> [Vec<f32>; 2] {
    [17, 91].map(|seed| {
        let count = samples(2.0);
        let mut noise = Noise::new(seed);
        let mut filter = Filter::default();
        let mut out: Vec<f32> = (0..count)
            .map(|index| {
                let along = index as f32 / count as f32;
                // Stone swallows the high notes first.
                let hertz = 5200.0 * (0.12_f32).powf(along);
                let fade = (-6.2 * along).exp() * (1.0 - along);
                filter.step(noise.next(), hertz, 1.4).0 * fade
            })
            .collect();
        // The nearest walls answer on their own.
        for (delay, loudness) in [(0.011, 0.7), (0.019, 0.55), (0.031, 0.45), (0.047, 0.3)] {
            let at = samples(delay * noise.between(0.9, 1.1));
            out[at] += loudness;
        }
        out
    })
}
