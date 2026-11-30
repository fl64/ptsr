## Why

The owner can restore a lost SMC-PAD map. A full reset also removes assignments that still work. Give the owner a way to reach the map without a reset.

## What Changes

- Add an Edit choice to the MIDI recovery question.
- Open the MIDI tab with fixed row controls from that choice. Keep the controls visible after PAD BANK release.
- Return to the previous work screen with P1. Do not change the map on entry or exit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- controller-reach: open and browse the MIDI map without the current assignments or working encoders.

## How to Check

### SMC-PAD

1. From Pads, press PAD BANK with P4. See `MIDI recovery`.
2. Release PAD BANK. Press P5. See `MIDI editor` and the row controls.
3. Press LEFT or RIGHT. Press P5 on a group. Check the rows at 80×26 and 120×40.
4. Press P1. Check the previous screen. Repeat with Hold panel off.

### Keyboard

1. Open the MIDI tab with F12. Check that the normal row controls still work.
2. Enter the fixed editor from the controller. Use Esc to go back.

### Sound

No new WAV is necessary. The editor entry and navigation do not change sound.
