# Plan: Roll for held pads (217)

The owner selected this feature on 2026-12-01.
The requirements are in `openspec/specs/pad-performance/spec.md`. The archived change is `openspec/changes/archive/2026-12-01-217-pad-performance/`.
This document describes the accepted direction. It does not claim implementation or hardware acceptance.

## Why the first version changed

The first version had FREE loops, a start/end window and three knobs.
The owner tried it and could not use it.
The panel covered the pads, released pads stayed lit and the window numbers told nothing.
The owner selected Roll, as Note Repeat on an MPC or Roll on an SP-404.

## The gesture

Enter Roll on Pads or Pattern. Hold one or several pads.
Each pad plays at once, then repeats on the tempo grid until the release.
Each repeat is an ordinary hit of the pad, with its saved region and sound controls.

| Control | Keyboard | SMC-PAD |
| --- | --- | --- |
| Roll on or off | Shift+N, Esc | P7 `roll` |
| Rate | Left/Right or J/L | Bank 1 knob 7 |

The rates are 1/8, 1/16, 1/32, 1/16T and 1/32T. Roll starts at 1/16.
The rate stays for the next gesture until mode exit.
Roll is a play toggle. It stays on between Pads and Pattern. P1 keeps the screens view.
Another screen ends Roll. Mark, copy, swap, place and erase wait for Roll off.
A press less than half a division before a boundary skips that boundary, so no double hit sounds.

## Recording

Start an A1 recording pass with Ctrl+R or RECORD. Hold a pad in Roll.
Each roll hit becomes an ordinary A1 hit. The owner can edit it on the Pattern screen.
Output recording also captures the sound.

## Screen

The title shows `ROLL`, the rate and the held pads.
The pad grid keeps its size. A held pad lights while held and goes dark at the release.

## Boundaries

The source files, saved bounds, cuts and pad settings stay unchanged.
Velocity ramps, pressure control of the rate and the 4x4 roll matrix remain future work.
A stutter loop with a moving window is a possible separate effect.

## Checks

Use keyboard events and raw MIDI through the real profile.
Check independent releases, bank changes, overlays, project changes and A1 recording.
Render every rate and two or three simultaneous held pads.
Check timing, level, finite output, silence after release and unintended clicks.
Measure the 32-voice callback load and compare the two screen sizes with the base.
The owner then performs a targeted 10-minute controller and listening walk.
