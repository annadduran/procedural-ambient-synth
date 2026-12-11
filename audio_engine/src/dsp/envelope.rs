//! ADSR envelope as a pure function of time.
//!
//! The envelope has no state: given the parameters and the time `t` (seconds
//! since the trigger) it returns the gain in `[0.0, 1.0]`. That makes it
//! trivially composable (`sample * adsr_level(params, t)`) and testable.

/// ADSR parameters, all times in seconds.
///
/// `hold` is the moment (measured from the trigger) at which the "key is
/// released" and the release stage begins. It should be `>= attack + decay`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub hold: f32,
    pub release: f32,
}

impl Adsr {
    /// Total duration of the sound: everything after this is silence.
    pub fn duration(self) -> f32 {
        self.hold + self.release
    }
}

/// Envelope gain at time `t` seconds after the trigger.
pub fn adsr_level(p: Adsr, t: f32) -> f32 {
    let attack = p.attack.max(f32::EPSILON);
    let decay = p.decay.max(f32::EPSILON);
    let release = p.release.max(f32::EPSILON);
    let sustain = p.sustain.clamp(0.0, 1.0);

    let level = if t < 0.0 {
        0.0
    } else if t < attack {
        t / attack
    } else if t < attack + decay {
        1.0 - (1.0 - sustain) * (t - attack) / decay
    } else if t < p.hold {
        sustain
    } else if t < p.hold + release {
        sustain * (1.0 - (t - p.hold) / release)
    } else {
        0.0
    };
    level.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Adsr = Adsr {
        attack: 1.0,
        decay: 1.0,
        sustain: 0.5,
        hold: 4.0,
        release: 2.0,
    };

    #[test]
    fn follows_the_four_stages() {
        assert_eq!(adsr_level(P, 0.0), 0.0);
        assert!((adsr_level(P, 0.5) - 0.5).abs() < 1e-6); // attack ramp
        assert!((adsr_level(P, 1.0) - 1.0).abs() < 1e-6); // peak
        assert!((adsr_level(P, 2.0) - 0.5).abs() < 1e-6); // decayed to sustain
        assert!((adsr_level(P, 3.0) - 0.5).abs() < 1e-6); // sustain
        assert!((adsr_level(P, 5.0) - 0.25).abs() < 1e-6); // halfway through release
        assert_eq!(adsr_level(P, 6.0), 0.0);
        assert_eq!(adsr_level(P, 99.0), 0.0);
    }

    #[test]
    fn is_always_in_unit_range_even_with_degenerate_parameters() {
        let degenerate = Adsr {
            attack: 0.0,
            decay: 0.0,
            sustain: 5.0,
            hold: 0.0,
            release: 0.0,
        };
        for i in -10..1000 {
            let v = adsr_level(degenerate, i as f32 * 0.01);
            assert!(v.is_finite() && (0.0..=1.0).contains(&v));
        }
    }

    #[test]
    fn duration_is_hold_plus_release() {
        assert_eq!(P.duration(), 6.0);
    }
}
