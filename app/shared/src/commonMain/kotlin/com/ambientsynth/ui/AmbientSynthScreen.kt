package com.ambientsynth.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeContentPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import com.ambientsynth.domain.Layer
import com.ambientsynth.domain.MixAction
import com.ambientsynth.domain.MixState
import com.ambientsynth.domain.NodePosition
import com.ambientsynth.domain.PomodoroAction
import com.ambientsynth.domain.PomodoroState
import com.ambientsynth.domain.formatClock
import com.ambientsynth.getPlatform
import com.ambientsynth.state.MixStore
import kotlin.math.roundToInt

@Composable
fun AmbientSynthScreen(store: MixStore) {
    val mix by store.mix.collectAsState()
    val pomodoro by store.pomodoro.collectAsState()
    val platformName = remember { getPlatform().name }
    var underruns by remember { mutableStateOf(0L) }
    LaunchedEffect(store) {
        while (true) {
            underruns = store.underruns()
            delay(1_000)
        }
    }

    Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Column(
            modifier = Modifier
                .safeContentPadding()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Header(platformName = platformName, engineStatus = store.engineStatus, underruns = underruns)
            PlaybackCard(
                mix = mix,
                onTogglePlaying = { store.dispatchMix(MixAction.SetPlaying(!mix.playing)) },
                onMasterChange = { store.dispatchMix(MixAction.SetMasterVolume(it)) },
            )
            NodesCard(
                mix = mix,
                onMove = { layer, x, y -> store.dispatchMix(MixAction.MoveNode(layer, x, y)) },
            )
            LayersCard(
                mix = mix,
                onVolumeChange = { layer, volume ->
                    store.dispatchMix(MixAction.SetLayerVolume(layer, volume))
                },
            )
            PomodoroCard(
                state = pomodoro,
                onAction = { store.dispatchPomodoro(it) },
            )
        }
    }
}

@Composable
private fun Header(platformName: String, engineStatus: String, underruns: Long) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text("Procedural Ambient Synth", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Every sound is computed live, with no audio files.",
            style = MaterialTheme.typography.bodyMedium,
        )
        Text("Platform: $platformName", style = MaterialTheme.typography.labelMedium)
        Text(engineStatus, style = MaterialTheme.typography.labelMedium)
        Text(
            "Audio underruns: $underruns (0 = synthesis threads keep up)",
            style = MaterialTheme.typography.labelMedium,
        )
    }
}

@Composable
private fun PlaybackCard(
    mix: MixState,
    onTogglePlaying: () -> Unit,
    onMasterChange: (Float) -> Unit,
) {
    SectionCard(title = "Playback") {
        Button(onClick = onTogglePlaying, modifier = Modifier.fillMaxWidth()) {
            Text(if (mix.playing) "Stop" else "Play")
        }
        VolumeSlider(label = "Master", value = mix.master, onValueChange = onMasterChange)
    }
}

private val NODE_COLORS = mapOf(
    Layer.Tickles to Color(0xFF4FC3F7),
    Layer.Wind to Color(0xFF81C784),
    Layer.Brown to Color(0xFFA1887F),
    Layer.Pink to Color(0xFFF48FB1),
    Layer.Thunder to Color(0xFFFFD54F),
)

/**
 * Canvas of floating sound nodes. Dragging a node toward the center (the
 * "center of attention") makes that sound louder; dragging it outward fades it.
 */
