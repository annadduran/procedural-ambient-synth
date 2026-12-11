//! Immutable commands and mix state.
//!
//! The UI never touches the audio engine's memory. It sends `Command`
//! values through a lock-free channel, and the engine folds them into a new
//! `MixState` with the pure function `reduce`.

/// Number of sound layers the mixer knows about.
pub const LAYER_COUNT: usize = 5;

/// A sound layer of the ambient mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Layer {
    Tickles = 0,
    Wind = 1,
    Brown = 2,
    Pink = 3,
    Thunder = 4,
}

impl Layer {
    /// Converts a raw index (e.g. coming from FFI) into a layer.
    /// Returns `None` for out-of-range values instead of panicking.
    pub fn from_index(index: i32) -> Option<Layer> {
        match index {
            0 => Some(Layer::Tickles),
            1 => Some(Layer::Wind),
            2 => Some(Layer::Brown),
            3 => Some(Layer::Pink),
            4 => Some(Layer::Thunder),
            _ => None,
        }
    }

    /// Every layer, in index order.
    pub const ALL: [Layer; LAYER_COUNT] = [
        Layer::Tickles,
        Layer::Wind,
        Layer::Brown,
        Layer::Pink,
        Layer::Thunder,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// A request from the UI to the audio engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    SetLayerVolume { layer: Layer, volume: f32 },
    SetMasterVolume(f32),
    SetPlaying(bool),
}

/// Immutable snapshot of the whole mix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixState {
    pub volumes: [f32; LAYER_COUNT],
    pub master: f32,
    pub playing: bool,
}

impl Default for MixState {
    fn default() -> Self {
        Self {
            // Tickles, Wind, Brown, Pink, Thunder
            volumes: [0.5, 0.3, 0.0, 0.0, 0.0],
            master: 0.7,
            playing: false,
        }
    }
}

/// Accepts only finite values and clamps them to `[0.0, 1.0]`.
/// NaN and infinities are rejected (`None`).
pub fn sanitize_volume(value: f32) -> Option<f32> {
    value.is_finite().then(|| value.clamp(0.0, 1.0))
}

/// Pure reducer: `(old state, command) -> new state`.
/// Invalid values leave the state unchanged.
pub fn reduce(state: MixState, command: Command) -> MixState {
    match command {
        Command::SetLayerVolume { layer, volume } => match sanitize_volume(volume) {
            Some(v) => {
                let mut volumes = state.volumes;
                volumes[layer.index()] = v;
                MixState { volumes, ..state }
            }
            None => state,
        },
        Command::SetMasterVolume(volume) => match sanitize_volume(volume) {
            Some(v) => MixState {
                master: v,
                ..state
            },
            None => state,
        },
        Command::SetPlaying(playing) => MixState { playing, ..state },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduce_does_not_modify_the_old_state() {
        let before = MixState::default();
        let after = reduce(
            before,
            Command::SetLayerVolume {
                layer: Layer::Tickles,
                volume: 1.0,
            },
        );
        assert_eq!(before, MixState::default());
        assert_eq!(after.volumes[Layer::Tickles.index()], 1.0);
    }

    #[test]
    fn volumes_are_clamped() {
        let s = reduce(
            MixState::default(),
            Command::SetLayerVolume {
                layer: Layer::Wind,
                volume: 7.5,
            },
        );
        assert_eq!(s.volumes[Layer::Wind.index()], 1.0);
        let s = reduce(s, Command::SetMasterVolume(-3.0));
        assert_eq!(s.master, 0.0);
    }

    #[test]
    fn nan_and_infinity_are_ignored() {
        let base = MixState::default();
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(reduce(base, Command::SetMasterVolume(bad)), base);
            assert_eq!(
                reduce(
                    base,
                    Command::SetLayerVolume {
                        layer: Layer::Pink,
                        volume: bad
                    }
                ),
                base
            );
        }
    }

    #[test]
    fn layer_from_index_rejects_out_of_range() {
        assert_eq!(Layer::from_index(0), Some(Layer::Tickles));
        assert_eq!(Layer::from_index(3), Some(Layer::Pink));
        assert_eq!(Layer::from_index(4), Some(Layer::Thunder));
        assert_eq!(Layer::from_index(-1), None);
        assert_eq!(Layer::from_index(5), None);
        assert_eq!(Layer::from_index(i32::MAX), None);
    }
}
