## Why

The owner uses the SMC-PAD on preset 3. On this preset, one tap of PAD BANK shows the command panel and the next tap returns to play. Most tests and screen frames use the keyboard or the old hold model. A mode on preset 3 can lose its way back without a failing test.

## What Changes

- The screen catalogue gets frames that follow raw SMC-PAD input through the shipped profile. Each mode has a frame with the panel shown and a frame with the panel released. The status line shows the controller as the active input.
- A walker test enters each mode on preset 3, taps PAD BANK, presses P1 and checks the way back. It includes the modes where all 16 pads are targets.
- A test holds PLAY and RECORD through the shipped profile with recorded raw MIDI.
- No product behavior changes. Sound, saved formats and controls stay unchanged.

New catalogue frames at 120x40 and 80x26 (the `-on` frame shows the latched panel, the `-off` frame shows it released):

- `pads-smc-edit-on`, `pads-smc-edit-off`
- `files-smc-file-on`, `files-smc-file-off`
- `pads-smc-copy-on`, `pads-smc-copy-off`
- `pads-smc-swap-on`, `pads-smc-swap-off`
- `pads-smc-mark-on`, `pads-smc-mark-off`
- `pads-smc-recording-on`, `pads-smc-recording-off`
- `pads-smc-project-on`, `pads-smc-project-off`
- `pads-smc-learn-on`, `pads-smc-learn-off`
- `pads-smc-pattern-record-on`, `pads-smc-pattern-record-off`
- `pads-smc-count-in-on`, `pads-smc-count-in-off`
- `pads-smc-erase-on`, `pads-smc-erase-off`
- `pads-smc-finishing-on`, `pads-smc-finishing-off`
- `pads-smc-step-edit-on`, `pads-smc-step-edit-off`

## Capabilities

### Modified Capabilities

- `controller-reach`: Checks for preset 3 exits, the PLAY and RECORD holds and the controller frames.

## Impact

The change adds tests and catalogue frames only. Not in scope: tests for key names after SMC-PAD input, notice width and knob values. These tests fail on the current behavior and belong to later changes.

## Owner Checks

- Keyboard: no change. Run `task screens` and open the new files in `renders/screens/`.
- SMC-PAD: on preset 3, enter pad edit, copy, swap, mark, a file in hand and the project list. In each mode tap PAD BANK and press P1. Check that you are back in play after the second PAD BANK tap.
- No new render: the sound stays the same.