@Composable
private fun NodesCard(mix: MixState, onMove: (Layer, Float, Float) -> Unit) {
    val ringColor = MaterialTheme.colorScheme.outlineVariant
    val centerColor = MaterialTheme.colorScheme.primary
    val latestOnMove by rememberUpdatedState(onMove)

    SectionCard(title = "Sound nodes") {
        Text(
            "Drag a node toward the center to make it louder.",
            style = MaterialTheme.typography.labelMedium,
        )
        BoxWithConstraints(modifier = Modifier.fillMaxWidth().aspectRatio(1f)) {
            val density = LocalDensity.current
            val nodeSize = 64.dp
            val sizePx = with(density) { maxWidth.toPx() }
            val nodeRadiusPx = with(density) { (nodeSize / 2).toPx() }
            val travelPx = sizePx / 2 - nodeRadiusPx

            Canvas(modifier = Modifier.fillMaxSize()) {
                val center = Offset(size.width / 2, size.height / 2)
                for (fraction in listOf(1f / 3f, 2f / 3f, 1f)) {
                    drawCircle(
                        color = ringColor,
                        radius = travelPx * fraction,
                        center = center,
                        style = Stroke(width = 2.dp.toPx()),
                    )
                }
                drawCircle(color = centerColor, radius = 6.dp.toPx(), center = center)
            }

            Layer.entries.forEach { layer ->
                val node = mix.nodeOf(layer)
                val latestNode by rememberUpdatedState(node)
                val volume = mix.volumeOf(layer)
                val color = NODE_COLORS.getValue(layer)
                Box(
                    modifier = Modifier
                        .offset {
                            IntOffset(
                                (sizePx / 2 + node.x * travelPx - nodeRadiusPx).roundToInt(),
                                (sizePx / 2 + node.y * travelPx - nodeRadiusPx).roundToInt(),
                            )
                        }
                        .size(nodeSize)
                        .clip(CircleShape)
                        .background(color.copy(alpha = 0.35f + 0.65f * volume))
                        .pointerInput(layer) {
                            detectDragGestures { change, dragAmount ->
                                change.consume()
                                val current: NodePosition = latestNode
                                latestOnMove(
                                    layer,
                                    current.x + dragAmount.x / travelPx,
                                    current.y + dragAmount.y / travelPx,
                                )
                            }
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        layer.label.substringBefore(' '),
                        fontSize = 11.sp,
                        color = Color.Black,
                    )
                }
            }
        }
    }
}

@Composable
private fun LayersCard(mix: MixState, onVolumeChange: (Layer, Float) -> Unit) {
    SectionCard(title = "Sound layers") {
        Layer.entries.forEach { layer ->
            VolumeSlider(
                label = layer.label,
                value = mix.volumeOf(layer),
                onValueChange = { onVolumeChange(layer, it) },
            )
        }
    }
}

@Composable
private fun PomodoroCard(state: PomodoroState, onAction: (PomodoroAction) -> Unit) {
    SectionCard(title = "Focus timer (Pomodoro)") {
        Text(state.phase.label, style = MaterialTheme.typography.titleMedium)
        Text(formatClock(state.remainingSeconds), style = MaterialTheme.typography.displayMedium)
        LinearProgressIndicator(progress = { state.progress }, modifier = Modifier.fillMaxWidth())
        Text(
            "Completed focus sessions: ${state.completedFocusSessions}",
            style = MaterialTheme.typography.labelMedium,
        )
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (state.running) {
                Button(onClick = { onAction(PomodoroAction.Pause) }) { Text("Pause") }
            } else {
                Button(onClick = { onAction(PomodoroAction.Start) }) { Text("Start") }
            }
            OutlinedButton(onClick = { onAction(PomodoroAction.SkipPhase) }) { Text("Skip") }
            OutlinedButton(onClick = { onAction(PomodoroAction.Reset) }) { Text("Reset") }
        }
    }
}

@Composable
private fun SectionCard(title: String, content: @Composable () -> Unit) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleLarge)
            content()
        }
    }
}

@Composable
private fun VolumeSlider(label: String, value: Float, onValueChange: (Float) -> Unit) {
    Column {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(label, style = MaterialTheme.typography.bodyLarge)
            Text("${(value * 100).roundToInt()}%", style = MaterialTheme.typography.bodyLarge)
        }
        Slider(value = value, onValueChange = onValueChange, valueRange = 0f..1f)
    }
}
