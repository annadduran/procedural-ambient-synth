//! Mixer: sums all layers, applies smoothed volumes and a soft limiter.
//!
//! `Mixer::next_sample` runs inside the real-time audio callback, so it
//! never allocates, never locks and never blocks.

use crate::commands::{Command, LAYER_COUNT, Layer, MixState, reduce};
use crate::dsp::filter::soft_limit;
use crate::dsp::noise::{BrownNoise, PinkNoise};
use crate::dsp::tickles::Tickles;
use crate::dsp::wind::Wind;

/// Time constant (seconds) of the volume smoothing. Prevents audible clicks
/// when a volume changes abruptly.
const SMOOTHING_SECONDS: f32 = 0.02;
/// Headroom applied before the limiter so that several layers can add up.
const MIX_HEADROOM: f32 = 0.5;

pub struct Mixer {
    state: MixState,
    layer_gains: [f32; LAYER_COUNT],
    master_gain: f32,
    play_gain: f32,
    smoothing: f32,
    tickles: Tickles,
    wind: Wind,
    brown: BrownNoise,
    pink: PinkNoise,
}

impl Mixer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            state: MixState::default(),
            layer_gains: [0.0; LAYER_COUNT],
            master_gain: 0.0,
            play_gain: 0.0,
            smoothing: 1.0 - (-1.0 / (sample_rate * SMOOTHING_SECONDS)).exp(),
            tickles: Tickles::new(sample_rate, 0xA1B2_C3D4),
            wind: Wind::new(sample_rate, 0x1234_5678),
            brown: BrownNoise::new(0xDEAD_BEEF),
            pink: PinkNoise::new(0xCAFE_F00D),
        }
    }

    /// Folds a command into the (immutable) mix state.
    pub fn apply(&mut self, command: Command) {
        self.state = reduce(self.state, command);
    }

    pub fn state(&self) -> MixState {
        self.state
    }

    /// Produces the next mono sample in `[-1.0, 1.0]`.
    pub fn next_sample(&mut self) -> f32 {
        let s = self.smoothing;
        for (gain, target) in self.layer_gains.iter_mut().zip(self.state.volumes) {
            *gain += (target - *gain) * s;
        }
        self.master_gain += (self.state.master - self.master_gain) * s;
        let play_target = if self.state.playing { 1.0 } else { 0.0 };
        self.play_gain += (play_target - self.play_gain) * s;

        let (tickles, tickles_sample) = self.tickles.step();
        let (wind, wind_sample) = self.wind.step();
        let (brown, brown_sample) = self.brown.step();
        let (pink, pink_sample) = self.pink.step();
        self.tickles = tickles;
        self.wind = wind;
        self.brown = brown;
        self.pink = pink;

        let mut layers = [0.0_f32; LAYER_COUNT];
        layers[Layer::Tickles.index()] = tickles_sample;
        layers[Layer::Wind.index()] = wind_sample;
        layers[Layer::Brown.index()] = brown_sample;
        layers[Layer::Pink.index()] = pink_sample;

        let mix: f32 = layers
            .iter()
            .zip(self.layer_gains)
            .map(|(sample, gain)| sample * gain)
            .sum();

        soft_limit(mix * MIX_HEADROOM * self.master_gain * self.play_gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: f32 = 48_000.0;

    #[test]
    fn mixer_is_silent_until_playing() {
        let mut mixer = Mixer::new(SAMPLE_RATE);
        for _ in 0..10_000 {
            assert!(mixer.next_sample().abs() < 1e-6);
        }
    }

    #[test]
    fn mixer_output_is_always_valid_at_full_volume() {
        let mut mixer = Mixer::new(SAMPLE_RATE);
        mixer.apply(Command::SetPlaying(true));
        mixer.apply(Command::SetMasterVolume(1.0));
        for layer in [Layer::Tickles, Layer::Wind, Layer::Brown, Layer::Pink] {
            mixer.apply(Command::SetLayerVolume { layer, volume: 1.0 });
        }
        let mut heard_something = false;
        for _ in 0..(SAMPLE_RATE as usize * 3) {
            let s = mixer.next_sample();
            assert!(s.is_finite());
            assert!((-1.0..=1.0).contains(&s));
            heard_something |= s.abs() > 0.01;
        }
        assert!(heard_something);
    }

    #[test]
    fn volume_changes_are_smoothed_not_instant() {
        let mut mixer = Mixer::new(SAMPLE_RATE);
        mixer.apply(Command::SetPlaying(true));
        let first = mixer.next_sample().abs();
        assert!(first < 0.01, "output jumped instantly to {first}");
    }

    #[test]
    fn invalid_commands_do_not_change_state() {
        let mut mixer = Mixer::new(SAMPLE_RATE);
        let before = mixer.state();
        mixer.apply(Command::SetMasterVolume(f32::NAN));
        assert_eq!(mixer.state(), before);
    }
}
