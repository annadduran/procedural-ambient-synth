//! Long-running stability test for the live engine.
//!
//! Runs the real audio engine (worker threads + sound card) with every layer
//! active, at a very low master volume, for N seconds, and prints the underrun
//! counter periodically. Memory is sampled from outside with `ps`
//! (see `scripts/soak-test.sh`).
//!
//! Run with: `cargo run --release --example soak_test -- 600`

use audio_engine::audio_stream::AudioEngine;
use audio_engine::commands::{Command, Layer};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seconds: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);

    let engine = AudioEngine::start()?;
    engine.send(Command::SetMasterVolume(0.05)); // almost inaudible on purpose
    for layer in Layer::ALL {
        engine.send(Command::SetLayerVolume { layer, volume: 1.0 });
    }
    engine.send(Command::SetPlaying(true));

    println!("pid={} duration={}s", std::process::id(), seconds);
    let start = Instant::now();
    let mut tick = 0u64;
    while start.elapsed() < Duration::from_secs(seconds) {
        std::thread::sleep(Duration::from_secs(1));
        tick += 1;
        // Exercise the command channel the way a UI would: wiggle a volume.
        let volume = 0.5 + 0.5 * ((tick as f32) * 0.3).sin();
        engine.send(Command::SetLayerVolume {
            layer: Layer::Tickles,
            volume,
        });
        if tick.is_multiple_of(30) {
            println!("t={tick:>5}s underruns={}", engine.underruns());
        }
    }
    println!(
        "DONE after {}s, underruns={}",
        start.elapsed().as_secs(),
        engine.underruns()
    );
    engine.send(Command::SetPlaying(false));
    std::thread::sleep(Duration::from_millis(300));
    Ok(())
}
