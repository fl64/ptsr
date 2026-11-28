## Why

The SMC-PAD editor can show the MIDI map without resetting it. Make the selected bindings editable without a keyboard.

## What Changes

- Learn one assignment or a pad or bank run in the fixed MIDI editor.
- Confirm a captured control with a separate press. Keep the pending edit if saving fails.
- Forget an SMC-PAD assignment, restore its profile, and apply a layout review from the editor.
- Keep the keyboard routes and the device preset.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- midi-learn: edit the SMC-PAD map from the controller.
- controller-reach: show the binding routes and keep a fixed recovery entry.

## Owner Test

### SMC-PAD

1. On Pads, press PAD BANK with P4. Press P5 to open the editor.
2. Select a button action with LEFT or RIGHT. Press P5 to learn it. Press and release the control, then press P4 to save. See the new assignment.
3. Repeat with P4 as the control. The first press must not save. Try P1 instead of the final P4. The old map stays.
4. Repeat with a knob, a run, Forget, Reset and layout review. Repeat at 80×26 and 120×40.

### Keyboard

Open F10 and F12 MIDI. Learn with a controller input and confirm with Enter as before.

### Sound

No new WAV is necessary. This change does not edit the sound path.
