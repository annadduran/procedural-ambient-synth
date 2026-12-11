//! Mixer: sums all layers, applies smoothed volumes and a soft limiter.
//!
//! `Mixer::next_sample` runs inside the real-time audio callback, so it
//! never allocates, never locks and never blocks.
//!
//! The mixer does not care *where* layer samples come from. It can read them
//! straight from the generators ([`Mixer::new`], sequential, used by tests and
//! offline tools) or from lock-free ring buffers filled by worker threads
//! ([`Mixer::new_parallel`], used by the live engine).

use crate::commands::{Command, LAYER_COUNT, MixState, reduce};
use crate::dsp::filter::soft_limit;
use crate::dsp::noise::{BrownNoise, PinkNoise};
use crate::dsp::thunder::Thunder;
use crate::dsp::tickles::Tickles;
use crate::dsp::wind::Wind;
use crate::parallel::{LayerWorkers, PureSource, Sources};

/// Time constant (seconds) of the volume smoothing. Prevents audible clicks
/// when a volume changes abruptly.
const SMOOTHING_SECONDS: f32 = 0.02;
/// Headroom applied before the limiter so that several layers can add up.
const MIX_HEADROOM: f32 = 0.5;

/// Builds the five layer generators, in the order of [`crate::commands::Layer`]
/// (Tickles, Wind, Brown, Pink, Thunder). Each seed is fixed, so the sound is
/// reproducible in tests.
pub fn default_sources(sample_rate: f32) -> Sources {
    [
        Box::new(PureSource::new(
            Tickles::new(sample_rate, 0xA1B2_C3D4),
            Tickles::step,
        )),
        Box::new(PureSource::new(
            Wind::new(sample_rate, 0x1234_5678),
            Wind::step,
        )),
        Box::new(PureSource::new(BrownNoise::new(0xDEAD_BEEF), BrownNoise::step)),
        Box::new(PureSource::new(PinkNoise::new(0xCAFE_F00D), PinkNoise::step)),
        Box::new(PureSource::new(
            Thunder::new(sample_rate, 0x0BAD_5EED),
            Thunder::step,
        )),
    ]
}

pub struct Mixer {
    state: MixState,
    layer_gains: [f32; LAYER_COUNT],
    master_gain: f32,
    play_gain: f32,
    smoothing: f32,
    sources: Sources,
}

impl Mixer {
    /// Sequential mixer: generators run on the calling thread.
    pub fn new(sample_rate: f32) -> Self {
        Self::with_sources(sample_rate, default_sources(sample_rate))
    }

    /// Parallel mixer: each layer is synthesized by its own worker thread.
    /// Keep the returned [`LayerWorkers`] alive as long as the mixer is used.
    pub fn new_parallel(sample_rate: f32) -> (Self, LayerWorkers) {
        let (workers, sources) = LayerWorkers::spawn(default_sources(sample_rate));
        (Self::with_sources(sample_rate, sources), workers)
    }

    pub fn with_sources(sample_rate: f32, sources: Sources) -> Self {
        Self {
            state: MixState::default(),
            layer_gains: [0.0; LAYER_COUNT],
            master_gain: 0.0,
            play_gain: 0.0,
            smoothing: 1.0 - (-1.0 / (sample_rate * SMOOTHING_SECONDS)).exp(),
            sources,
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

        // Every source is advanced every sample (even at gain 0) so that
        // layers stay in lockstep and the sound never "jumps" when faded in.
        let mut mix = 0.0;
        for (source, gain) in self.sources.iter_mut().zip(self.layer_gains) {
            mix += source.next_sample() * gain;
        }

        soft_limit(mix * MIX_HEADROOM * self.master_gain * self.play_gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Layer;

    const SAMPLE_RATE: f32 = 48_000.0;

    fn all_layers_full(mixer: &mut Mixer) {
        mixer.apply(Command::SetPlaying(true));
        mixer.apply(Command::SetMasterVolume(1.0));
        for layer in Layer::ALL {
            mixer.apply(Command::SetLayerVolume { layer, volume: 1.0 });
        }
    }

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
        all_layers_full(&mut mixer);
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

    /// The core claim of the parallel design: synthesizing each layer on its
    /// own thread produces exactly the same audio as doing it sequentially,
    /// because every generator is a pure, deterministic function.
    #[test]
    fn parallel_synthesis_is_bit_identical_to_sequential() {
        // Stay inside the pre-filled part of the ring buffers (no underruns).
        const SAMPLES: usize = 4_000;

        let mut sequential = Mixer::new(SAMPLE_RATE);
        all_layers_full(&mut sequential);

        let (mut parallel, workers) = Mixer::new_parallel(SAMPLE_RATE);
        all_layers_full(&mut parallel);

        for i in 0..SAMPLES {
            let a = sequential.next_sample();
            let b = parallel.next_sample();
            assert_eq!(a, b, "sequential and parallel output differ at sample {i}");
        }
        assert_eq!(
            workers
                .underrun_counter()
                .load(std::sync::atomic::Ordering::Relaxed),
            0
        );
    }

    #[test]
    fn workers_keep_up_with_real_time_for_two_seconds() {
        let (mut mixer, workers) = Mixer::new_parallel(SAMPLE_RATE);
        all_layers_full(&mut mixer);

        // Consume at real-time speed (in 10 ms slices) for 2 seconds.
        let slice = (SAMPLE_RATE / 100.0) as usize;
        for _ in 0..200 {
            let start = std::time::Instant::now();
            for _ in 0..slice {
                let s = mixer.next_sample();
                assert!((-1.0..=1.0).contains(&s));
            }
            let remaining = std::time::Duration::from_millis(10).saturating_sub(start.elapsed());
            std::thread::sleep(remaining);
        }
        let underruns = workers
            .underrun_counter()
            .load(std::sync::atomic::Ordering::Relaxed);
        assert_eq!(underruns, 0, "audio thread starved {underruns} times");
    }
}
