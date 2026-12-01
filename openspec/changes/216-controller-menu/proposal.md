## Why

The owner cannot read the command panel without a memo. After `mark pad`, the panel hides the pads and every other cell stays active. One exit has four names. Some cells repeat a knob. Related actions are on different pages.

## What Changes

- Give each screen one action page. Only Pads has a second page, Edit. Keep the screens view on the left.
- Name the result on P1: `cancel` for a pending operation, `mark off`, `place off` or `erase off` for a work mode, `screens` on an action page.
- Let a one-hit operation take its pad on the command layer. `copy pad`, `swap pads`, `take file`, a recorded take and `to pads` show the pads. Device pads 5 to 16 place the item with the panel open.
- Keep the page during a work mode. `mark pads`, `place hits` and `erase hits` show their cell in white with `on`, show the other usable cells and make the rest grey. The pads stay in view above the cells.
- Remove each cell that repeats a knob or a tap of a button. Replace `cut by hits`, `fewer hits` and `equal parts` with one `auto cut` cell and knob 7.
- Remove `edit pad`. The Edit page cells select the values that the knobs change. The controller needs no pad edit mode.
- **BREAKING** for saved habits only: most factory cells move. Saved owner bindings stay.

## Capabilities

### Modified Capabilities

- `command-panel`: New factory pages, P1 labels, one-hit targets on the command layer, work modes and the cell looks.
- `chopping`: One `auto cut` cell selects the method. Knob 7 sets the amount for the two methods.
- `pad-playback`: The Edit page cells select the knob page and do not open pad edit.
- `controller-reach`: Target hits, work-mode navigation and updated route counts.
- `screen-help`: Current exits, lamp state and target roles.
- `screen-layout`: Target grids, work-mode summaries and offline catalogue coverage.
- `pad-assignment`: Command-layer targets with the existing placement and undo rules.
- `midi-learn`: The renamed Settings choose cell and unchanged recovery.
- `recording`: The output capture toggle on the Pad page.

## Owner Checks

Use a disposable project with a break on pad 13 and sounds on pads 14 to 16. Use Preset 3. Level 2 walk, 15 minutes.

### SMC-PAD

1. `PADS` → [PAD BANK] → [P6] «mark all 16» → the pads show yellow above the cells → [P9] «play mode» → [P1] «mark off». Check that the play mode stays.
2. [P5] «mark pads» → [PAD BANK] → hit three pads → [PAD BANK] → [P10] «pitch gate» → [P1] «mark off».
3. [P11] «copy pad» → the pads show → [P14]. Check the question, then [P4]. The panel returns.
4. [LEFT] → [P14] «chop» → turn knob 7 → [P13] «auto cut» → [P6] «join left» → [P8] «to pads» → [P13].
5. [LEFT] → [P15] «pattern» → [P5] «place hits» → [PAD BANK] → hit pads → [PAD BANK] → [P1] «place off».
6. From each mode, press [P1] until the screens view opens. Count the presses.

### Keyboard

1. On Pads, press M, hit three pads, press H, then Esc. Check that the marks and the play mode act as before.
2. On Chop, press H, Shift+H and Y. Check that the `auto cut` cell shows the method and the count.
3. Open each screen. Compare the hint line with the cells.

### Screens

Compare `chop-panel-main-80x26.ansi`, `chop-panel-targets-120x40.ansi` and `pads-panel-context-80x26.ansi` with the base.

Check these new frames at both sizes:

- `pads-panel-edit-80x26.ansi`, `pads-panel-edit-120x40.ansi`
- `pads-panel-mark-on-80x26.ansi`, `pads-panel-mark-on-120x40.ansi`
- `pads-panel-mark-off-80x26.ansi`, `pads-panel-mark-off-120x40.ansi`
- `pads-panel-place-on-80x26.ansi`, `pads-panel-place-on-120x40.ansi`
- `pads-panel-place-off-80x26.ansi`, `pads-panel-place-off-120x40.ansi`
- `pads-panel-erase-on-80x26.ansi`, `pads-panel-erase-on-120x40.ansi`
- `pads-panel-erase-off-80x26.ansi`, `pads-panel-erase-off-120x40.ansi`
- `chop-panel-to-pads-on-80x26.ansi`, `chop-panel-to-pads-on-120x40.ansi`
- `chop-panel-to-pads-off-80x26.ansi`, `chop-panel-to-pads-off-120x40.ansi`
- `chop-panel-manual-on-80x26.ansi`, `chop-panel-manual-on-120x40.ansi`
- `chop-panel-manual-off-80x26.ansi`, `chop-panel-manual-off-120x40.ansi`

### Renders

The change moves controls and adds no sound. It needs no new render.
