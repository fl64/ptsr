## Why

The bottom help can hide the key that opens full Help. The Pads panel can cut the key or the word `edit` at the edge.

## What Changes

- Keep a complete Help shortcut when the normal keyboard help loses its full group.
- Give the complete Pad Edit shortcut its own space when the pad title is too short.
- Use the current keymap. Omit the shortcut when its action has no binding.

## Capabilities

### Modified Capabilities

- `screen-help`: Keep the entry to full Help visible at both supported sizes.
- `pad-playback`: Keep the Pad Edit shortcut complete in the closed pad panel.

## Owner Checks

### Keyboard

1. At 80x26, open Pads, Files, Chop, FX, Settings and Pattern. Find Help and press its key.
2. At 120x40, repeat on Chop. Bind Help to F9. Check that the hint shows F9.
3. On Pads, read the complete edit shortcut. Try a long key combination. Press the shortcut and check that the edit frame opens.

### SMC-PAD

1. Open the command panel. Press LEFT and then the Help cell.
2. Check the current tasks. Press P1 to return from Help.

### Renders

This change uses the existing actions. No audio render is necessary.

### Walk level

Run a targeted walk of the Help entries and the Pad Edit cue at both supported sizes. Allow 10 minutes.
