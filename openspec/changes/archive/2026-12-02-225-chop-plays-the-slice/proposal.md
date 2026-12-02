## Why

The owner opens Chop to hear and cut slices. Chop starts in the `to end` play range, so play runs from the cursor to the end of the sample. The owner wants to hear one slice first. Now each new chop needs a press of `play range` before that.

## What Changes

- Chop opens with the play range `slice`: play gives the whole slice under the cursor.
- The `play range` cell and the `O` key cycle `slice`, `to end`, `to cut`, then `slice` again.
- The mode is still not saved.

## Capabilities

### Modified Capabilities

- `chopping`: Chop opens in the slice play range.
- `command-panel`: The `play range` cell shows `slice` first.

## Impact

The change affects only the first play range of a new Chop view. Sound, saved formats and controls stay unchanged.

## Owner Checks

- SMC-PAD: `CHOP` → PAD BANK → the `play range` cell shows «slice» → PLAY → only the slice under the cursor plays → `[play range]` → «to end».
- Keyboard: F3 → Space → only the slice under the cursor plays → `O` → help shows «to end».
- No new render: the sound stays the same.
