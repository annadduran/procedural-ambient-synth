//! C-compatible API used by Kotlin (JNA on desktop, JNI/JNA on Android).
//!
//! Security design:
//! - **No raw pointers cross the boundary.** Kotlin only holds an opaque
//!   `u64` handle; the engine itself never leaves Rust memory. That removes
//!   null-pointer, use-after-free and double-free bugs by construction: a
//!   destroyed or made-up handle is simply not found in the registry.
//! - Every argument is validated (finite floats, layer in range).
//! - Every function is wrapped in `catch_unwind`, so a Rust panic can never
//!   unwind into the JVM (which would be undefined behaviour).
//! - Functions return status codes; none of them panics on bad input.
//! - This module contains **no `unsafe` blocks**.

// Only the `#[unsafe(no_mangle)]` export attributes need this; the module has no
// `unsafe` blocks.
#![allow(unsafe_code)]

use crate::audio_stream::AudioEngine;
use crate::commands::{Command, Layer};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub const STATUS_OK: i32 = 0;
pub const STATUS_INVALID_HANDLE: i32 = -1;
pub const STATUS_INVALID_ARGUMENT: i32 = -2;
pub const STATUS_QUEUE_FULL: i32 = -3;
pub const STATUS_PANIC: i32 = -4;

/// Handle value returned when the engine could not be created.
pub const INVALID_HANDLE: u64 = 0;

type Registry = HashMap<u64, AudioEngine>;

static ENGINES: OnceLock<Mutex<Registry>> = OnceLock::new();
/// Handles are never reused, so a stale handle can never alias a new engine.
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

fn registry() -> MutexGuard<'static, Registry> {
    ENGINES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        // A poisoned lock only means another call panicked; the map is still valid.
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Runs `f`, converting any panic into `STATUS_PANIC`.
fn guarded(f: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(STATUS_PANIC)
}

fn with_engine(handle: u64, f: impl FnOnce(&AudioEngine) -> i32) -> i32 {
    match registry().get(&handle) {
        Some(engine) => f(engine),
        None => STATUS_INVALID_HANDLE,
    }
}

fn send_status(engine: &AudioEngine, command: Command) -> i32 {
    if engine.send(command) {
        STATUS_OK
    } else {
        STATUS_QUEUE_FULL
    }
}

/// Creates an engine and starts audio output (silent until `engine_set_playing`).
/// Returns an opaque handle, or `0` on failure.
#[unsafe(no_mangle)]
pub extern "C" fn engine_create() -> u64 {
    catch_unwind(|| match AudioEngine::start() {
        Ok(engine) => {
            let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
            registry().insert(handle, engine);
            handle
        }
        Err(err) => {
            eprintln!("engine_create failed: {err}");
            INVALID_HANDLE
        }
    })
    .unwrap_or(INVALID_HANDLE)
}

/// Stops audio and frees the engine. Safe to call with an unknown or already
/// destroyed handle (returns `STATUS_INVALID_HANDLE`).
#[unsafe(no_mangle)]
pub extern "C" fn engine_destroy(handle: u64) -> i32 {
    guarded(|| {
        // Remove under the lock, drop outside it (dropping joins the audio thread).
        let removed = registry().remove(&handle);
        match removed {
            Some(engine) => {
                drop(engine);
                STATUS_OK
            }
            None => STATUS_INVALID_HANDLE,
        }
    })
}

/// Starts (`playing != 0`) or fades out (`playing == 0`) the sound.
#[unsafe(no_mangle)]
pub extern "C" fn engine_set_playing(handle: u64, playing: i32) -> i32 {
    guarded(|| {
        with_engine(handle, |engine| {
            send_status(engine, Command::SetPlaying(playing != 0))
        })
    })
}

/// Sets one layer's volume (`layer`: 0 tickles, 1 wind, 2 brown, 3 pink, 4 thunder; `volume` 0.0..=1.0).
#[unsafe(no_mangle)]
pub extern "C" fn engine_set_layer_volume(handle: u64, layer: i32, volume: f32) -> i32 {
    guarded(|| {
        let Some(layer) = Layer::from_index(layer) else {
            return STATUS_INVALID_ARGUMENT;
        };
        if !volume.is_finite() {
            return STATUS_INVALID_ARGUMENT;
        }
        with_engine(handle, |engine| {
            send_status(engine, Command::SetLayerVolume { layer, volume })
        })
    })
}

