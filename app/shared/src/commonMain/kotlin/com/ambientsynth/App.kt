package com.ambientsynth

import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import com.ambientsynth.engine.createAudioEngine
import com.ambientsynth.state.MixStore
import com.ambientsynth.state.createSettingsStorage
import com.ambientsynth.ui.AmbientSynthScreen

@Composable
fun App() {
    val scope = rememberCoroutineScope()
    val store = remember { MixStore(engine = createAudioEngine(), scope = scope, storage = createSettingsStorage()) }
    DisposableEffect(store) { onDispose { store.close() } }

    MaterialTheme {
        AmbientSynthScreen(store)
    }
}
