//! Interactive-free demo of the full engine: starts the audio thread, fades
//! layers in and out through the command channel and exits.
//!
//! Run with: `cargo run --release --example ambient_demo`

use audio_engine::audio_stream::AudioEngine;
use audio_engine::commands::{Command, Layer};
use std::thread::sleep;
use std::time::Duration;

fn set(engine: &AudioEngine, layer: Layer, volume: f32) {
    if !engine.send(Command::SetLayerVolume { layer, volume }) {
        eprintln!("command queue full, command dropped");
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = AudioEngine::start()?;
    engine.send(Command::SetMasterVolume(0.6));
    engine.send(Command::SetPlaying(true));

    println!("1/6 Brown noise only (deep rumble)...");
    set(&engine, Layer::Tickles, 0.0);
    set(&engine, Layer::Wind, 0.0);
    set(&engine, Layer::Brown, 0.8);
    sleep(Duration::from_secs(4));

    println!("2/6 Pink noise only...");
    set(&engine, Layer::Brown, 0.0);
    set(&engine, Layer::Pink, 0.8);
    sleep(Duration::from_secs(4));

    println!("3/6 Tickles...");
    set(&engine, Layer::Pink, 0.0);
    set(&engine, Layer::Tickles, 0.8);
    sleep(Duration::from_secs(6));

    println!("4/6 Wind...");
    set(&engine, Layer::Tickles, 0.0);
    set(&engine, Layer::Wind, 0.8);
    sleep(Duration::from_secs(6));

    println!("5/6 Thunder (a rumble every 6-18 s, starts after ~2 s)...");
    set(&engine, Layer::Wind, 0.0);
    set(&engine, Layer::Thunder, 1.0);
    sleep(Duration::from_secs(14));

    println!("6/6 Tickles + wind + thunder + a little brown noise...");
    set(&engine, Layer::Tickles, 0.6);
    set(&engine, Layer::Wind, 0.4);
    set(&engine, Layer::Brown, 0.2);
    set(&engine, Layer::Thunder, 0.7);
    sleep(Duration::from_secs(10));

    println!("Underruns so far: {} (0 = the worker threads always kept up)", engine.underruns());
    println!("Fading out...");
    engine.send(Command::SetPlaying(false));
    sleep(Duration::from_millis(500));
    Ok(())
}
