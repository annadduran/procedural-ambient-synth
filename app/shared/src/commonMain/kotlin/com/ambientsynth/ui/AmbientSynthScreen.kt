package com.ambientsynth.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.ambientsynth.domain.Layer
import com.ambientsynth.domain.MixAction
import com.ambientsynth.domain.MixState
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

    Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Column(
            modifier = Modifier
                .safeContentPadding()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Header(platformName = platformName, engineStatus = store.engineStatus)
            PlaybackCard(
                mix = mix,
                onTogglePlaying = { store.dispatchMix(MixAction.SetPlaying(!mix.playing)) },
                onMasterChange = { store.dispatchMix(MixAction.SetMasterVolume(it)) },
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
private fun Header(platformName: String, engineStatus: String) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text("Procedural Ambient Synth", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Every sound is computed live, with no audio files.",
            style = MaterialTheme.typography.bodyMedium,
        )
        Text("Platform: $platformName", style = MaterialTheme.typography.labelMedium)
        Text(engineStatus, style = MaterialTheme.typography.labelMedium)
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
