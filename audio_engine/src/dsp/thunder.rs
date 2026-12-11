//! Procedural thunder: a low rumble (filtered brown noise) shaped by a random
//! ADSR envelope, triggered at random intervals.
//!
//! Like every generator here it is an immutable value: `step(self)` returns the
//! next state and the sample. The whole storm is deterministic for a given seed.

use super::envelope::{Adsr, adsr_level};
use super::filter::lowpass;
use super::noise::{BrownNoise, rand01, sanitize_seed};

const FIRST_THUNDER_DELAY_S: f32 = 2.0;
const MIN_GAP_S: f32 = 6.0;
const GAP_SPAN_S: f32 = 12.0;
const RUMBLE_GAIN: f32 = 6.0;
const RUMBLE_LOWPASS: f32 = 0.15;

#[derive(Clone, Copy, Debug)]
pub struct Thunder {
    rng: u32,
    brown: BrownNoise,
    rumble: f32,
    sample_rate: f32,
    active: bool,
    elapsed: u32,
    countdown: u32,
    envelope: Adsr,
}

impl Thunder {
    pub fn new(sample_rate: f32, seed: u32) -> Self {
        Self {
            rng: sanitize_seed(seed),
            brown: BrownNoise::new(seed ^ 0x7F4A_7C15),
            rumble: 0.0,
            sample_rate,
            active: false,
            elapsed: 0,
            countdown: (FIRST_THUNDER_DELAY_S * sample_rate) as u32,
            envelope: Adsr {
                attack: 0.0,
                decay: 0.0,
                sustain: 0.0,
                hold: 0.0,
                release: 0.0,
            },
        }
    }

    /// Starts a new rumble with random ADSR parameters.
    fn trigger(self) -> Self {
        let (r1, a) = rand01(self.rng);
        let (r2, b) = rand01(r1);
        let (r3, c) = rand01(r2);
        let (r4, d) = rand01(r3);
        let attack = 0.15 + a * 0.45;
        let decay = 0.8 + b * 0.7;
        Self {
            rng: r4,
            active: true,
            elapsed: 0,
            envelope: Adsr {
                attack,
                decay,
                sustain: 0.35 + c * 0.15,
                hold: attack + decay + 0.5 + d * 1.0,
                release: 2.5 + a * 2.5,
            },
            ..self
        }
    }

    pub fn step(self) -> (Self, f32) {
        let (brown, noise) = self.brown.step();
        let rumble = lowpass(self.rumble, noise, RUMBLE_LOWPASS);

        if self.active {
            let t = self.elapsed as f32 / self.sample_rate;
            let sample = (rumble * adsr_level(self.envelope, t) * RUMBLE_GAIN).clamp(-1.0, 1.0);
            let finished = t >= self.envelope.duration();
            if finished {
                // Schedule the next thunder after a random silence.
                let (rng, u) = rand01(self.rng);
                let gap = MIN_GAP_S + u * GAP_SPAN_S;
                return (
                    Self {
                        rng,
                        brown,
                        rumble,
                        active: false,
                        countdown: (gap * self.sample_rate) as u32,
                        ..self
                    },
                    sample,
                );
            }
            return (
                Self {
                    brown,
                    rumble,
                    elapsed: self.elapsed + 1,
                    ..self
                },
                sample,
            );
        }

        // Idle: count down to the next thunder.
        let countdown = self.countdown.saturating_sub(1);
        let idle = Self {
            brown,
            rumble,
            countdown,
            ..self
        };
        if countdown == 0 {
            (idle.trigger(), 0.0)
        } else {
            (idle, 0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn render(seconds: usize, seed: u32) -> Vec<f32> {
        let mut thunder = Thunder::new(SR, seed);
        (0..SR as usize * seconds)
            .map(|_| {
                let (next, s) = thunder.step();
                thunder = next;
                s
            })
            .collect()
    }

    #[test]
    fn is_silent_before_the_first_thunder() {
        let first = render(1, 1);
        assert!(first.iter().all(|s| *s == 0.0));
    }

    #[test]
    fn rumbles_later_and_stays_in_range() {
        let audio = render(12, 1);
        let mut heard = false;
        for s in &audio {
            assert!(s.is_finite() && (-1.0..=1.0).contains(s));
            heard |= s.abs() > 0.01;
        }
        assert!(heard, "no thunder in 12 seconds");
    }

    #[test]
    fn is_deterministic_for_the_same_seed() {
        assert_eq!(render(4, 5), render(4, 5));
    }
}
