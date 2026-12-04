## Why

The owner wants a pad that plays its sound backward, as the REVERSE pad setting on an SP-404.
Now a pad can play its region only from start to end.
The owner made these decisions on 2026-12-04:

- Reverse is a separate pad setting beside the mode and the loop of change 235.
- Reverse does not change the sample data. Change 114 keeps a separate reverse operation on samples.
- The envelope follows the heard sound: the attack starts at the first heard frame.
- A reverse loop plays from the region end to the region start, again and again.
- Reverse on a single pattern hit is later work in `step-locks`.

## What Changes

- Add a per-pad `reverse` setting, off by default. A reverse pad reads its region from end to start.
- Reverse works in one-shot, gate and loop.
- The attack starts at the first heard frame. The linear decay without hold ends at the last heard frame.
- A reverse start with zero attack gets a 2 ms fade-in, so the first frame does not click.
- A reverse loop joins the region start to the region end with the crossfade of change 235.
- The PLAY page gets `reverse` on knob 3.
- `Alt+Comma` on Pads toggles reverse for the scope. The key has `<` on it.
- The pad mode line shows `◂` for a reverse pad. The panel and F1 name it.
- Projects save `reverse`. Older projects load with reverse off.
- Copy, swap, undo and redo keep the reverse setting.
- Offline WAV examples check the start, the end and the reverse loop seam.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pad-playback`: The reverse setting, its envelope, its start fade and the mode line.
- `editing`: `reverse` on the PLAY page.
- `keyboard`: The `Alt+Comma` toggle.
- `pad-assignment`: Copy and swap keep the reverse setting.
- `projects`: The saved reverse setting.

## Owner Checks

Level 2, about 10 minutes. Use a disposable project with a snare, a long chord and a drum loop.

### Keyboard

1. `PADS` → select the snare pad → `Alt+Comma` → «◂» shows in the pad cell.
2. Hit the pad → the snare plays backward and swells to the hit. No click at the start.
3. `Enter` → ENV → attack 0, then 200 ms → the start becomes soft.
4. Select the drum loop pad → `Alt+O` → `Alt+Comma` → hit → a reverse loop plays → hit → it fades out.
5. `Ctrl+Z` → reverse is off again.

### SMC-PAD

1. `PAD BANK` → Edit page → [P12] play → knob 3 → «reverse on».
2. Hit the pad. Hit a reverse loop pad, then hit it again.
3. Record a pattern pass with a reverse pad from the controller.

### Renders

Listen to `renders/236-pad-reverse.wav`: each sound forward and backward, attack 0 and 200 ms, a reverse loop over four laps.
The catalogue frames `renders/screens/pads-edit-play-80x26.ansi` and `renders/screens/pads-edit-play-120x40.ansi` show a gate reverse loop pad in the grid. The 120x40 frame also shows the `reverse` row of the PLAY page.
