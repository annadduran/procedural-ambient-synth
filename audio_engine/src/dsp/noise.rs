//! Procedural noise generators (white, pink, brown).
//!
//! Every generator is an immutable value: `step(self)` returns the next
//! generator state together with the produced sample. Given the same seed,
//! the sequence is always identical, which makes the generators testable.

/// Xorshift32 pseudo-random step (pure function).
pub const fn xorshift32(state: u32) -> u32 {
    let mut x = state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    x
}

/// Maps a random `u32` to a bipolar sample in `[-1.0, 1.0]`.
pub fn to_bipolar(x: u32) -> f32 {
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Maps a random `u32` to a unit value in `[0.0, 1.0)`.
pub fn to_unit(x: u32) -> f32 {
    (x >> 8) as f32 / 16_777_216.0
}

/// Pure random step returning `(new_state, value_in_[0,1))`.
pub fn rand01(state: u32) -> (u32, f32) {
    let next = xorshift32(state);
    (next, to_unit(next))
}

/// Xorshift never leaves the all-zero state, so a zero seed is replaced.
pub const fn sanitize_seed(seed: u32) -> u32 {
    if seed == 0 { 0x9E37_79B9 } else { seed }
}

/// White noise: flat spectrum, every sample independent.
#[derive(Clone, Copy, Debug)]
pub struct WhiteNoise {
    state: u32,
}

impl WhiteNoise {
    pub const fn new(seed: u32) -> Self {
        Self {
            state: sanitize_seed(seed),
        }
    }

    pub fn step(self) -> (Self, f32) {
        let state = xorshift32(self.state);
        (Self { state }, to_bipolar(state))
    }
}

/// Pink noise (-3 dB/octave): white noise shaped by a parallel bank of
/// one-pole filters (Paul Kellet's economy approximation).
#[derive(Clone, Copy, Debug)]
pub struct PinkNoise {
    white: WhiteNoise,
    b0: f32,
    b1: f32,
    b2: f32,
}

impl PinkNoise {
    const OUTPUT_GAIN: f32 = 0.15;

    pub const fn new(seed: u32) -> Self {
        Self {
            white: WhiteNoise::new(seed),
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
        }
    }

    pub fn step(self) -> (Self, f32) {
        let (white, w) = self.white.step();
        let b0 = 0.99765 * self.b0 + w * 0.099_046;
        let b1 = 0.96300 * self.b1 + w * 0.296_516_4;
        let b2 = 0.57000 * self.b2 + w * 1.052_691_3;
        let sample = ((b0 + b1 + b2 + w * 0.1848) * Self::OUTPUT_GAIN).clamp(-1.0, 1.0);
        (Self { white, b0, b1, b2 }, sample)
    }
}

/// Brown noise (-6 dB/octave): leaky integration of white noise
/// (a bounded random walk). Deep, rumbling character.
#[derive(Clone, Copy, Debug)]
pub struct BrownNoise {
    white: WhiteNoise,
    level: f32,
}

impl BrownNoise {
    const STEP_SIZE: f32 = 0.02;
    const OUTPUT_GAIN: f32 = 3.5;

    pub const fn new(seed: u32) -> Self {
        Self {
            white: WhiteNoise::new(seed),
            level: 0.0,
        }
    }

    pub fn step(self) -> (Self, f32) {
        let (white, w) = self.white.step();
        // The division makes the integrator "leaky", so it cannot drift away.
        let level = (self.level + Self::STEP_SIZE * w) / (1.0 + Self::STEP_SIZE);
        let sample = (level * Self::OUTPUT_GAIN).clamp(-1.0, 1.0);
        (Self { white, level }, sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 100_000;

    fn collect<G: Copy>(mut gen_: G, step: impl Fn(G) -> (G, f32)) -> Vec<f32> {
        let mut out = Vec::with_capacity(N);
        for _ in 0..N {
            let (next, s) = step(gen_);
            gen_ = next;
            out.push(s);
        }
        out
    }

    fn lag1_correlation(xs: &[f32]) -> f32 {
        let mean = xs.iter().sum::<f32>() / xs.len() as f32;
        let var: f32 = xs.iter().map(|x| (x - mean).powi(2)).sum();
        let cov: f32 = xs.windows(2).map(|w| (w[0] - mean) * (w[1] - mean)).sum();
        cov / var
    }

    #[test]
    fn all_noises_stay_in_range_and_finite() {
        let white = collect(WhiteNoise::new(1), WhiteNoise::step);
        let pink = collect(PinkNoise::new(1), PinkNoise::step);
        let brown = collect(BrownNoise::new(1), BrownNoise::step);
        for s in white.iter().chain(&pink).chain(&brown) {
            assert!(s.is_finite());
            assert!((-1.0..=1.0).contains(s));
        }
    }

    #[test]
    fn same_seed_gives_same_sequence() {
        let a = collect(PinkNoise::new(42), PinkNoise::step);
        let b = collect(PinkNoise::new(42), PinkNoise::step);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_give_different_sequences() {
        let a = collect(WhiteNoise::new(1), WhiteNoise::step);
        let b = collect(WhiteNoise::new(2), WhiteNoise::step);
        assert_ne!(a, b);
    }

    #[test]
    fn zero_seed_does_not_get_stuck() {
        let a = collect(WhiteNoise::new(0), WhiteNoise::step);
        assert!(a.iter().any(|s| *s != 0.0));
    }

    #[test]
    fn spectral_color_ordering_white_pink_brown() {
        // Lag-1 correlation grows as energy shifts to low frequencies.
        let white = lag1_correlation(&collect(WhiteNoise::new(7), WhiteNoise::step));
        let pink = lag1_correlation(&collect(PinkNoise::new(7), PinkNoise::step));
        let brown = lag1_correlation(&collect(BrownNoise::new(7), BrownNoise::step));
        assert!(white.abs() < 0.05, "white correlation was {white}");
        assert!(pink > 0.3, "pink correlation was {pink}");
        assert!(brown > 0.9, "brown correlation was {brown}");
        assert!(white < pink && pink < brown);
    }
}
