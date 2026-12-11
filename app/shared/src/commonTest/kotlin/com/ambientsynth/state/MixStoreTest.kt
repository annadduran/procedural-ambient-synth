package com.ambientsynth.state

import com.ambientsynth.domain.Layer
import com.ambientsynth.domain.MixAction
import com.ambientsynth.engine.AudioEngine
import com.ambientsynth.domain.sanitizeVolume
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
    override fun underrunCount() = 0L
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

    private class FakeStorage(var text: String? = null) : SettingsStorage {
        override fun load(): String? = text
        override fun save(text: String) { this.text = text }
    }

    @Test
    fun settingsAreSavedOnCloseAndRestoredOnTheNextLaunch() {
        val storage = FakeStorage()
        val first = MixStore(FakeAudioEngine(), CoroutineScope(Dispatchers.Unconfined), storage)
        first.dispatchMix(MixAction.MoveNode(Layer.Wind, 0.2f, 0.1f))
        first.dispatchMix(MixAction.SetMasterVolume(0.4f))
        val savedVolume = first.mix.value.volumeOf(Layer.Wind)
        first.close()

        val secondEngine = FakeAudioEngine()
        val second = MixStore(secondEngine, CoroutineScope(Dispatchers.Unconfined), storage)

        assertEquals(0.4f, second.mix.value.master)
        assertEquals(sanitizeVolume(savedVolume), second.mix.value.volumeOf(Layer.Wind))
        // The restored volume also reaches the engine at startup.
        assertTrue(secondEngine.calls.any { it.startsWith("Wind=") })
    }

    @Test
    fun playbackIsNeverRestored() {
        val storage = FakeStorage()
        val first = MixStore(FakeAudioEngine(), CoroutineScope(Dispatchers.Unconfined), storage)
        first.dispatchMix(MixAction.SetPlaying(true))
        first.close()

        val second = MixStore(FakeAudioEngine(), CoroutineScope(Dispatchers.Unconfined), storage)
        assertEquals(false, second.mix.value.playing)
    }
}
