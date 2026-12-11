//! Audio output: owns the `cpal` stream on a dedicated thread and receives
//! commands through a bounded, lock-free channel.
//!
//! Concurrency model:
//! - the UI/FFI thread only calls `AudioEngine::send` (non-blocking);
//! - one **worker thread per sound layer** synthesizes samples in parallel
//!   into lock-free ring buffers (see [`crate::parallel`]);
//! - a dedicated thread owns the output stream (streams are not `Send` on
//!   every platform, so they never cross threads);
//! - the real-time audio callback drains the command channel with `try_recv`,
//!   reads the ring buffers and mixes. It never locks, blocks or allocates.

use crate::commands::Command;
use crate::mixer::Mixer;
use crate::parallel::LayerWorkers;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, OutputCallbackInfo, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_channel::{Receiver, Sender, bounded};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::JoinHandle;

/// Pending commands the queue can hold. If the UI floods the engine, extra
/// commands are dropped instead of blocking or growing memory.
const COMMAND_QUEUE_CAPACITY: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    NoOutputDevice,
    UnsupportedSampleFormat(String),
    Backend(String),
    ThreadFailed,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::NoOutputDevice => write!(f, "no audio output device found"),
            EngineError::UnsupportedSampleFormat(s) => {
                write!(f, "unsupported sample format: {s}")
            }
            EngineError::Backend(msg) => write!(f, "audio backend error: {msg}"),
            EngineError::ThreadFailed => write!(f, "audio thread failed to start"),
        }
    }
}

impl std::error::Error for EngineError {}

fn backend_error(err: impl fmt::Display) -> EngineError {
    EngineError::Backend(err.to_string())
}

/// Handle to a running audio engine. Dropping it stops the audio.
pub struct AudioEngine {
    command_tx: Sender<Command>,
    shutdown_tx: Sender<()>,
    underruns: Arc<AtomicU64>,
    thread: Option<JoinHandle<()>>,
}

impl AudioEngine {
    /// Opens the default output device and starts the (initially silent) stream.
    pub fn start() -> Result<Self, EngineError> {
        let (command_tx, command_rx) = bounded::<Command>(COMMAND_QUEUE_CAPACITY);
        let (shutdown_tx, shutdown_rx) = bounded::<()>(1);
        let (ready_tx, ready_rx) = bounded::<Result<Arc<AtomicU64>, EngineError>>(1);

        let thread = std::thread::Builder::new()
            .name("audio-engine".into())
            .spawn(move || match build_stream(command_rx) {
                Ok((stream, workers)) => {
                    let _ = ready_tx.send(Ok(workers.underrun_counter()));
                    // Keep the stream alive until shutdown is requested
                    // (or the engine handle is dropped).
                    let _ = shutdown_rx.recv();
                    // Stop the audio callback first, then the workers.
                    drop(stream);
                    drop(workers);
                }
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                }
            })
            .map_err(|_| EngineError::ThreadFailed)?;

        match ready_rx.recv() {
            Ok(Ok(underruns)) => Ok(Self {
                command_tx,
                shutdown_tx,
                underruns,
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => Err(EngineError::ThreadFailed),
        }
    }

    /// Queues a command without blocking. Returns `false` if the queue is full.
    pub fn send(&self, command: Command) -> bool {
        self.command_tx.try_send(command).is_ok()
    }

    /// Samples that were missing when the sound card asked for them.
    /// `0` means the worker threads always kept up with real time.
    pub fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.shutdown_tx.try_send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn build_stream(command_rx: Receiver<Command>) -> Result<(Stream, LayerWorkers), EngineError> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or(EngineError::NoOutputDevice)?;
    let supported = device.default_output_config().map_err(backend_error)?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();

    let (stream, workers) = match format {
        SampleFormat::F32 => build_typed::<f32>(&device, config, command_rx)?,
        SampleFormat::I16 => build_typed::<i16>(&device, config, command_rx)?,
        SampleFormat::U16 => build_typed::<u16>(&device, config, command_rx)?,
        other => return Err(EngineError::UnsupportedSampleFormat(other.to_string())),
    };
    stream.play().map_err(backend_error)?;
    Ok((stream, workers))
}

fn build_typed<T>(
    device: &Device,
    config: StreamConfig,
    command_rx: Receiver<Command>,
) -> Result<(Stream, LayerWorkers), EngineError>
where
    T: SizedSample + FromSample<f32> + Send + 'static,
{
    let channels = config.channels as usize;
    let (mut mixer, workers) = Mixer::new_parallel(config.sample_rate as f32);

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &OutputCallbackInfo| {
                // Real-time rules: no locks, no allocation, no blocking.
                while let Ok(command) = command_rx.try_recv() {
                    mixer.apply(command);
                }
                for frame in data.chunks_mut(channels) {
                    let value = T::from_sample(mixer.next_sample());
                    for out in frame.iter_mut() {
                        *out = value;
                    }
                }
            },
            |err: cpal::Error| eprintln!("audio stream error: {err}"),
            None,
        )
        .map_err(backend_error)?;
    Ok((stream, workers))
}
