# User guide

## Starting the app

- **Desktop:** open `ProceduralAmbientSynth` (from the `.dmg`) or run
  `./gradlew :desktopApp:run` from the `app/` folder.
- **Android:** install the APK and open **Procedural Ambient Synth**.

The header shows the platform, the engine status (`Audio engine running`) and
the **audio underrun counter**. `0` means audio is healthy.

## Playing sound

1. Press **Play**. Sound fades in smoothly. Press **Stop** to fade out.
2. Use **Master** to set the overall volume.

## Mixing

There are two ways to control the same mix, and they stay in sync:

- **Sound nodes:** each circle is a sound (Tickles, Wind, Brown, Pink, Thunder).
  **Drag a node toward the centre** to make it louder, and **away from the
  centre** to fade it. A node at the outer ring is silent.
- **Sliders:** the *Sound layers* card has one slider per sound.

| Sound | What it is |
|---|---|
| Tickles | many tiny random droplets over a soft hiss |
| Wind | slowly breathing, gusting wind |
| Brown noise | deep, rumbling noise |
| Pink noise | softer, balanced noise |
| Thunder | a low rumble that returns every 6–18 seconds |

> Thunder is silent for about 2 seconds after starting and then rumbles at
> random intervals, so raise its volume and wait a moment.

## Focus timer (Pomodoro)

- **Start / Pause:** run or stop the countdown (25 min focus, 5 min break).
- **Skip:** jump to the next phase.
- **Reset:** back to a fresh focus session.

When a phase ends the timer automatically moves to the next one and counts
completed focus sessions.

## Saved settings

Master volume, volumes and node positions are saved automatically and restored
on the next launch. The app always starts paused.

## Troubleshooting

| Symptom | What to do |
|---|---|
| `Audio engine unavailable: native library not found` | Build the Rust library first (`cargo build --release` in `audio_engine/`) and rebuild the app |
| No sound | Check the system volume and output device, then raise **Master** and a layer |
| Underrun counter keeps growing | The system is overloaded; close other heavy apps |
| Android emulator crackles | Emulated audio can glitch; test on a real device if possible |
