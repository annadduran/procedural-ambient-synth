package com.ambientsynth.domain

enum class PomodoroPhase(val label: String) {
    Focus("Focus"),
    Break("Break"),
}

/** Immutable Pomodoro timer state. Durations are in seconds. */
data class PomodoroState(
    val focusSeconds: Int = 25 * 60,
    val breakSeconds: Int = 5 * 60,
    val phase: PomodoroPhase = PomodoroPhase.Focus,
    val remainingSeconds: Int = focusSeconds,
    val running: Boolean = false,
    val completedFocusSessions: Int = 0,
) {
    val totalSeconds: Int
        get() = if (phase == PomodoroPhase.Focus) focusSeconds else breakSeconds

    /** Fraction of the current phase already elapsed, in `0.0..1.0`. */
    val progress: Float
        get() = if (totalSeconds <= 0) 0f else 1f - remainingSeconds.toFloat() / totalSeconds
}

sealed interface PomodoroAction {
    data object Start : PomodoroAction
    data object Pause : PomodoroAction
    data object Reset : PomodoroAction
    data object SkipPhase : PomodoroAction

    /** One second elapsed. */
    data object Tick : PomodoroAction
}

/** Pure reducer for the Pomodoro timer. */
fun reducePomodoro(state: PomodoroState, action: PomodoroAction): PomodoroState = when (action) {
    PomodoroAction.Start -> state.copy(running = true)
    PomodoroAction.Pause -> state.copy(running = false)
    PomodoroAction.Reset ->
        PomodoroState(focusSeconds = state.focusSeconds, breakSeconds = state.breakSeconds)

    PomodoroAction.SkipPhase -> nextPhase(state, completed = false)
    PomodoroAction.Tick -> when {
        !state.running -> state
        state.remainingSeconds > 1 -> state.copy(remainingSeconds = state.remainingSeconds - 1)
        else -> nextPhase(state, completed = true)
    }
}

private fun nextPhase(state: PomodoroState, completed: Boolean): PomodoroState =
    when (state.phase) {
        PomodoroPhase.Focus -> state.copy(
            phase = PomodoroPhase.Break,
            remainingSeconds = state.breakSeconds,
            completedFocusSessions = state.completedFocusSessions + if (completed) 1 else 0,
        )

        PomodoroPhase.Break -> state.copy(
            phase = PomodoroPhase.Focus,
            remainingSeconds = state.focusSeconds,
        )
    }

/** Formats seconds as `mm:ss`. */
fun formatClock(totalSeconds: Int): String {
    val safe = totalSeconds.coerceAtLeast(0)
    val minutes = (safe / 60).toString().padStart(2, '0')
    val seconds = (safe % 60).toString().padStart(2, '0')
    return "$minutes:$seconds"
}
