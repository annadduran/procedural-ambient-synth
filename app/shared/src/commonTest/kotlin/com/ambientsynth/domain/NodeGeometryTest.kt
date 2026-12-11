package com.ambientsynth.domain

import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class NodeGeometryTest {

    private fun assertNear(expected: Float, actual: Float, tolerance: Float = 1e-4f) =
        assertTrue(abs(expected - actual) <= tolerance, "expected $expected but was $actual")

    @Test
    fun centerIsLoudestAndRimIsSilent() {
        assertEquals(1f, distanceToVolume(0f))
        assertEquals(0f, distanceToVolume(1f))
        assertEquals(0f, distanceToVolume(5f)) // beyond the rim stays silent
    }

    @Test
    fun volumeIsMonotonicallyDecreasingWithDistance() {
        val samples = (0..10).map { distanceToVolume(it / 10f) }
        for (i in 1 until samples.size) assertTrue(samples[i] <= samples[i - 1])
    }

    @Test
    fun volumeToDistanceIsTheInverseOfDistanceToVolume() {
        for (i in 0..10) {
            val d = i / 10f
            assertNear(d, volumeToDistance(distanceToVolume(d)))
        }
    }

    @Test
    fun clampToUnitDiskProjectsOutsidePointsOntoTheRim() {
        val clamped = clampToUnitDisk(NodePosition(3f, 4f))
        assertNear(1f, clamped.distance)
        assertNear(0.6f, clamped.x)
        assertNear(0.8f, clamped.y)
        assertEquals(NodePosition(0.1f, 0.2f), clampToUnitDisk(NodePosition(0.1f, 0.2f)))
    }

    @Test
    fun movingANodeToTheCenterMaxesItsVolume() {
        val state = reduce(MixState(), MixAction.MoveNode(Layer.Wind, 0f, 0f))
        assertEquals(1f, state.volumeOf(Layer.Wind))
    }

    @Test
    fun movingANodeFarAwayMutesItAndKeepsItInsideTheDisk() {
        val state = reduce(MixState(), MixAction.MoveNode(Layer.Tickles, 10f, 0f))
        assertEquals(0f, state.volumeOf(Layer.Tickles))
        assertNear(1f, state.nodeOf(Layer.Tickles).distance)
    }

    @Test
    fun nonFiniteNodePositionsAreIgnored() {
        val base = MixState()
        assertEquals(base, reduce(base, MixAction.MoveNode(Layer.Pink, Float.NaN, 0f)))
        assertEquals(base, reduce(base, MixAction.MoveNode(Layer.Pink, 0f, Float.POSITIVE_INFINITY)))
    }

    @Test
    fun sliderAndNodeStayInSync() {
        val moved = reduce(MixState(), MixAction.MoveNode(Layer.Brown, 0.3f, 0.4f))
        val slid = reduce(moved, MixAction.SetLayerVolume(Layer.Brown, 0.25f))

        assertEquals(0.25f, slid.volumeOf(Layer.Brown))
        assertNear(volumeToDistance(0.25f), slid.nodeOf(Layer.Brown).distance)
        // The node keeps its direction when only the volume changes.
        val before = moved.nodeOf(Layer.Brown)
        val after = slid.nodeOf(Layer.Brown)
        assertNear(before.x / before.distance, after.x / after.distance)
        assertNear(before.y / before.distance, after.y / after.distance)
    }

    @Test
    fun defaultNodesMatchDefaultVolumes() {
        val state = MixState()
        for (layer in Layer.entries) {
            assertNear(distanceToVolume(state.nodeOf(layer).distance), state.volumeOf(layer))
        }
    }
}
