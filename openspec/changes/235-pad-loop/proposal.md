## Why

The owner wants a pad that plays its sound in a loop, as the LOOP pad setting on an SP-404.
Now a pad plays its region one time, to its end or to the release.
The owner made these decisions on 2026-12-04:

- Loop is a separate pad setting beside one-shot and gate. It is not a third step of `H`.
- A second hit stops a one-shot loop.
- A pattern plays a loop pad as a note with a length. A pattern hit never toggles a loop.
- The envelope of a loop pad counts time from the hit. It does not fade at each loop end.
- Hold on a loop pad goes to 30 s, then `no end`. Other pads keep the 2000 ms limit.
- The knob order on ENV stays unchanged.
- Ping-pong loops, tempo sync and hold in beats are later work.

## What Changes

- Add a per-pad `loop` setting, off by default. A loop pad plays its region again and again.
- Join the loop end to the loop start with a crossfade. A new `xfade` value sets its length.
- One-shot loop: a hit starts the loop, the next hit stops it through the release.
- Gate loop: the loop plays while the owner holds the pad.
- The envelope of a loop pad counts time from the hit. Hold on a loop pad goes to 30 s, then `no end`.
- A pattern hit on a loop pad plays for its saved length. Recording turns a start hit and a stop hit into one hit with a length.
- Roll hits on a loop pad restart the loop. The release ends it.
- A new PLAY knob page holds `loop` and `xfade`. The free Edit panel cell opens it.
- `Alt+O` on Pads toggles loop for the scope. On Chop, `Alt+O` already toggles the preview loop.
- The pad mode line shows `↻` for a loop pad. The panel and F1 name it.
- Projects save `loop`, `xfade` and the longer hold. Older projects load with loop off.
- Copy, swap, undo and redo keep the loop settings.
- Offline WAV examples check the seam, the level of each lap and the release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pad-playback`: The loop setting, its stop rules, the crossfade, the envelope and the mode line.
- `editing`: The PLAY parameter page.
- `command-panel`: The `play` cell on the Edit page.
- `patterns`: Loop pads in pattern playback and recording.
- `keyboard`: The `Alt+O` toggle.
- `pad-assignment`: Copy and swap keep the loop settings.
- `projects`: Saved loop settings.
- `pad-performance`: Roll on a loop pad.

## Owner Checks

Level 2, about 15 minutes. Use a disposable project with a drum loop and a long pad sound.

### Keyboard

1. `PADS` → select a pad → `Alt+O` → «↻» shows in the pad cell.
2. Hit the pad → the loop plays. Hit it again → the loop fades out.
3. `H` → gate → hold the pad → the loop plays → release → it fades out.
4. `Enter` → `Tab` to PLAY → `J`/`L` on `xfade` → listen to the seam.
5. ENV → hold to the end of its range → «no end» shows.
6. `Ctrl+R` → hit the loop pad on beat 1, hit it again on beat 3 → the pattern repeats a two-beat loop.

### SMC-PAD

1. `PAD BANK` → Edit page → [P12] play → knob 1 → «loop on».
2. Hit the pad, then hit it again. Hold a gate loop pad and release it.
3. Knob 2 → `xfade`. ENV page → knob 4 → hold to «no end».
4. Record a pattern pass with the loop pad from the controller.

### Renders

Listen to these files:

- `renders/235-pad-loop-seams.wav`: a tone and a noise loop with `xfade` 0, 10 and 100 ms. No click at the seams.
- `renders/235-pad-loop-gate.wav`: a gate loop held for 1.5 s, then the release fade.
- `renders/235-pad-loop-no-end.wav`: the end of a 40 s loop with hold `no end`, then the stop hit.
- `renders/235-pad-loop-pattern.wav`: a two-beat loop note in a pattern, at 120 and 172 BPM.

New catalogue frames `renders/screens/pads-edit-play-80x26.ansi` and `renders/screens/pads-edit-play-120x40.ansi` show a gate reverse loop pad and a loop pad in the grid, and the PLAY page.
