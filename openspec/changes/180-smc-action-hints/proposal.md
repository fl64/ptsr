## Why

The Assign line names a PAD BANK hold even when that shortcut is off. The save recovery line names a hold that its question does not need.

## What Changes

- Show the available Apply and Cancel controls in Assign.
- Show the way back to the targets from the Assign menu.
- Show the two direct pad answers after an exit save refusal.
- Keep the existing actions and keyboard controls.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- screen-help: name the available controls in Assign and exit recovery.

## How to Check

### SMC-PAD

1. Open Chop with two or more slices. Select `put on pads` and hit a target pad.
2. Check Apply and Cancel with Hold panel on, off and unavailable.
3. Open the target menu. Check that P1 returns to the targets and keeps the plan.
4. In a disposable project, select Exit after a save refusal. Check that P4 retries and P1 returns without a hold.
5. Check both screen sizes: 80×26 and 120×40.

### Keyboard

1. Open Assign. Check Enter and Esc.
2. Check the same controls in the save recovery question.

### Sound

No new WAV is necessary. This change does not change sound.
