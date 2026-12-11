package com.ambientsynth.domain

/**
 * A sound layer of the ambient mix. [index] must match the layer index
 * understood by the Rust engine (see `audio_engine/src/commands.rs`).
 */
enum class Layer(val index: Int, val label: String) {
    Tickles(0, "Tickles"),
    Wind(1, "Wind"),
    Brown(2, "Brown noise"),
    Pink(3, "Pink noise"),
    Thunder(4, "Thunder"),
}

/**
 * Immutable snapshot of the whole mix. It is never modified in place:
 * every user action produces a new [MixState] through [reduce].
 *
 * [nodes] holds the position of each sound node on the canvas, and [volumes]
 * the matching gain; the reducer keeps both in sync.
 */
data class MixState(
    val volumes: Map<Layer, Float> = DEFAULT_VOLUMES,
    val nodes: Map<Layer, NodePosition> = defaultNodes(DEFAULT_VOLUMES),
    val master: Float = DEFAULT_MASTER,
    val playing: Boolean = false,
) {
    fun volumeOf(layer: Layer): Float = volumes[layer] ?: 0f

    fun nodeOf(layer: Layer): NodePosition = nodes[layer] ?: NodePosition(0f, 0f)

    companion object {
        val DEFAULT_VOLUMES: Map<Layer, Float> = mapOf(
            Layer.Tickles to 0.5f,
            Layer.Wind to 0.3f,
            Layer.Brown to 0.0f,
            Layer.Pink to 0.0f,
            Layer.Thunder to 0.0f,
        )
        const val DEFAULT_MASTER = 0.7f
    }
}

/** Everything the user can do to the mix. */
sealed interface MixAction {
    data class SetLayerVolume(val layer: Layer, val volume: Float) : MixAction

    /** Drags a node to a new position (normalized unit-disk coordinates). */
    data class MoveNode(val layer: Layer, val x: Float, val y: Float) : MixAction
    data class SetMasterVolume(val volume: Float) : MixAction
    data class SetPlaying(val playing: Boolean) : MixAction
}

/** Accepts only finite values and clamps them to `0.0..1.0`; NaN/Infinity are rejected. */
fun sanitizeVolume(value: Float): Float? =
    if (value.isNaN() || value.isInfinite()) null else value.coerceIn(0f, 1f)

/**
 * Pure reducer: `(old state, action) -> new state`.
 * It has no side effects, and invalid values leave the state unchanged.
 */
fun reduce(state: MixState, action: MixAction): MixState = when (action) {
    is MixAction.SetLayerVolume ->
        sanitizeVolume(action.volume)?.let { v ->
            state.copy(
                volumes = state.volumes + (action.layer to v),
                nodes = state.nodes + (action.layer to nodeWithVolume(state.nodeOf(action.layer), action.layer, v)),
            )
        } ?: state

    is MixAction.MoveNode ->
        if (!action.x.isFinite() || !action.y.isFinite()) {
            state
        } else {
            val position = clampToUnitDisk(NodePosition(action.x, action.y))
            state.copy(
                nodes = state.nodes + (action.layer to position),
                volumes = state.volumes + (action.layer to distanceToVolume(position.distance)),
            )
        }

    is MixAction.SetMasterVolume ->
        sanitizeVolume(action.volume)?.let { v -> state.copy(master = v) } ?: state

    is MixAction.SetPlaying -> state.copy(playing = action.playing)
}
