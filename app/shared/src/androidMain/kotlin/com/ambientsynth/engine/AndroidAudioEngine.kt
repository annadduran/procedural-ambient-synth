package com.ambientsynth.engine

import android.content.Context
import com.ambientsynth.domain.Layer

/**
 * Holds the application context so the shared `createAudioEngine()` can reach
 * it. `MainActivity` sets it before the UI starts.
 */
object AndroidAppContext {
    @Volatile
    var context: Context? = null
}

internal class AndroidAudioEngine(private val handle: Long) : AudioEngine {
    @Volatile
    private var closed = false

    override val isAvailable: Boolean get() = !closed
    override val statusMessage: String get() = if (closed) "Audio engine stopped" else "Audio engine running"

    override fun underrunCount(): Long =
        if (closed) 0L else NativeEngine.nativeGetUnderruns(handle).coerceAtLeast(0L)

    override fun setPlaying(playing: Boolean) =
        ifOpen { NativeEngine.nativeSetPlaying(handle, if (playing) 1 else 0) }

    override fun setLayerVolume(layer: Layer, volume: Float) =
        ifOpen { NativeEngine.nativeSetLayerVolume(handle, layer.index, volume) }

    override fun setMasterVolume(volume: Float) =
        ifOpen { NativeEngine.nativeSetMasterVolume(handle, volume) }

    @Synchronized
    override fun close() {
        if (closed) return
        closed = true
        NativeEngine.nativeDestroy(handle)
    }

    private inline fun ifOpen(call: () -> Int) {
        if (closed) return
        val status = call()
        if (status != 0) android.util.Log.w("AmbientSynth", "audio engine call failed with status $status")
    }
}

actual fun createAudioEngine(): AudioEngine {
    val context = AndroidAppContext.context
        ?: return SilentAudioEngine("application context not set")
    return try {
        NativeEngine.nativeInit(context.applicationContext)
        val handle = NativeEngine.nativeCreate()
        if (handle == 0L) {
            SilentAudioEngine("could not open an audio output device")
        } else {
            AndroidAudioEngine(handle)
        }
    } catch (error: UnsatisfiedLinkError) {
        SilentAudioEngine("native library not found (${error.message})")
    }
}
