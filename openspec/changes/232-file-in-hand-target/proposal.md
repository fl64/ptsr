## Why

The owner takes a file in hand on Files and then turns knob 1 or presses an arrow to find the target pad. The file list moves instead: a second file plays, and LEFT can leave the folder. The file in hand stays the same, but the screen shows a different selected file. Change 193 had this fix, but it did not merge.

## What Changes

- While a file is in hand, Up and Down select a pad row, and LEFT and RIGHT select the bank.
- While a file is in hand, knob 1 selects the target pad, as knob 3 does. Knob 2 does nothing.
- The file list, its selection and its filter stay until the owner places the file or puts it back.
- `Ctrl+Enter` and `listen` use the file in hand.
- After the owner places the file or puts it back, the list controls get their usual roles again.

## Capabilities

### Modified Capabilities

- `sample-loading`: the list controls select the target while a file is in hand.

## Impact

Only Files with a file in hand changes. Sound, saved formats and the key map stay unchanged.

## Owner Checks

- Keyboard: `FILES` → Enter on a sound → Down → Right → the target pad moves down, the bank changes, the list stays → hit a pad → the sound lies on that pad.
- Keyboard: `FILES` → Enter on a sound → Esc → Down → the next file is selected → Left → the parent folder opens.
- SMC-PAD: `FILES` → PAD BANK → [P] «take file» → PAD BANK → turn E1 → the target pad changes, no other file plays → RIGHT → the bank changes → hit a pad → the sound lies on that pad.
- No new render: the sound stays the same.
