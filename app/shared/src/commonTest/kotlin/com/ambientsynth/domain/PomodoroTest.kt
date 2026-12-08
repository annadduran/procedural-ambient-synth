package com.ambientsynth.domain

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse

class PomodoroTest {
    private val short = PomodoroState(focusSeconds = 3, breakSeconds = 2)

    private fun tick(state: PomodoroState, times: Int): PomodoroState =
        (1..times).fold(state) { s, _ -> reducePomodoro(s, PomodoroAction.Tick) }

    @Test
    fun tickDoesNothingWhileStopped() {
        assertEquals(short, reducePomodoro(short, PomodoroAction.Tick))
    }

    @Test
    fun runningTimerCountsDown() {
        val started = reducePomodoro(short, PomodoroAction.Start)
        assertEquals(2, tick(started, 1).remainingSeconds)
    }

    @Test
    fun focusFinishingStartsBreakAndCountsSession() {
        val started = reducePomodoro(short, PomodoroAction.Start)
        val after = tick(started, 3)

        assertEquals(PomodoroPhase.Break, after.phase)
        assertEquals(2, after.remainingSeconds)
        assertEquals(1, after.completedFocusSessions)
        assertEquals(true, after.running)
    }

    @Test
    fun breakFinishingGoesBackToFocus() {
        val started = reducePomodoro(short, PomodoroAction.Start)
        val after = tick(started, 3 + 2)

        assertEquals(PomodoroPhase.Focus, after.phase)
        assertEquals(3, after.remainingSeconds)
        assertEquals(1, after.completedFocusSessions)
    }

    @Test
    fun skippingDoesNotCountAsCompletedSession() {
        val skipped = reducePomodoro(short, PomodoroAction.SkipPhase)
        assertEquals(PomodoroPhase.Break, skipped.phase)
        assertEquals(0, skipped.completedFocusSessions)
    }

    @Test
    fun resetRestoresInitialStateButKeepsDurations() {
        val dirty = tick(reducePomodoro(short, PomodoroAction.Start), 2)
        val reset = reducePomodoro(dirty, PomodoroAction.Reset)

        assertEquals(short, reset)
        assertFalse(reset.running)
    }

    @Test
    fun reducerDoesNotMutateThePreviousState() {
        val before = reducePomodoro(short, PomodoroAction.Start)
        val snapshot = before.copy()
        reducePomodoro(before, PomodoroAction.Tick)
        assertEquals(snapshot, before)
    }

    @Test
    fun formatClockPadsMinutesAndSeconds() {
        assertEquals("25:00", formatClock(25 * 60))
        assertEquals("00:07", formatClock(7))
        assertEquals("00:00", formatClock(-5))
    }
}
