package com.ambientsynth.engine

import com.ambientsynth.domain.Layer

/**
 * Kotlin-side view of the Rust audio engine. All calls are non-blocking:
 * the Rust side only enqueues a command for its real-time audio thread.
 */
interface AudioEngine {
    /** `true` when the native engine is loaded and producing audio. */
    val isAvailable: Boolean

    /** Human readable status, shown in the UI. */
    val statusMessage: String

    /** Samples the audio thread was missing (0 = the synthesis threads always kept up). */
    fun underrunCount(): Long

    fun setPlaying(playing: Boolean)
    fun setLayerVolume(layer: Layer, volume: Float)
    fun setMasterVolume(volume: Float)

    /** Stops audio and releases the native engine. Safe to call more than once. */
    fun close()
}

/**
 * Fallback used when the native library cannot be loaded. The UI keeps
 * working (state, timer) and shows [reason] instead of crashing.
 */
class SilentAudioEngine(reason: String) : AudioEngine {
    override val isAvailable: Boolean = false
    override val statusMessage: String = "Audio engine unavailable: $reason"
    override fun underrunCount(): Long = 0L
    override fun setPlaying(playing: Boolean) = Unit
    override fun setLayerVolume(layer: Layer, volume: Float) = Unit
    override fun setMasterVolume(volume: Float) = Unit
    override fun close() = Unit
}

/** Creates the platform-specific engine (JNA on desktop, JNI/JNA on Android). */
expect fun createAudioEngine(): AudioEngine
