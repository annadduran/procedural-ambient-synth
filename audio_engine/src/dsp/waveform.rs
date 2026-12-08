//! Pure waveform functions.

use std::f32::consts::TAU;

/// Pure sine generator: same input, same output, no side effects.
///
/// `phase` is measured in cycles (0.0..1.0). Returns a sample in
/// `[-amplitude, amplitude]`.
pub fn sine(phase: f32, amplitude: f32) -> f32 {
    amplitude * (TAU * phase).sin()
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

    #[test]
    fn sine_is_deterministic() {
        assert_eq!(sine(0.25, 0.5), sine(0.25, 0.5));
    }
}
