//! Procedural wind: white noise through a low-pass filter whose cutoff is
//! slowly modulated by one LFO, with gusts shaped by a second, slower LFO.

use super::filter::lowpass;
use super::noise::WhiteNoise;
use super::waveform::sine;

const CUTOFF_LFO_HZ: f32 = 0.07;
const GUST_LFO_HZ: f32 = 0.13;
const OUTPUT_GAIN: f32 = 5.0;

#[derive(Clone, Copy, Debug)]
pub struct Wind {
    white: WhiteNoise,
    filtered: f32,
    cutoff_phase: f32,
    gust_phase: f32,
    cutoff_step: f32,
    gust_step: f32,
}

impl Wind {
    pub fn new(sample_rate: f32, seed: u32) -> Self {
        Self {
            white: WhiteNoise::new(seed),
            filtered: 0.0,
            cutoff_phase: 0.0,
            gust_phase: 0.25,
            cutoff_step: CUTOFF_LFO_HZ / sample_rate,
            gust_step: GUST_LFO_HZ / sample_rate,
        }
    }

    pub fn step(self) -> (Self, f32) {
        let (white, w) = self.white.step();

        // Filter strength drifts slowly: the wind "breathes".
        let cutoff_mod = 0.5 + 0.5 * sine(self.cutoff_phase, 1.0); // 0..1
        let alpha = 0.005 + 0.045 * cutoff_mod;
        let filtered = lowpass(self.filtered, w, alpha);

        // Gusts: slow amplitude swell between 20% and 100%.
        let gust = 0.6 + 0.4 * sine(self.gust_phase, 1.0);

        let sample = (filtered * gust * OUTPUT_GAIN).clamp(-1.0, 1.0);
        (
            Self {
                white,
                filtered,
                cutoff_phase: (self.cutoff_phase + self.cutoff_step).fract(),
                gust_phase: (self.gust_phase + self.gust_step).fract(),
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
    fn wind_is_bounded_finite_and_not_silent() {
        let mut wind = Wind::new(48_000.0, 3);
        let mut energy = 0.0_f32;
        for _ in 0..96_000 {
            let (next, s) = wind.step();
            wind = next;
            assert!(s.is_finite());
            assert!((-1.0..=1.0).contains(&s));
            energy += s * s;
        }
        assert!(energy > 1.0, "wind produced almost no energy: {energy}");
    }
}
