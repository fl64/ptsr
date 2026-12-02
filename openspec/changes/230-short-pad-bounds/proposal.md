## Why

The SOURCE editor can stop the program when the owner moves End on a sound shorter than 10 ms. Change 189 had this fix, but it did not merge.

## What Changes

- Fit the minimum length to the current pad region.
- Keep all changes within the sample.
- Preserve the current region when a bound reaches its limit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pad-playback`: accept bound edits on short samples and short regions.

## Impact

Only the SOURCE bound edit changes. Sound, saved formats, keys and knob roles stay unchanged.

## Owner Checks

- Keyboard: load a sound of 5 ms on a pad → `PADS` → Enter → Tab until SOURCE → Down to End → Left → the editor stays open and End stays at the sample end.
- SMC-PAD: load a sound of 5 ms on a pad → hold PAD BANK → [P] «source» → turn E3 left → the program keeps working and End stays at the sample end.
- No new render: the pad plays the same bounds.
