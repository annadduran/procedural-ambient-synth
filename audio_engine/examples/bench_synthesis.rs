//! Offline benchmark: how much faster than real time can the mixer synthesize?
//!
//! Renders 60 seconds of audio with every layer at full volume and reports the
//! "real-time factor" and the equivalent CPU load of one core.
//!
//! Run with: `cargo run --release --example bench_synthesis`

use audio_engine::commands::{Command, Layer};
use audio_engine::mixer::Mixer;
use std::time::Instant;

fn main() {
    const SAMPLE_RATE: f32 = 48_000.0;
    const SECONDS: usize = 60;
    let total_samples = SAMPLE_RATE as usize * SECONDS;

    let mut mixer = Mixer::new(SAMPLE_RATE);
    mixer.apply(Command::SetPlaying(true));
    mixer.apply(Command::SetMasterVolume(1.0));
    for layer in Layer::ALL {
        mixer.apply(Command::SetLayerVolume { layer, volume: 1.0 });
    }

    let start = Instant::now();
    let mut checksum = 0.0_f64; // prevents the optimizer from deleting the work
    for _ in 0..total_samples {
        checksum += f64::from(mixer.next_sample());
    }
    let elapsed = start.elapsed().as_secs_f64();

    let realtime_factor = SECONDS as f64 / elapsed;
    let core_load_percent = 100.0 / realtime_factor;
    println!("Synthesized {SECONDS} s of audio (5 layers, 48 kHz) in {elapsed:.3} s");
    println!("Real-time factor: {realtime_factor:.0}x faster than real time");
    println!("Equivalent load on one CPU core: {core_load_percent:.2} %");
    println!("(checksum {checksum:.3})");
}
