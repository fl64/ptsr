## Why

The owner opens the project list from the SMC-PAD. The knob strip shows `volume`, `pitch`, `pan` and `fine tu…`, but these knobs do nothing in the list. Knob 8 shows `master`, but it also does nothing there. A walk of all screens and modes found the same fault in other places. These are the Paths list, a question, Help, the binding editor and Assign.

## What Changes

- In the project list and the Paths list, only knob 1 and knob 8 show a name. The other knobs show a grey `-`.
- Knob 8 changes the master volume in the two lists and under a question.
- Under a question and in the binding editor, the strip shows a grey `-` for each knob that does nothing.
- Under Help, the strip names only knob 1 `recipe` on Tasks and knob 8 `master`. Bank 2 knob 1 selects the recipe as knob 1 does.
- During Assign, the slice and trim knobs keep their names in grey.
- In the Paths list, bank 2 knob 2 changes nothing, as bank 1 knob 2 does.
- The strip shows `fine` for the fine tune knob, so the name fits.
- A test turns each knob in each screen, list, overlay and mode, and compares the result with the strip.

## Capabilities

### Modified Capabilities

- `controller-reach`: the strip name of a knob matches its turn.

## Impact

Only the knob strip, knob 8 in lists and under a question, and bank 2 knob 1 under Help change. The F1 Controller tab keeps the roles of the screen behind Help. Sound, saved formats, keys and other knob turns stay unchanged.

## Owner Checks

- SMC-PAD: PAD BANK → [P] «project» → `PROJECTS` → strip shows «1 select», «8 master», others «-».
- SMC-PAD: in `PROJECTS`, turn knob 8 → master changes in the title row → turn knob 7 → nothing changes.
- SMC-PAD: `PADS` → strip shows «6 fine».
- SMC-PAD: F1 → strip shows «8 master», other knobs «-» → Tasks tab → bank 2 knob 1 → the recipe changes.
- Keyboard and SMC-PAD: Ctrl+Q → question → turn knob 8 → master changes → Esc → the question closes.
- No new render: the sound stays the same.