/// Number of audio samples that were missing when the sound card asked for
/// them (0 = perfect real-time behaviour). Negative values are status codes.
#[unsafe(no_mangle)]
pub extern "C" fn engine_get_underruns(handle: u64) -> i64 {
    catch_unwind(AssertUnwindSafe(|| match registry().get(&handle) {
        Some(engine) => i64::try_from(engine.underruns()).unwrap_or(i64::MAX),
        None => i64::from(STATUS_INVALID_HANDLE),
    }))
    .unwrap_or(i64::from(STATUS_PANIC))
}

/// Sets the master volume (0.0..=1.0).
#[unsafe(no_mangle)]
pub extern "C" fn engine_set_master_volume(handle: u64, volume: f32) -> i32 {
    guarded(|| {
        if !volume.is_finite() {
            return STATUS_INVALID_ARGUMENT;
        }
        with_engine(handle, |engine| {
            send_status(engine, Command::SetMasterVolume(volume))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_handles_are_rejected_not_crashed() {
        assert_eq!(engine_set_playing(0, 1), STATUS_INVALID_HANDLE);
        assert_eq!(engine_set_playing(999_999, 1), STATUS_INVALID_HANDLE);
        assert_eq!(engine_set_master_volume(u64::MAX, 0.5), STATUS_INVALID_HANDLE);
        assert_eq!(engine_get_underruns(0), i64::from(STATUS_INVALID_HANDLE));
        assert_eq!(engine_destroy(0), STATUS_INVALID_HANDLE);
        assert_eq!(engine_destroy(u64::MAX), STATUS_INVALID_HANDLE);
    }

    #[test]
    fn bad_arguments_are_rejected() {
        assert_eq!(
            engine_set_layer_volume(1, 99, 0.5),
            STATUS_INVALID_ARGUMENT
        );
        assert_eq!(
            engine_set_layer_volume(1, -1, 0.5),
            STATUS_INVALID_ARGUMENT
        );
        assert_eq!(
            engine_set_layer_volume(1, 0, f32::NAN),
            STATUS_INVALID_ARGUMENT
        );
        assert_eq!(
            engine_set_master_volume(1, f32::INFINITY),
            STATUS_INVALID_ARGUMENT
        );
    }

    /// Hammers every FFI function from many threads at once with made-up
    /// handles and hostile arguments. Nothing may panic, crash or deadlock,
    /// and every call must return an error status.
    #[test]
    fn concurrent_hostile_calls_are_all_rejected_safely() {
        const THREADS: u64 = 8;
        const CALLS_PER_THREAD: u64 = 20_000;

        let workers: Vec<_> = (0..THREADS)
            .map(|t| {
                std::thread::spawn(move || {
                    let mut state = 0x9E37_79B9_u64 ^ (t + 1);
                    let mut next = move || {
                        // xorshift64: cheap pseudo-random numbers
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        state
                    };
                    for _ in 0..CALLS_PER_THREAD {
                        // Handle 0 and u64::MAX can never exist; random ones almost never do.
                        let handle = match next() % 3 {
                            0 => 0,
                            1 => u64::MAX,
                            _ => next() | (1 << 40),
                        };
                        let layer = (next() % 200) as i32 - 100;
                        let volume = match next() % 4 {
                            0 => f32::NAN,
                            1 => f32::INFINITY,
                            2 => -1.0e30,
                            _ => 0.5,
                        };
                        let statuses = [
                            engine_set_playing(handle, (next() % 3) as i32 - 1),
                            engine_set_layer_volume(handle, layer, volume),
                            engine_set_master_volume(handle, volume),
                            engine_destroy(handle),
                        ];
                        assert!(statuses.iter().all(|s| *s < 0), "accepted a hostile call");
                        assert!(engine_get_underruns(handle) < 0);
                    }
                })
            })
            .collect();

        for worker in workers {
            worker.join().expect("an FFI call panicked or crashed a thread");
        }
    }

    /// Needs a real audio output device, so it is skipped by default.
    /// Run with: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn full_lifecycle_with_real_device() {
        let handle = engine_create();
        assert_ne!(handle, INVALID_HANDLE);
        assert_eq!(engine_set_playing(handle, 1), STATUS_OK);
        assert_eq!(engine_set_layer_volume(handle, 0, 0.8), STATUS_OK);
        assert_eq!(engine_set_master_volume(handle, 0.5), STATUS_OK);
        assert_eq!(engine_destroy(handle), STATUS_OK);
        // Double destroy must be harmless.
        assert_eq!(engine_destroy(handle), STATUS_INVALID_HANDLE);
        // Using a destroyed handle must be harmless.
        assert_eq!(engine_set_playing(handle, 0), STATUS_INVALID_HANDLE);
    }
}
