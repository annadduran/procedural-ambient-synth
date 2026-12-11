package com.ambientsynth.engine

import com.ambientsynth.domain.Layer
import com.sun.jna.Library
import com.sun.jna.Native

/**
 * C API exported by the Rust library (`audio_engine/src/ffi.rs`).
 * The engine is addressed by an opaque `u64` handle: no pointers cross the boundary.
 */
internal interface NativeEngine : Library {
    fun engine_create(): Long
    fun engine_destroy(handle: Long): Int
    fun engine_set_playing(handle: Long, playing: Int): Int
    fun engine_set_layer_volume(handle: Long, layer: Int, volume: Float): Int
    fun engine_set_master_volume(handle: Long, volume: Float): Int
    fun engine_get_underruns(handle: Long): Long
}

internal class JnaAudioEngine(
    private val native: NativeEngine,
    private val handle: Long,
) : AudioEngine {
    @Volatile
    private var closed = false

    override val isAvailable: Boolean get() = !closed
    override val statusMessage: String get() = if (closed) "Audio engine stopped" else "Audio engine running"

    override fun underrunCount(): Long = if (closed) 0L else native.engine_get_underruns(handle).coerceAtLeast(0L)

    override fun setPlaying(playing: Boolean) = ifOpen { native.engine_set_playing(handle, if (playing) 1 else 0) }

    override fun setLayerVolume(layer: Layer, volume: Float) =
        ifOpen { native.engine_set_layer_volume(handle, layer.index, volume) }

    override fun setMasterVolume(volume: Float) = ifOpen { native.engine_set_master_volume(handle, volume) }

    @Synchronized
    override fun close() {
        if (closed) return
        closed = true
        native.engine_destroy(handle)
    }

    private inline fun ifOpen(call: () -> Int) {
        if (closed) return
        val status = call()
        if (status != 0) System.err.println("audio engine call failed with status $status")
    }
}

/**
 * The desktop packager (and `./gradlew run`) exposes the folder that holds the
 * bundled Rust library as `compose.application.resources.dir`. Put it first
 * on JNA's search path.
 */
private fun addBundledLibraryToJnaPath() {
    val bundled = System.getProperty("compose.application.resources.dir") ?: return
    val existing = System.getProperty("jna.library.path")
    System.setProperty(
        "jna.library.path",
        listOfNotNull(bundled, existing).joinToString(java.io.File.pathSeparator),
    )
}

actual fun createAudioEngine(): AudioEngine = try {
    addBundledLibraryToJnaPath()
    val native = Native.load("audio_engine", NativeEngine::class.java)
    val handle = native.engine_create()
    if (handle == 0L) {
        SilentAudioEngine("could not open an audio output device")
    } else {
        JnaAudioEngine(native, handle)
    }
} catch (error: Throwable) {
    SilentAudioEngine("native library not found (${error.message?.lineSequence()?.firstOrNull()})")
}
