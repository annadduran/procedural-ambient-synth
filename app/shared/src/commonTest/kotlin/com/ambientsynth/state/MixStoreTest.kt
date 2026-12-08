package com.ambientsynth.state

import com.ambientsynth.domain.Layer
import com.ambientsynth.domain.MixAction
import com.ambientsynth.engine.AudioEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Records every call so tests can check what reached the "native" engine. */
private class FakeAudioEngine : AudioEngine {
    val calls = mutableListOf<String>()
    var closed = false
    override val isAvailable = true
    override val statusMessage = "fake"
    override fun setPlaying(playing: Boolean) { calls += "playing=$playing" }
    override fun setLayerVolume(layer: Layer, volume: Float) { calls += "${layer.name}=$volume" }
    override fun setMasterVolume(volume: Float) { calls += "master=$volume" }
    override fun close() { closed = true }
}

class MixStoreTest {

    private fun newStore(engine: FakeAudioEngine) =
        MixStore(engine, CoroutineScope(Dispatchers.Unconfined))

    @Test
    fun initialStateIsPushedToTheEngine() {
        val engine = FakeAudioEngine()
        newStore(engine)

        assertTrue("master=0.7" in engine.calls)
        assertTrue("Tickles=0.5" in engine.calls)
        assertTrue("playing=false" in engine.calls)
    }

    @Test
    fun onlyChangedValuesAreSentToTheEngine() {
        val engine = FakeAudioEngine()
        val store = newStore(engine)
        engine.calls.clear()

        store.dispatchMix(MixAction.SetLayerVolume(Layer.Wind, 0.8f))

        assertEquals(listOf("Wind=0.8"), engine.calls)
    }

    @Test
    fun invalidVolumeNeverReachesTheEngine() {
        val engine = FakeAudioEngine()
        val store = newStore(engine)
        engine.calls.clear()

        store.dispatchMix(MixAction.SetMasterVolume(Float.NaN))

        assertTrue(engine.calls.isEmpty())
    }

    @Test
    fun playingIsForwardedAndStateFlowUpdates() {
        val engine = FakeAudioEngine()
        val store = newStore(engine)

        store.dispatchMix(MixAction.SetPlaying(true))

        assertTrue("playing=true" in engine.calls)
        assertTrue(store.mix.value.playing)
    }

    @Test
    fun closeReleasesTheEngine() {
        val engine = FakeAudioEngine()
        newStore(engine).close()
        assertTrue(engine.closed)
    }
}
