//! Properties that a listener would notice when they break.

use duat_audio::{BARS, Sfx, Stem, StemRenderer, bar_samples, chamber};

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

fn mean(samples: &[f32]) -> f32 {
    samples.iter().sum::<f32>() / samples.len() as f32
}

fn whole(stem: Stem) -> Vec<f32> {
    let mut renderer = StemRenderer::new(stem);
    std::iter::from_fn(|| renderer.next_bar()).flatten().collect()
}

#[test]
fn effects_are_clean() {
    for &sound in Sfx::ALL {
        let samples = sound.render();
        assert!(samples.iter().all(|sample| sample.is_finite()), "{sound:?} is broken");
        let peak = peak(&samples);
        assert!((0.1..=0.95).contains(&peak), "{sound:?} peaks at {peak}");
        assert!(mean(&samples).abs() < 0.01, "{sound:?} has an offset");
        assert!(samples[0].abs() < 1e-6, "{sound:?} starts with a click");
        assert!(samples[samples.len() - 1].abs() < 1e-3, "{sound:?} ends with a click");
        assert!(samples.len() < 32_000 * 6, "{sound:?} is too long");
    }
}

#[test]
fn effects_that_repeat_are_short() {
    for sound in [Sfx::Hit, Sfx::Gold, Sfx::UiMove, Sfx::Claw, Sfx::Ink, Sfx::Critical] {
        assert!(sound.render().len() <= 32_000 / 4, "{sound:?}");
    }
}

#[test]
fn the_loop_has_no_seam() {
    for stem in Stem::ALL {
        let samples = whole(stem);
        assert_eq!(samples.len(), BARS * bar_samples(), "{stem:?}");
        let mut steps: Vec<f32> =
            samples.windows(2).map(|pair| (pair[1] - pair[0]).abs()).collect();
        let seam = (samples[0] - samples[samples.len() - 1]).abs();
        steps.sort_by(f32::total_cmp);
        // A click would be a larger step than nearly all others.
        let usual = steps[steps.len() * 999 / 1000];
        assert!(seam <= usual * 1.5 + 1e-3, "{stem:?} jumps by {seam}, usually {usual}");
    }
}

#[test]
fn all_layers_together_stay_below_the_limit() {
    let layers = Stem::ALL.map(whole);
    let mixed: Vec<f32> =
        (0..layers[0].len()).map(|index| layers.iter().map(|layer| layer[index]).sum()).collect();
    assert!(peak(&mixed) < 1.0, "the mix peaks at {}", peak(&mixed));
    for (stem, layer) in Stem::ALL.iter().zip(&layers) {
        assert!(peak(layer) > 0.05, "{stem:?} is silent");
        assert!(mean(layer).abs() < 0.005, "{stem:?} has an offset");
    }
}

#[test]
fn the_same_sound_is_always_the_same() {
    assert_eq!(Sfx::JarBreak.render(), Sfx::JarBreak.render());
    assert_eq!(whole(Stem::Oud), whole(Stem::Oud));
}

#[test]
fn the_chamber_fades() {
    for side in chamber() {
        let (early, late) = side.split_at(side.len() / 2);
        assert!(peak(late) < peak(early) * 0.2);
    }
}
