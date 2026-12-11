# Procedural Ambient Synth

A cross-platform ambient sound synthesizer where **every sound is computed live
with math. There are no pre-recorded audio files** (no `.mp3`/`.wav` loops), so
the soundscape never repeats.

- **Audio engine:** Rust (`audio_engine/`): functional DSP, one worker thread per
  sound layer, lock-free ring buffers, a lock-free command channel and a
  memory-safe C/JNI API.
- **App:** Kotlin Multiplatform + Compose Multiplatform (`app/`): shared UI and
  logic running on **Desktop (macOS/JVM)** and **Android**.

## Why

Looped audio files are easy for the brain to recognise after a few minutes:
the same raindrop, the same loop seam. That repetition pulls attention away
from deep work and sleep. Generating the sound procedurally removes the loop
altogether, works 100 % offline and costs almost no storage.

## Features

| Feature | Details |
|---|---|
| 5 sound layers | Tickles (random sine droplets over a soft hiss), Wind, Brown noise, Pink noise, Thunder |
| Draggable sound nodes | Drag a node toward the centre to make it louder, away to fade it |
| Sliders | Per-layer and master volume, kept in sync with the nodes |
| Pomodoro timer | Focus / break phases with a progress bar (shared Kotlin code) |
| Saved settings | Volumes and node positions are restored on the next launch |
| Live health indicator | Shows the audio *underrun* counter (0 = real-time audio is healthy) |

## Architecture at a glance

```
┌────────────────────────────────────────────────────────────┐
│  UI  (Compose Multiplatform, commonMain)                   │
│  Sound-node canvas · sliders · Pomodoro                    │
└──────────────────────────┬─────────────────────────────────┘
                           │ StateFlow<MixState> (immutable)
┌──────────────────────────▼─────────────────────────────────┐
│  Domain + store (Kotlin, commonMain)                       │
│  MixState · PomodoroState · pure reducers · MixStore       │
│  AudioEngine interface (expect/actual)                     │
└──────────────┬──────────────────────────────┬──────────────┘
      JNA (desktop)                    JNI (Android)
               │  opaque u64 handle           │
┌──────────────▼──────────────────────────────▼──────────────┐
│  Rust audio engine                                         │
│   UI thread ──commands──► bounded lock-free channel        │
│   5 worker threads ──► lock-free ring buffers (one/layer)  │
│   audio callback: read buffers + mix + soft limiter        │
└────────────────────────────────────────────────────────────┘
```

See [`docs/architecture.md`](docs/architecture.md) for the full design.

## Course requirements and where to find them

| Requirement | Where |
|---|---|
| Functional programming | Pure DSP functions and `state -> (state, sample)` generators in `audio_engine/src/dsp/`; pure reducers and immutable state in `app/shared/src/commonMain/.../domain/` |
| Concurrency | Worker thread per layer + lock-free ring buffers (`audio_engine/src/parallel.rs`), lock-free command channel (`audio_stream.rs`), Kotlin coroutines and `StateFlow` |
| Rust | The whole audio engine (`audio_engine/`) |
| Kotlin Multiplatform (≥ 2 platforms) | `app/`: Desktop (JVM) and Android sharing the `shared` module |
| Security | [`docs/security-evaluation.md`](docs/security-evaluation.md) |

## Repository layout

```
audio_engine/              Rust crate (cdylib + rlib)
  src/dsp/                 noise, tickles, wind, thunder, ADSR, filters (pure)
  src/commands.rs          immutable commands + mix state + pure reducer
  src/mixer.rs             mixing, smoothed gains, soft limiter
  src/parallel.rs          worker threads + lock-free ring buffers
  src/audio_stream.rs      audio thread, command channel (cpal)
  src/ffi.rs               safe C API (opaque handles, no raw pointers)
  src/android.rs           Android-only JNI glue
  examples/                demos, benchmark, soak test
app/                       Kotlin Multiplatform project (Gradle)
  shared/                  common code + platform `actual`s
  desktopApp/              Compose Desktop launcher / packaging
  androidApp/              Android launcher
scripts/                   build-android-lib.sh, soak-test.sh
docs/                      architecture, security evaluation, user guide
```

## Requirements

- Rust (stable) via [rustup](https://rustup.rs)
- JDK 21
- Android Studio with SDK platform 37, NDK, and an emulator or device (Android only)
- `cargo install cargo-ndk` and `rustup target add aarch64-linux-android` (Android only)

## Build and run

### Rust engine

```bash
cd audio_engine
cargo test                                   # unit tests
cargo clippy --all-targets -- -D warnings    # lints
cargo build --release                        # builds libaudio_engine.dylib/.so/.dll
cargo run --release --example ambient_demo   # hear every layer (about 40 s)
cargo run --release --example bench_synthesis
```

### Desktop app

```bash
cd audio_engine && cargo build --release      # the app bundles this library
cd ../app
./gradlew :desktopApp:run                     # run
./gradlew :desktopApp:packageDmg              # macOS installer (build on macOS)
```

The Gradle build copies the Rust library into the app resources, so the
installer is self-contained. `.msi` / `.deb` targets are configured, but
installers can only be produced on their own operating system.

### Android app

```bash
./scripts/build-android-lib.sh                # builds libaudio_engine.so into jniLibs
cd app
./gradlew :androidApp:assembleDebug
adb install -r androidApp/build/outputs/apk/debug/androidApp-debug.apk
```

The `.so` is a build artifact and is not committed (see `.gitignore`), so run
the script first. `minSdk` is 26 because the audio backend (AAudio) requires it.

### Tests

```bash
cd app && ./gradlew :shared:jvmTest           # Kotlin domain + store tests
cd audio_engine && cargo test                 # Rust tests
```

## Documentation

- [Architecture](docs/architecture.md)
- [Security evaluation](docs/security-evaluation.md)
- [User guide](docs/user-guide.md)

## Known limitations

- Android was verified on an **emulator** (arm64, Android 37); only the `arm64-v8a` library is built by default (`ABIS` in the script adds more).
- Desktop packaging was produced and checked on **macOS**. Windows and Linux builds need their own machines; the code is portable but those installers were not built here.
- iOS is not included.
- The audio is mono (the same signal on every channel).
