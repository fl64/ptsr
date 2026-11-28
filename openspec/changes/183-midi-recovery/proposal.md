## Why

A saved map can remove the route to Setup. The owner then needs a keyboard to restore SMC-PAD control.

## What Changes

- Reserve P4 on the second pad layer as the SMC-PAD recovery entry on an idle work screen.
- Show the entry on the screen. Ask before restoring the SMC-PAD map.
- Keep the other meanings of P4 in a question, picker or Assign.
- Keep device presets unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- controller-reach: restore the SMC-PAD map without its current bindings or USB hold detection.

## How to Check

### SMC-PAD

1. Open Pads with no work in hand. Press PAD BANK with P4. Check for `MIDI recovery`.
2. Release the controls. Press P1. Check that the screen and map stay the same.
3. Open recovery again. Release P4 and press it again. Check that the SMC-PAD map returns to its defaults.
4. Repeat with Hold panel off. Check 80×26 and 120×40.

### Keyboard

1. Open F12 MIDI. Select reset to profile. Check that Enter asks and Esc keeps the current map.

### Sound

No new WAV is necessary. Recovery does not play a pad or change sound.
