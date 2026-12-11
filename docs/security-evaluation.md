# Security evaluation

This document analyses the security of Procedural Ambient Synth, with a focus
on **memory safety and memory usage**, and records the evidence gathered with
real tools. Every number below was measured on this project; the commands to
reproduce them are in section 10.

## 1. Scope and threat model

| Item | Description |
|---|---|
| Kind of app | Local desktop (macOS) and Android app. **Fully offline**, no accounts, no network code |
| Assets | The user's device (stability), their hearing (loudness), a small settings file |
| Trust boundary | The **Kotlin ⇄ Rust native interface** (JNA on desktop, JNI on Android) |
| Other inputs | The saved settings file; third-party dependencies |
| Out of scope | Hardware/OS vulnerabilities, code signing and store distribution |

The relevant risks are therefore: memory-safety bugs in native code, a
malformed or hostile call across the native boundary, a crash or glitch in
real-time audio, resource leaks over time, bad data in the settings file and
vulnerable dependencies.

## 2. Summary of results

| Area | Result | Evidence |
|---|---|---|
| Memory safety of the engine | **One** `unsafe` block in the whole crate (Android-only), compiler-enforced ban elsewhere | §3 |
| Undefined behaviour / data races | **None found** by Miri on 17 tests, including the 5-thread engine path | §3.3 |
| Native boundary | 160 000 hostile concurrent calls all rejected safely; no pointers cross the boundary | §4 |
| Memory growth | **No leak**: 8 MB → 7 MB over 10 minutes | §5 |
| Real-time audio | **0 underruns** in 10 min (≈ 28.8 M samples) | §5 |
| Vulnerable dependencies | **0 vulnerabilities** in 92 crates (`cargo audit`) | §7 |
| Permissions (Android) | **None requested** (no Internet, microphone or storage) | §8 |
| Lints | Clippy clean with `-D warnings` | §10 |

## 3. Memory safety of the Rust engine

### 3.1 Safe by construction

Rust's ownership and borrowing rules remove whole classes of bugs (use after
free, double free, buffer overflows, data races) from safe code. The engine is
written almost entirely in safe Rust:

- Fixed-size arrays and slices are used for audio (no manual pointer maths).
- Generators are plain `Copy` values passed by value (`step(self) -> (Self, f32)`).
- Shared state between threads is limited to bounded channels, wait-free ring
  buffers and atomic counters.

### 3.2 `unsafe` is banned except at the native boundary

`lib.rs` contains `#![deny(unsafe_code)]`. Only the two interface modules opt
back in:

| Module | `unsafe` usage |
|---|---|
| `ffi.rs` (desktop C API) | **Zero `unsafe` blocks.** It only needs the `#[unsafe(no_mangle)]` export attribute |
| `android.rs` (Android JNI glue, compiled only on Android) | **One** `unsafe` block, with a `SAFETY:` comment, that registers the `JavaVM` and app `Context` with `ndk-context` |
| Everything else (`dsp`, `mixer`, `parallel`, `audio_stream`, `commands`) | **Cannot contain `unsafe`**: the compiler rejects it |

**Experiment:** an `unsafe` block was temporarily added to `dsp/filter.rs` and
the build failed with `error: usage of an unsafe block … #![deny(unsafe_code)]`.
The file was then restored.

### 3.3 Miri (undefined-behaviour detector)

