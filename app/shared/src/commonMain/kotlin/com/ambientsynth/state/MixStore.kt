package com.ambientsynth.state

import com.ambientsynth.domain.Layer
import com.ambientsynth.domain.MixAction
import com.ambientsynth.domain.MixState
import com.ambientsynth.domain.PomodoroAction
import com.ambientsynth.domain.PomodoroState
import com.ambientsynth.domain.decodeSettings
import com.ambientsynth.domain.encodeSettings
import com.ambientsynth.domain.reduce
import com.ambientsynth.domain.reducePomodoro
import com.ambientsynth.engine.AudioEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Single source of truth for the app.
 *
 * State is immutable and only changes through the pure reducers
 * [reduce] and [reducePomodoro]. After each change the store pushes only
 * the differences to the native engine.
 */
class MixStore(
    private val engine: AudioEngine,
    private val scope: CoroutineScope,
    private val storage: SettingsStorage = NoSettingsStorage,
    initialPomodoro: PomodoroState = PomodoroState(),
) {
    // The saved settings (volumes, node positions) are restored on startup.
    private val _mix = MutableStateFlow(decodeSettings(storage.load()))
    val mix: StateFlow<MixState> = _mix.asStateFlow()

    private val _pomodoro = MutableStateFlow(initialPomodoro)
    val pomodoro: StateFlow<PomodoroState> = _pomodoro.asStateFlow()

    val engineStatus: String get() = engine.statusMessage

    private var ticker: Job? = null
    private var saveJob: Job? = null

    init {
        syncEngine(before = null, after = _mix.value)
    }

    fun dispatchMix(action: MixAction) {
        val before = _mix.value
        val after = reduce(before, action)
        _mix.value = after
        syncEngine(before, after)
        scheduleSave()
    }

    fun dispatchPomodoro(action: PomodoroAction) {
        _pomodoro.update { reducePomodoro(it, action) }
        updateTicker()
    }

    fun underruns(): Long = engine.underrunCount()

    fun close() {
        ticker?.cancel()
        ticker = null
        saveJob?.cancel()
        storage.save(encodeSettings(_mix.value))
        engine.close()
    }

    /** Saves shortly after the last change, so dragging a node does not write on every frame. */
    private fun scheduleSave() {
        saveJob?.cancel()
        saveJob = scope.launch {
            delay(SAVE_DELAY_MS)
            storage.save(encodeSettings(_mix.value))
        }
    }

    private fun updateTicker() {
        val running = _pomodoro.value.running
        if (running && ticker?.isActive != true) {
            ticker = scope.launch {
                while (isActive) {
                    delay(1_000)
                    _pomodoro.update { reducePomodoro(it, PomodoroAction.Tick) }
                }
            }
        } else if (!running) {
            ticker?.cancel()
            ticker = null
        }
    }

    /** Sends to the engine only what changed (everything when [before] is null). */
    private fun syncEngine(before: MixState?, after: MixState) {
        if (before == null || before.master != after.master) engine.setMasterVolume(after.master)
        for (layer in Layer.entries) {
            val volume = after.volumeOf(layer)
            if (before == null || before.volumeOf(layer) != volume) engine.setLayerVolume(layer, volume)
        }
        if (before == null || before.playing != after.playing) engine.setPlaying(after.playing)
    }

    private companion object {
        const val SAVE_DELAY_MS = 500L
    }
}
