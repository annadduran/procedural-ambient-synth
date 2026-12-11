package com.ambientsynth.engine

import android.content.Context

/**
 * JNI declarations implemented by `audio_engine/src/android.rs`.
 * The symbol names there (`Java_com_ambientsynth_engine_NativeEngine_*`) must
 * match this package, class and method names exactly.
 */
internal object NativeEngine {
    init {
        System.loadLibrary("audio_engine")
    }

    /** Gives Rust the JavaVM and the application Context (needed by the audio backend). */
    @JvmStatic external fun nativeInit(context: Context)

    @JvmStatic external fun nativeCreate(): Long
    @JvmStatic external fun nativeDestroy(handle: Long): Int
    @JvmStatic external fun nativeSetPlaying(handle: Long, playing: Int): Int
    @JvmStatic external fun nativeSetLayerVolume(handle: Long, layer: Int, volume: Float): Int
    @JvmStatic external fun nativeSetMasterVolume(handle: Long, volume: Float): Int
    @JvmStatic external fun nativeGetUnderruns(handle: Long): Long
}
