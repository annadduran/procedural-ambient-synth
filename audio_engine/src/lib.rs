//! Procedural ambient sound engine.
//!
//! Every sound (tickles, wind, thunder, noise) is computed sample by sample with math,
//! in real time. There are no pre-recorded audio files, so the soundscape
//! never loops or repeats.
//!
//! Layout:
//! - `dsp`          pure, functional signal generators and filters
//! - `commands`     immutable commands and mix state (pure reducer)
//! - `mixer`        sums layers with smoothed gains and a soft limiter
//! - `parallel`     one worker thread per layer + lock-free ring buffers
//! - `audio_stream` dedicated audio thread + lock-free command channel
//! - `ffi`          safe C API for Kotlin (opaque handles, no raw pointers)

// Memory-safety guarantee enforced by the compiler: no `unsafe` code anywhere
// except the two native-interface modules below, which opt in explicitly.
#![deny(unsafe_code)]

#[cfg(target_os = "android")]
pub mod android;
pub mod audio_stream;
pub mod commands;
pub mod dsp;
pub mod ffi;
pub mod mixer;
pub mod parallel;
