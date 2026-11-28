## Why

The owner says that F1 does not help. F1 is one flat list of 78 rows on Pads at 120x40 (catalogue file `pads-help`). It opens with a Pitch Gate paragraph. Undo and redo are in the CHOP group and tap tempo is in the SOUND group. F1 does not answer "how do I record a beat".

## What Changes

- F1 opens on a new `THIS SCREEN` tab: short recipes of the current screen and mode, with the keys in the order of use.
- The Pattern screen recipes are "Record a beat", "Write steps", "Change one hit", "Erase a pad", "Length, tempo and grid" and "Undo".
- Pads, Chop, Files, FX and Settings get their own recipe sets.
- After an SMC-PAD input, the recipes name the SMC-PAD controls.
- A new `KEYS` tab lists the keys of the current screen first, then the global keys, in the task groups PLAY, RECORD, EDIT, NAVIGATE and PROJECT. Undo and redo are global. Tap tempo is a Pattern key.
- Long explanations, such as Pitch Gate, move to a `more` line under their recipe. The line stays hidden until the owner opens it.
- `CONTROLLER` and `MESSAGES` keep their content. The tab order is `THIS SCREEN`, `KEYS`, `CONTROLLER`, `MESSAGES`.
- A test checks that each current action is in F1 once, under the correct screen.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- screen-help: F1 tabs, recipes, task groups and the `more` line.

## How to check

Repeat at 80x26 and 120x40. Review the catalogue file `pads-help` at both sizes and the new files in the tasks.

### Keyboard

1. `F2` → F1 → «THIS SCREEN» with the Pads recipes.
2. Down to the Pitch Gate recipe → Enter → the `more` line opens → Enter → it closes.
3. Tab → «KEYS» → undo and redo under EDIT, no Pitch Gate paragraph.
4. Esc → F5 → F1 → «Record a beat» first. Tab → tap tempo with the Pattern keys.

### SMC-PAD

1. Turn a knob on `PATTERN` → [PAD BANK] + [P16] Help → «THIS SCREEN» names RECORD and the knobs.
2. Turn knob 1 to the Pitch Gate recipe on `PADS` → [P4] → the `more` line opens.
3. [RIGHT] → «KEYS». [P1] closes F1.

### Sound

The change does not change sound, so it needs no new render.
