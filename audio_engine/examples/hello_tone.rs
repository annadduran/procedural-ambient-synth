//! Hello audio: plays a 440 Hz sine tone for 3 seconds.
//!
//! Run with: `cargo run --release --example hello_tone`

use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    Device, Error, FromSample, OutputCallbackInfo, SampleFormat, SizedSample, StreamConfig,
};
use std::f32::consts::TAU;
use std::time::Duration;

/// Pure waveform generator: no side effects, same input -> same output.
/// `phase` is in cycles (0.0..1.0), `amplitude` scales the output.
/// Returns a normalized sample in [-amplitude, amplitude].
fn sine(phase: f32, amplitude: f32) -> f32 {
    amplitude * (TAU * phase).sin()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no default output device found");
    let config = device.default_output_config()?;
    println!("Output device: {}", device.id()?);
    println!("Output config: {config:?}");
    println!("Playing a 440 Hz tone for 3 seconds...");

    match config.sample_format() {
        SampleFormat::F32 => run::<f32>(&device, config.into()),
        SampleFormat::I16 => run::<i16>(&device, config.into()),
        other => Err(format!("unsupported sample format: {other}").into()),
    }
}

fn run<T>(device: &Device, config: StreamConfig) -> Result<(), Box<dyn std::error::Error>>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    const FREQUENCY: f32 = 440.0;
    const AMPLITUDE: f32 = 0.4; // moderate level; never use 1.0 to protect ears and speakers

    // The only state is the phase accumulator; the waveform itself is pure.
    let mut phase = 0.0_f32;
    let phase_step = FREQUENCY / sample_rate;
    let mut next_sample = move || {
        let sample = sine(phase, AMPLITUDE);
        phase = (phase + phase_step).fract();
        sample
    };

    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &OutputCallbackInfo| {
            // No allocation and no locks inside the audio callback.
            for frame in data.chunks_mut(channels) {
                let value = T::from_sample(next_sample());
                for out in frame.iter_mut() {
                    *out = value;
                }
            }
        },
        |err: Error| eprintln!("stream error: {err}"),
        None,
    )?;

    stream.play()?;
    std::thread::sleep(Duration::from_secs(3));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::sine;

    #[test]
    fn sine_stays_in_range() {
        for i in 0..1000 {
            let s = sine(i as f32 / 1000.0, 1.0);
            assert!((-1.0..=1.0).contains(&s));
        }
    }
}
