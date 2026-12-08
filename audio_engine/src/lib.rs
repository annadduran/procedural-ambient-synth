//! Procedural ambient sound engine.
//!
//! Every sound (tickles, wind, noise) is computed sample by sample with math,
//! in real time. There are no pre-recorded audio files, so the soundscape
//! never loops or repeats.
//!
//! Layout:
//! - `dsp`          pure, functional signal generators and filters
//! - `commands`     immutable commands and mix state (pure reducer)
//! - `mixer`        sums layers with smoothed gains and a soft limiter
//! - `audio_stream` dedicated audio thread + lock-free command channel
//! - `ffi`          safe C API for Kotlin (opaque handles, no raw pointers)

pub mod audio_stream;
pub mod commands;
pub mod dsp;
pub mod ffi;
pub mod mixer;
