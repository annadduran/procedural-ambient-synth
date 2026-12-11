//! Digital signal processing building blocks.
//!
//! Functional style: waveform and filter functions are pure, and every
//! generator takes its state by value and returns `(new_state, sample)`.
//! No generator mutates anything in place or touches global state.

pub mod envelope;
pub mod filter;
pub mod noise;
pub mod thunder;
pub mod tickles;
pub mod waveform;
pub mod wind;
