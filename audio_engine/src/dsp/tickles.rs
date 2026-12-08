//! Procedural "tickles": a Poisson process of short sine droplets over a soft hiss.
//!
//! A droplet is not a recorded sample. It is the pure composition of a short
//! sine pulse multiplied by an exponentially decaying envelope. Drops start at
//! random times (a Poisson process), with random pitch, length and loudness,
//! so the result never repeats.

use super::noise::{PinkNoise, rand01, sanitize_seed};
use super::waveform::sine;

/// Maximum number of drops sounding at once (fixed so nothing is allocated).
const MAX_DROPS: usize = 24;
/// Average number of new drops per second.
const DROPS_PER_SECOND: f32 = 70.0;
/// Loudness of the continuous background hiss.
const HISS_GAIN: f32 = 0.6;
/// Below this envelope level a drop is considered finished.
const SILENCE_THRESHOLD: f32 = 0.001;

/// One drop voice. Copyable and immutable: stepping it returns a new value.
#[derive(Clone, Copy, Debug)]
struct Droplet {
    phase: f32,
    phase_step: f32,
    envelope: f32,
    envelope_decay: f32,
    amplitude: f32,
    active: bool,
}

impl Droplet {
    const SILENT: Self = Self {
        phase: 0.0,
        phase_step: 0.0,
        envelope: 0.0,
        envelope_decay: 0.0,
        amplitude: 0.0,
        active: false,
    };

    /// Builds a drop from three random values in `[0, 1)`.
    fn spawn(a: f32, b: f32, c: f32, sample_rate: f32) -> Self {
        let frequency = 1200.0 + a * 3300.0; // Hz
        let time_constant = 0.003 + b * 0.012; // seconds
        Self {
            phase: 0.0,
            phase_step: frequency / sample_rate,
            envelope: 1.0,
            envelope_decay: (-1.0 / (time_constant * sample_rate)).exp(),
            amplitude: 0.05 + c * 0.25,
            active: true,
        }
    }
}

/// Pure step for one drop: sine pulse x exponential envelope.
fn droplet_step(drop: Droplet) -> (Droplet, f32) {
    if !drop.active {
        return (drop, 0.0);
    }
    let sample = drop.amplitude * drop.envelope * sine(drop.phase, 1.0);
    let envelope = drop.envelope * drop.envelope_decay;
    let next = Droplet {
        phase: (drop.phase + drop.phase_step).fract(),
        envelope,
        active: envelope > SILENCE_THRESHOLD,
        ..drop
    };
    (next, sample)
}

/// Tickles layer generator.
#[derive(Clone, Copy, Debug)]
pub struct Tickles {
    rng: u32,
    hiss: PinkNoise,
    drops: [Droplet; MAX_DROPS],
    spawn_probability: f32,
    sample_rate: f32,
}

impl Tickles {
    pub fn new(sample_rate: f32, seed: u32) -> Self {
        Self {
            rng: sanitize_seed(seed),
            hiss: PinkNoise::new(seed ^ 0x5bd1_e995),
            drops: [Droplet::SILENT; MAX_DROPS],
            spawn_probability: DROPS_PER_SECOND / sample_rate,
            sample_rate,
        }
    }

    pub fn step(self) -> (Self, f32) {
        let (hiss, hiss_sample) = self.hiss.step();

        // Poisson process: each sample has a tiny chance of starting a drop.
        let (mut rng, roll) = rand01(self.rng);
        let mut drops = self.drops;
        if roll < self.spawn_probability
            && let Some(slot) = drops.iter().position(|d| !d.active)
        {
            let (r1, a) = rand01(rng);
            let (r2, b) = rand01(r1);
            let (r3, c) = rand01(r2);
            rng = r3;
            drops[slot] = Droplet::spawn(a, b, c, self.sample_rate);
        }

        let mut drops_sum = 0.0;
        for drop in drops.iter_mut() {
            let (next, sample) = droplet_step(*drop);
            *drop = next;
            drops_sum += sample;
        }

        let sample = (hiss_sample * HISS_GAIN + drops_sum).clamp(-1.0, 1.0);
        (
            Self {
                rng,
                hiss,
                drops,
                ..self
            },
            sample,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickles_is_bounded_finite_and_not_silent() {
        let mut tickles = Tickles::new(48_000.0, 1);
        let mut energy = 0.0_f32;
        for _ in 0..96_000 {
            let (next, s) = tickles.step();
            tickles = next;
            assert!(s.is_finite());
            assert!((-1.0..=1.0).contains(&s));
            energy += s * s;
        }
        assert!(energy > 1.0, "tickles produced almost no energy: {energy}");
    }

    #[test]
    fn tickles_is_deterministic_for_the_same_seed() {
        let run = |seed| {
            let mut tickles = Tickles::new(48_000.0, seed);
            (0..5_000)
                .map(|_| {
                    let (next, s) = tickles.step();
                    tickles = next;
                    s
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(9), run(9));
        assert_ne!(run(9), run(10));
    }
}
