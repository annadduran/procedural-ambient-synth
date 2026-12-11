package com.ambientsynth.domain

/**
 * Pure (de)serialization of the user's mix settings to a tiny text format:
 *
 * ```
 * master=0.7
 * node.Tickles=0.12,-0.40
 * ```
 *
 * Playback state is never stored: the app always starts paused.
 * Decoding is defensive: unknown or malformed lines are ignored, and every
 * value goes through the normal [reduce] so it is validated like user input.
 */
fun encodeSettings(state: MixState): String = buildString {
    appendLine("master=${state.master}")
    for (layer in Layer.entries) {
        val node = state.nodeOf(layer)
        appendLine("node.${layer.name}=${node.x},${node.y}")
    }
}

fun decodeSettings(text: String?): MixState {
    var state = MixState()
    if (text.isNullOrBlank()) return state

    for (rawLine in text.lineSequence()) {
        val line = rawLine.trim()
        val separator = line.indexOf('=')
        if (separator <= 0) continue
        val key = line.substring(0, separator)
        val value = line.substring(separator + 1)

        when {
            key == "master" ->
                value.toFloatOrNull()?.let { state = reduce(state, MixAction.SetMasterVolume(it)) }

            key.startsWith("node.") -> {
                val layer = Layer.entries.firstOrNull { it.name == key.removePrefix("node.") }
                val parts = value.split(',')
                val x = parts.getOrNull(0)?.toFloatOrNull()
                val y = parts.getOrNull(1)?.toFloatOrNull()
                if (layer != null && parts.size == 2 && x != null && y != null) {
                    state = reduce(state, MixAction.MoveNode(layer, x, y))
                }
            }
        }
    }
    return state
}
