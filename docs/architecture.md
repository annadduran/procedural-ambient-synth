# Architecture

## 1. Goal

Produce ambient sound **without any recorded audio** and without ever missing a
sample. A sound card asks for 44 100 / 48 000 samples per second; if the program
is late even once the listener hears a click (an *underrun*). The design
therefore separates three concerns:

1. **Synthesis** (heavy math) runs on its own threads.
2. **The real-time audio callback** only reads and mixes, so it never waits.
3. **The UI** never touches audio memory; it sends small immutable messages.

## 2. Components

| Component | Language | Responsibility |
|---|---|---|
| `audio_engine` | Rust | Synthesis, mixing, audio output, safe native API |
| `app/shared` | Kotlin (common) | State, reducers, store, Pomodoro, UI |
| `app/desktopApp` | Kotlin (JVM) | Desktop window + packaging |
| `app/androidApp` | Kotlin (Android) | Android activity |
| Platform `actual`s | Kotlin | Engine binding (JNA / JNI), settings storage |

## 3. Threads (Rust)

```
 UI / JVM thread
      │  Command (immutable enum)
      ▼
 bounded channel (crossbeam, 256 slots, try_send / try_recv)
      │
      ▼
 ┌─────────────────────────── audio callback (real time) ────────────────────────────┐
 │ 1. drain commands with try_recv → new MixState (pure reducer)                      │
 │ 2. for each frame: pop one sample from each ring buffer                            │
 │ 3. multiply by smoothed gains, sum, soft-limit, write to the sound card            │
 └──────▲───────────▲───────────▲───────────▲───────────▲───────────────────────────┘
        │ ring      │ ring      │ ring      │ ring      │ ring   (rtrb, SPSC, wait-free)
   worker 0    worker 1    worker 2    worker 3    worker 4
   Tickles     Wind        Brown       Pink        Thunder
```

- Each **worker** owns one generator and keeps its ring buffer topped up
  (batches of 256 samples; sleeps 1 ms when the buffer is full).
- The **audio callback** never locks, never allocates and never blocks. If a
  worker is ever late it reads silence for that layer and increments an atomic
  *underrun* counter; it never waits.
- A dedicated **engine thread** owns the `cpal` stream (streams are not `Send`
  on every platform) and the workers, and shuts everything down in order:
  stream first, then workers.
- The buffers are pre-filled before audio starts, so playback never begins with
  a burst of silence.

### Why per-layer threads?

Each layer is independent, so they parallelise naturally. The benchmark
(`examples/bench_synthesis.rs`) shows the whole mixer is cheap on one core, so
the point of this design is **isolation and headroom**: heavy layers can be
added without ever risking the real-time callback, and the callback's work is
reduced to a few array reads. Tests also prove the parallel output is
**bit-identical** to sequential synthesis.

## 4. Functional DSP

Generators are immutable values: `step(self) -> (Self, f32)`.

| Piece | Kind |
|---|---|
| `sine(phase, amplitude)`, `lowpass`, `soft_limit`, `adsr_level` | pure functions |
| `WhiteNoise`, `PinkNoise`, `BrownNoise`, `Wind`, `Tickles`, `Thunder` | state in → (state out, sample) |
| Droplet (`Tickles`) | sine pulse × exponentially decaying envelope, started at random Poisson times |
| Thunder | low-passed brown noise × random ADSR envelope |

`PureSource` is a thin adapter that holds the current state of a generator so
the mixer and workers can call it uniformly; the generator itself stays pure.
Because the generators are deterministic for a given seed, they are easy to test
and the parallel engine can be compared sample-for-sample with the sequential one.

## 5. Immutable state and message passing

```
UI action ──► reduce(MixState, MixAction) ──► new MixState ──► StateFlow ──► UI
                                    │
                                    └─► only the changed values are sent to the engine
```

- **Kotlin:** `MixState` / `PomodoroState` are immutable data classes; `reduce`
  and `reducePomodoro` are pure functions. `MixStore` exposes `StateFlow`s.
- **Rust:** `MixState` is `Copy`; `reduce` is pure and ignores invalid values
  (NaN, infinity); volumes are clamped to `0..=1`.
- Node positions live in the state; the reducer keeps node distance and volume
  in sync (`volume = (1 − distance)²`, with its exact inverse).

## 6. Native API (FFI / JNI)

All functions use an **opaque, never-reused `u64` handle**. No pointers cross
the boundary.

| Function | Purpose |
|---|---|
| `engine_create() -> u64` | start audio (0 on failure) |
| `engine_destroy(handle) -> i32` | stop audio and free the engine |
| `engine_set_playing(handle, i32) -> i32` | fade in / out |
| `engine_set_layer_volume(handle, layer, f32) -> i32` | layer 0..4 |
| `engine_set_master_volume(handle, f32) -> i32` | master |
| `engine_get_underruns(handle) -> i64` | health counter |

Return codes: `0` ok, `-1` invalid handle, `-2` invalid argument, `-3` queue
full, `-4` internal panic caught. Android adds `NativeEngine.nativeInit(context)`
(the audio backend needs the `JavaVM` and app `Context`) and JNI wrappers with
the same behaviour.

## 7. Kotlin Multiplatform structure

- `commonMain`: domain, store, UI, `AudioEngine` interface, `expect` functions.
- `jvmMain`: `JnaAudioEngine` (JNA) and a file-based settings store.
- `androidMain`: `NativeEngine` (JNI) and a SharedPreferences settings store.
- If the native library cannot be loaded, a `SilentAudioEngine` keeps the UI
  alive and shows the reason instead of crashing.

## 8. Design decisions

| Decision | Reason |
|---|---|
| Opaque handles instead of pointers | removes null / use-after-free / double-free by construction |
| Bounded channels and rings | no unbounded memory growth; the UI can never block the audio |
| Volume smoothing (≈ 20 ms) | no clicks when a volume jumps |
| Soft limiter (`tanh`) | summing layers can never exceed `[-1, 1]` |
| Fixed seeds | reproducible sound for tests |
| Sliders **and** nodes | accessibility and precision, same state |
