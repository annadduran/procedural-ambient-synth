//! Pure filter and shaping functions.

/// One-pole low-pass filter step.
///
/// `alpha` in (0.0, 1.0]: small values filter heavily (dark sound),
/// 1.0 lets the input through unchanged.
pub fn lowpass(previous: f32, input: f32, alpha: f32) -> f32 {
    previous + alpha * (input - previous)
}

/// Soft limiter: smoothly squashes any input into (-1.0, 1.0).
///
/// Used on the master output so that summing many layers can never
/// clip harshly or exceed the valid sample range.
pub fn soft_limit(x: f32) -> f32 {
    x.tanh()
}

#[cfg(test)]
mod tests {
    use super::{lowpass, soft_limit};

    #[test]
    fn lowpass_with_alpha_one_is_identity() {
        assert_eq!(lowpass(0.3, 0.9, 1.0), 0.9);
    }

    #[test]
    fn lowpass_moves_toward_input() {
        let y = lowpass(0.0, 1.0, 0.1);
        assert!(y > 0.0 && y < 1.0);
    }

    #[test]
    fn soft_limit_is_bounded() {
        for x in [-1000.0_f32, -5.0, -1.0, 0.0, 1.0, 5.0, 1000.0] {
            let y = soft_limit(x);
            assert!((-1.0..=1.0).contains(&y));
        }
    }
}
