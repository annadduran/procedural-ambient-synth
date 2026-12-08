package com.ambientsynth.engine

/**
 * TODO(android): load `libaudio_engine.so` (built with cargo-ndk) and bind it.
 * Until the native library is wired in, the app runs with a silent engine so
 * that the shared UI and state logic can already be tested on Android.
 */
actual fun createAudioEngine(): AudioEngine =
    SilentAudioEngine("native Android engine not wired yet")
