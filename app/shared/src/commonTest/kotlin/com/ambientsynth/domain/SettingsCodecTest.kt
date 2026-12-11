package com.ambientsynth.domain

import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class SettingsCodecTest {

    @Test
    fun roundTripPreservesTheMix() {
        var state = MixState()
        state = reduce(state, MixAction.MoveNode(Layer.Wind, 0.25f, -0.5f))
        state = reduce(state, MixAction.SetMasterVolume(0.35f))
        state = reduce(state, MixAction.SetLayerVolume(Layer.Thunder, 0.8f))

        val restored = decodeSettings(encodeSettings(state))

        assertEquals(state.master, restored.master)
        for (layer in Layer.entries) {
            // Volumes travel through node positions, so allow float rounding noise.
            val difference = abs(state.volumeOf(layer) - restored.volumeOf(layer))
            assertTrue(difference < 1e-5f, "volume of $layer changed by $difference")
        }
    }

    @Test
    fun playbackIsNotPersisted() {
        val playing = reduce(MixState(), MixAction.SetPlaying(true))
        assertFalse(encodeSettings(playing).contains("playing"))
        assertFalse(decodeSettings(encodeSettings(playing)).playing)
    }

    @Test
    fun emptyOrNullInputGivesDefaults() {
        assertEquals(MixState(), decodeSettings(null))
        assertEquals(MixState(), decodeSettings(""))
        assertEquals(MixState(), decodeSettings("   \n  "))
    }

    @Test
    fun garbageLinesAreIgnoredInsteadOfCrashing() {
        val text = """
            master=banana
            node.Nope=1,2
            node.Wind=1
            node.Wind=a,b
            ===
            =5
            node.Tickles=NaN,0
        """.trimIndent()
        assertEquals(MixState(), decodeSettings(text))
    }

    @Test
    fun hostileValuesAreValidatedLikeUserInput() {
        val state = decodeSettings("master=999\nnode.Pink=50,50")
        assertEquals(1f, state.master)
        assertTrue(state.nodeOf(Layer.Pink).distance <= 1.0001f)
        assertTrue(state.volumeOf(Layer.Pink) < 1e-5f)
    }
}
