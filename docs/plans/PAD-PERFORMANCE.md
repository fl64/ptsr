# Plan: temporary held-pad performance (217)

The owner selected this feature on 2026-12-01.
The requirements are in `openspec/changes/217-pad-performance/`.
This document describes the accepted direction. It does not claim implementation or hardware acceptance.

## The gesture

Enter Repeat on Pads or Pattern. Hold one or several pads.
Use the three controls to change every held sound together:

| SMC-PAD bank 1 knob | Temporary role | Keyboard |
| --- | --- | --- |
| 3 | Window start | Ctrl+J/L |
| 4 | Window end | Alt+J/L |
| 7 | FREE or a grid rate | Ctrl+Alt+Left/Right |

Each pad keeps its own source. Boundaries are relative to its original playable region.
A new held pad joins the current controls.
Release one pad to end its performance. Other held pads continue.
After all releases, the temporary window returns to the full source region.
Keep the repeat selection for the next gesture until mode exit.

## Two ways to repeat

In FREE, the selected region loops continuously.
Move end toward start to change a drum loop into a short, tonal repeat.
Smooth the seam and the boundary movement.

On the grid, play the selected region once at each boundary.
Offer 1/8, 1/16, 1/32, 1/16T and 1/32T. Start at 1/16.
A short region waits for the next boundary instead of adding extra loop hits.
The project clock continues independently.

## Visible entry and exit

Shift+N toggles Repeat. N keeps the existing Setup action.
Device pad 7 on the Pad and Pattern pages is the controller entry.
The screen shows the method, rate, window, held targets and playing-layer instruction.
In the panel, P1 reads `repeat off`.
Leaving the mode restores ordinary knob roles.

## Boundaries

The source files, saved bounds, cuts and pad settings stay unchanged.
Existing output recording captures the audible result.
The current A1 rows cannot store moving windows. A1 recording and Repeat are mutually exclusive in this step.
The broader Note Repeat plan's velocity ramps and captured rolls remain future work.
Permanent pad loops, full-mix stutter and the 4x4 roll matrix remain separate changes.

## Checks

Use keyboard events and raw MIDI through the real profile.
Check independent releases, different sample lengths, bank changes, overlays and project changes.
Render the grid rates, a continuous FREE-window sweep and two or three simultaneous held pads.
Check timing, level, finite output, silence after release and unintended clicks.
Measure the 32-voice callback load and compare the two screen sizes with the base.
The owner then performs a targeted 15-minute controller and listening walk.
