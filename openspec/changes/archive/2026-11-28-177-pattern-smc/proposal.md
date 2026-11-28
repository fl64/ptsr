## Why

Changes 174 to 176 made the Pattern screen, its setup line and its step input. The SMC-PAD still shows the old cells there: `A1 setup`, `edit steps`, `erase hits`, `steps wider` and `prev hit`.
The knobs do not sit in pairs. The knob strip says `step` for a knob that selects a row. `docs/CONTROLLER-PATHS.md` has no route for the new keys.
The owner cannot work on the Pattern screen from the SMC-PAD without a memo.

## What Changes

- The Pattern actions have new cells: `record`, `step`, `erase`, `tap`, `grid -`, `grid +`, `steps / sounds`, `clear`, `rows`, `metro`, the display cell `count-in` and `next hit`. The setup cell goes. One `next hit` cell replaces the two hit cells.
- LEFT and RIGHT move bar pages on the Pattern screen.
- The knobs of bank 1 work in pairs on one row. The pairs are 1 step and 2 row, 3 bars and 4 tempo, 5 view grid and 6 record quantize, 7 strength and 8 master. Outside Step Edit, knobs 1 and 2 both select the row.
- The knob strip names each role in plain words: `step`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength` and `master`.
- The `count-in` cell shows «1 bar» and does nothing. The count-in stays one bar.
- A saved SMC-PAD map gets the new knob roles through the layout review.
- Without a pattern, the screen names RECORD to the SMC-PAD. It no longer names the setup cell.
- One `next hit` cell on P16 goes round the hits of a cell. Up and Down on the keyboard keep their roles.
- `docs/CONTROLLER-PATHS.md` gets six pattern routes with press counts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- command-panel: the Pattern actions view, the count-in display cell and the `rows` state.
- controller-reach: the knob pairs, knob 2, the view grid knob, bar pages, the shared paths and the six routes.
- keyboard: the SMC-PAD part of time and bar browsing on the Pattern screen.
- screen-layout: the plain knob roles on the strip and the knob numbers of the setup focus.
- screen-help: the cue without a pattern and the help after each input device.

## Catalogue files

Compare these entries with the base at 120x40 and 80x26 (`renders/screens/<name>-<size>.ansi`):
`pads-pattern-controls-*`, `pads-pattern-overview-*`, `pads-pattern-step-*`, `pads-pattern-erase*` and `pads-panel-*`.
New entries: `pads-pattern-actions`, `pads-pattern-actions-step` and `pads-pattern-knobs`.

## How to check

Use a project with a pattern that has hits on a kick (pad 1) and a snare (pad 2). Stop the transport.
Repeat at 80x26 and 120x40. When the PAD BANK hold is off, show the panel first and then press the cell.

### Keyboard

1. [F5] → `PATTERN` → [Enter] → «STEP · pads = steps of kick».
2. [Tab] → «STEP · pads = sounds» → [Enter] → Step Edit ends.
3. [Y] → the setup line shows a finer «grid». [H] → a coarser «grid».
4. [B] [B] → the tempo follows the taps. [Alt+M] → «metronome off».
5. [Alt+H] → all rows of the bank show. [N] → «[SETUP]» → [Esc] → the focus ends.

### SMC-PAD

1. Screens view → [P16] `pattern` → `PATTERN`.
2. Hold [PAD BANK]. Read `record`, `step`, `erase`, `tap`, `grid -`, `grid +`, `steps / sounds`, `clear`, `rows`, `metro` and «count-in 1 bar». No cell says A1 or setup.
3. Turn knob 3 → «bars» changes. Turn knob 5 → «grid» changes. Turn knob 7 → «strength» changes.
4. Release [PAD BANK]. At 120x40 read `row`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength` and `master` on the strip. At 80x26 read «E1 row».
5. Press [RIGHT] → the header names «bar 2/2». Press [LEFT] → «bar 1/2».
6. Hold [PAD BANK] + [P6] `step` → «STEP · pads = steps of kick». Turn knob 2 → the badge names the snare row.
7. Hold [PAD BANK] + [P11] `steps / sounds` → «pads = sounds». Hold [PAD BANK] + [P14] `metro` → «metronome off».
8. Hold [PAD BANK] + [P15] `count-in` → nothing changes.
9. Hold [PAD BANK] + [P12] `clear` → the question shows `no` and `yes`. Press [P1] → the pattern stays.
10. Hold [PAD BANK] + [P1] → Step Edit ends.

### Sound

The change needs no new WAV. It changes the SMC-PAD cells, knobs and words. Playback, recording and saved hits do not change.

### Walk level

Run a targeted walk of the six pattern routes on the Pattern screen with the physical SMC-PAD (10–15 minutes). No result on the physical device is verified until then.
