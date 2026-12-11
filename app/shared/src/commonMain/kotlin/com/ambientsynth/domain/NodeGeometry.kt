package com.ambientsynth.domain

import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Position of a sound node on the focus canvas, normalized to the unit disk:
 * `(0, 0)` is the center of attention and distance `1` is the outer rim.
 */
data class NodePosition(val x: Float, val y: Float) {
    val distance: Float get() = sqrt(x * x + y * y)
}

/** Keeps a position inside the unit disk (projects it onto the rim if outside). */
fun clampToUnitDisk(position: NodePosition): NodePosition {
    val d = position.distance
    return if (d <= 1f) position else NodePosition(position.x / d, position.y / d)
}

/**
 * Mapping from node distance to gain: closer to the center is louder.
 * A squared curve matches how we perceive loudness better than a straight
 * line: `volume = (1 - distance)^2`.
 */
fun distanceToVolume(distance: Float): Float {
    val closeness = 1f - distance.coerceIn(0f, 1f)
    return closeness * closeness
}

/** Exact inverse of [distanceToVolume]. */
fun volumeToDistance(volume: Float): Float =
    1f - sqrt(volume.coerceIn(0f, 1f))

/** Point at [distance] from the center in the direction of [angle] (radians). */
fun nodeAt(angle: Float, distance: Float): NodePosition =
    NodePosition(distance * cos(angle), distance * sin(angle))

/** Each layer starts at its own angle so nodes do not overlap. */
fun defaultAngle(layer: Layer): Float =
    (layer.index * 2.0 * PI / Layer.entries.size - PI / 2).toFloat()

/** Moves a node to the distance that corresponds to [volume], keeping its direction. */
fun nodeWithVolume(current: NodePosition, layer: Layer, volume: Float): NodePosition {
    val angle = if (current.distance < 1e-4f) defaultAngle(layer) else atan2(current.y, current.x)
    return nodeAt(angle, volumeToDistance(volume))
}

/** Initial node positions for a set of volumes. */
fun defaultNodes(volumes: Map<Layer, Float>): Map<Layer, NodePosition> =
    Layer.entries.associateWith { layer ->
        nodeAt(defaultAngle(layer), volumeToDistance(volumes[layer] ?: 0f))
    }
