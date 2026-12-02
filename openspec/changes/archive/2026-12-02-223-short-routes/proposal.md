## Why

Some routes still need the keyboard or many presses on the SMC-PAD. To find a file by name, the owner types a filter. Files has one knob role, and the owner cannot choose the pad that gets the file. With one or more projects, a new project needs a typed name. Tap tempo has no SMC-PAD route.

## What Changes

- Files: knob 2 jumps to the next or previous first letter in the list. The screen shows the letter.
- Files: knob 3 selects the target pad and knob 4 selects its bank, as on Pads. The screen shows the target pad. `load to pad` loads to it.
- The project picker always has a `new project` cell. It makes a project with a date name, as with an empty list.
- The Pattern panel has a `tap tempo` cell.
- Save, Settings and Exit stay on the Screens page: P1, then the cell. The bottom row P1 to P4 is full on every view (back, undo, redo, yes).
- A pad name stays a keyboard action. The route table lists it as a text-only exception.

## Capabilities

### Modified Capabilities

- `sample-loading`: Letter jump and target pad knobs on Files.
- `projects`: New project from the controller with projects in the list.
- `command-panel`: Tap tempo cell on Pattern.

## Impact

The change affects the SMC-PAD profile, the panel config, Files drawing and the project picker. Saved formats and sound stay unchanged.

## Owner Checks

- SMC-PAD: `FILES` → turn knob 2 → «letter B» → the list jumps to the first file with B.
- SMC-PAD: `FILES` → turn knob 3 → the pad grid marks the next pad → `[load to pad]` → the file is on that pad.
- SMC-PAD: `SCREENS` → `[project]` → `[P13]` «new project» → a new project with today's date opens.
- SMC-PAD: `PATTERN` → tap `[P14]` «tap tempo» 4 times → the tempo follows the taps.
- Keyboard: `FILES` → `/` → type `b` → only the B files show. Keyboard routes stay the same.
- No new render: the sound stays the same.
