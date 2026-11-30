## Why

A MIDI binding change can take effect before the user file saves. If the save fails, the active map and the saved map can differ.

## What Changes

- Save the new map before it replaces the active map.
- Save the profile reset map and its device record in one file update.
- Keep the old map and report a save failure. Let the owner retry or cancel.
- Keep the current keyboard and controller routes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- midi-learn: keep the active map if the user file does not save.

## How to Check

### Keyboard

1. Use a separate config with a known binding. Make its temporary save path unavailable.
2. Try to save a new binding in F12 MIDI. Check that the old map still acts and the file stays the same.
3. Make the temporary path available. Press Enter again. Check that the new map acts and stays after restart.

### SMC-PAD

1. While a binding waits for Enter, press P1 to cancel.
2. Check that the existing controller map still acts.

### Sound

No new WAV is necessary. This change does not change sound.
