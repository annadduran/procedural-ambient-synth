package com.ambientsynth.domain

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals

class MixStateTest {

    @Test
    fun reduceReturnsNewStateAndLeavesOldOneUntouched() {
        val before = MixState()
        val after = reduce(before, MixAction.SetLayerVolume(Layer.Wind, 0.9f))

        assertEquals(MixState(), before)
        assertEquals(0.9f, after.volumeOf(Layer.Wind))
        assertNotEquals(before, after)
    }

    @Test
    fun volumesAreClampedToUnitRange() {
        val loud = reduce(MixState(), MixAction.SetLayerVolume(Layer.Pink, 7.5f))
        val quiet = reduce(loud, MixAction.SetMasterVolume(-3f))

        assertEquals(1f, loud.volumeOf(Layer.Pink))
        assertEquals(0f, quiet.master)
    }

    @Test
    fun nanAndInfinityAreIgnored() {
        val base = MixState()
        for (bad in listOf(Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY)) {
            assertEquals(base, reduce(base, MixAction.SetMasterVolume(bad)))
            assertEquals(base, reduce(base, MixAction.SetLayerVolume(Layer.Tickles, bad)))
        }
    }

    @Test
    fun setPlayingTogglesPlayback() {
        val playing = reduce(MixState(), MixAction.SetPlaying(true))
        assertEquals(true, playing.playing)
        assertEquals(false, reduce(playing, MixAction.SetPlaying(false)).playing)
    }

    @Test
    fun layerIndexesMatchTheRustEngine() {
        assertEquals(0, Layer.Tickles.index)
        assertEquals(1, Layer.Wind.index)
        assertEquals(2, Layer.Brown.index)
        assertEquals(3, Layer.Pink.index)
        assertEquals(4, Layer.Thunder.index)
    }
}