[Miri](https://github.com/rust-lang/miri) interprets Rust and reports
out-of-bounds access, use after free, uninitialised memory, invalid alignment
and data races.

| Run | Tests | Result |
|---|---|---|
| `commands`, `ffi`, `envelope`, `filter`, `waveform`, noise seeding | 15 | **pass** |
| `waveform::sine_is_deterministic`, `mixer::parallel_synthesis_is_bit_identical_to_sequential` (5 worker threads + ring buffers + atomics), `waveform::sine_stays_in_range` | 3 | **pass** with `-Zmiri-no-extra-rounding-error` |

**No undefined behaviour, no data race and no leak was reported.**

Two details, stated honestly:

- Miri deliberately perturbs the result of functions such as `sin` to catch code
  that relies on exact floating-point results. Two exact-equality tests failed
  in the first run for that reason only (`0.49999994` vs `0.5`, no memory
  error). They pass when that perturbation is disabled.
- The long, sample-heavy tests (hundreds of thousands of samples) and anything
  that opens the real sound card cannot run in Miri, which is about 100× slower
  and cannot execute OS audio calls. Those paths are covered by the normal test
  suite and the soak test instead.

## 4. The native boundary (FFI / JNI)

This is where a Kotlin/Java bug could otherwise corrupt Rust memory, so it is
the most hardened part.

| Risk | Mitigation |
|---|---|
| Null / dangling pointer, use after free, double free | **No pointers cross the boundary.** Kotlin holds an opaque `u64` handle that is looked up in a registry. A destroyed or invented handle simply is not found and returns `-1`. Handles are never reused, so a stale handle cannot reach a new engine |
| Invalid arguments | Layer index range-checked; volumes must be finite (NaN/∞ rejected) and are clamped to `0..=1`; the reducer ignores bad values again as defence in depth |
| A Rust panic unwinding into the JVM (undefined behaviour) | Every exported function runs inside `catch_unwind` and returns status `-4` on panic |
| Unsynchronised access | The registry is protected by a mutex that is **never** touched by the audio thread; a poisoned lock is recovered rather than propagated |
| Flooding the engine | The command queue is bounded (256). When full the command is dropped and `-3` returned; the UI can never block audio or grow memory |
| Inconsistent shutdown | `Drop` signals shutdown, joins threads and stops the stream before the workers |

**Test:** `concurrent_hostile_calls_are_all_rejected_safely` spawns 8 threads,
each making 20 000 rounds of calls to every exported function with handle `0`,
`u64::MAX`, random handles, out-of-range layers and NaN / ∞ / huge volumes.
All 160 000 rounds were rejected with an error status; no panic, crash or
deadlock occurred. A second test (real audio device) checks create → use →
destroy → **double destroy → use after destroy**, and all of the latter are
harmless.

## 5. Memory discipline in real time, leaks and stability

### 5.1 Design rules for the audio callback

The callback runs in a real-time context where blocking or allocating can cause
audible glitches. By design and by code inspection it:

- takes **no locks** (the only `Mutex` in the crate is in `ffi.rs`);
- performs **no allocation** (`Mixer::next_sample` contains no `Vec`, `Box`,
  `String` or `format!`; the five layer sources are allocated once at start-up);
- reads commands with a non-blocking `try_recv` on a bounded channel;
- reads samples from pre-allocated wait-free ring buffers (`rtrb`);
- if a worker is ever late, reads **silence** and increments an atomic counter
  rather than waiting.

### 5.2 Soak test (10 minutes, five layers, real sound card)

`scripts/soak-test.sh 600` runs the live engine and samples its memory and CPU
every 30 seconds while a volume is changed once per second.

| Metric | Result |
|---|---|
| Duration | 600 s (≈ 28.8 million samples at 48 kHz) |
| **Underruns** | **0** (counter printed every 30 s, always 0) |
| **Resident memory** | **8 MB at the start, 7 MB at the end**: no growth |
| CPU | 2.1 % – 7.2 % of one core, about 4 % on average (as reported by `ps`) |

Memory never grew, so there are no leaks in the engine, the channels or the
ring buffers over this period.

The offline benchmark (`bench_synthesis`) shows that the pure synthesis of five
layers runs about 178× faster than real time (≈ 0.56 % of one core). The higher
live figure includes the five worker threads waking every millisecond and the
operating-system audio stack.

## 6. Concurrency safety

| Mechanism | Why it is safe |
|---|---|
| One worker thread per layer, one SPSC ring buffer each | Single producer and single consumer per buffer: no shared mutable state, wait-free |
| Commands as immutable `Copy` values over a bounded channel | No shared memory with the UI |
| Underrun counter | `AtomicU64` with relaxed ordering (a statistic, not a synchronisation point) |
| Generators are pure and deterministic | Test proves the **parallel output is bit-identical to the sequential output** |
| Miri | Ran the threaded path under its data-race detector: no reports |

On the Kotlin side the state is immutable and flows through `StateFlow`, so
there is no shared mutable state between UI and logic either.

## 7. Dependencies (supply chain)

`cargo audit` scanned `Cargo.lock` (92 crates) against 1 630 RustSec advisories:

- **0 vulnerabilities.**
- It initially warned that `serde_core` and `serde_derive` 1.0.229 were
  *yanked*. They were updated to 1.0.230 and the audit is now clean.

The direct dependencies are deliberately few: `cpal` (audio output),
`crossbeam-channel`, `rtrb`, and on Android only `jni` and `ndk-context`.
`Cargo.lock` is committed so builds are reproducible. The Kotlin side uses
Compose, `kotlinx-coroutines` and JNA, all resolved from Maven Central or
Google through Gradle with the wrapper checksum pinned.

## 8. Privacy and platform hardening

| Aspect | Status |
|---|---|
| Network | No network code in either layer; the Android APK requests **no permissions** (verified with `aapt2 dump permissions`) |
| Personal data | None collected. Only volumes and node positions are stored |
| Settings storage | Desktop: a text file in the user's home folder. Android: app-private `SharedPreferences` |
| Android backup | `allowBackup` was set to `false` |
| Settings parsing | Defensive: unknown or malformed lines are ignored and every value is validated through the same reducer as user input (unit-tested with NaN, infinity and out-of-range values) |
| Hearing safety | Volume is clamped to `0..1`, summing layers goes through a `tanh` soft limiter so output can never exceed full scale, and playback fades in over ≈ 20 ms |

## 9. Residual risks and limitations

These are real and are listed so nobody has to guess:

1. **Native library loading (desktop).** JNA loads `libaudio_engine` from the
   app's resources folder (or `jna.library.path`). An attacker who can write to
   that folder could substitute a malicious library. The installer is **not code
   signed or notarised** in this project.
2. **Android `unsafe`.** The single `unsafe` block depends on the JVM handing
   over valid references. It is small, documented and runs once.
3. **Miri coverage.** Miri could not run the sample-heavy tests or code that
   talks to the real audio hardware, so those rely on tests and the soak test.
4. **Duration and platforms of the soak test.** 10 minutes on macOS. A longer
   run (30+ minutes) and a long run on a real Android device were not done.
   Android was exercised on an emulator only.
5. **No fuzzing.** Hostile inputs are covered by targeted and randomised unit
   tests, not by a coverage-guided fuzzer.
6. **Worker failure mode.** If a worker thread were to panic, that layer would
   fall silent and the underrun counter would rise instead of crashing the app;
   there is currently no automatic restart.
7. **Release hardening.** The Android release build has code shrinking disabled.
8. **Polling workers.** Workers sleep 1 ms when their buffer is full, which
   costs a few percent of one core; a condition-variable wake-up would be
   cheaper but adds synchronisation near the audio path.

## 10. How to reproduce

```bash
# Lints and tests
cd audio_engine
cargo clippy --all-targets -- -D warnings
cargo test                         # 32 tests (+1 that needs a sound card: -- --ignored)

# Dependency vulnerabilities
cargo install cargo-audit --locked
cargo audit

# Undefined behaviour and data races (nightly toolchain)
rustup toolchain install nightly --profile minimal --component miri
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test -- \
  commands:: ffi:: dsp::envelope dsp::filter dsp::waveform \
  dsp::noise::tests::zero_seed dsp::noise::tests::different_seeds
MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-no-extra-rounding-error" \
  cargo +nightly miri test -- dsp::waveform parallel_synthesis_is_bit_identical

# Performance and stability
cargo run --release --example bench_synthesis
../scripts/soak-test.sh 600        # memory, CPU and underruns for 10 minutes

# Kotlin tests
cd ../app && ./gradlew :shared:jvmTest      # 34 tests
```

## 11. Conclusion

The engine's memory safety rests on three layers: the language (safe Rust), a
compiler-enforced ban on `unsafe` outside the native interface, and a boundary
that exposes handles instead of pointers and validates and isolates every call.
That claim is backed by Miri (no undefined behaviour or data races), 160 000
hostile concurrent calls, a clean dependency audit, and a 10-minute run with
**zero underruns and no memory growth**. The remaining risks (§9) are mainly
about distribution (unsigned installer, native-library loading) and about the
limited duration and platforms of the long-running tests.
