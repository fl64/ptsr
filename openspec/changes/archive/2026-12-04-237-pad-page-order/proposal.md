## Why

The pad parameter pages are in the order in which the changes added them. The owner wants an order that follows how often the owner uses each page.
The owner made these decisions on 2026-12-04:

- The page order is TONE, ENV, PLAY, FILTER, FX, HIT, SOURCE. SOURCE is last.
- The page cells of the Edit panel page use the same order.
- This change goes into the pull request of changes 235 and 236.

## What Changes

- `Tab`, `Shift+Tab`, `I` and `K`, the page knob and the panel blocks use the new order.
- The pad edit title says `EDIT · TONE ENV PLAY FILTER FX HIT SOURCE`.
- The Edit panel page has `tone`, `envelope`, `play` and `filter` on device pads 13 to 16, then `pad fx`, `hit`, `source` and `peak −1 dB` on pads 9 to 12.
- The command-panel table says `hit`, as the shipped panel file does, not `sound`.
- The knobs of each page and the parameters on each page stay unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `editing`: The page order, the page keys, the page knob and the edit title.
- `pad-playback`: The block order, the folded blocks and the Edit page cells.
- `command-panel`: The Edit row of the panel table.

## Owner Checks

Level 2, about 5 minutes.

### Keyboard

1. `PADS` → `Enter` → «EDIT · TONE ENV PLAY FILTER FX HIT SOURCE».
2. `Tab` six times → the pages go in the title order and end on SOURCE. `Tab` again → TONE.
3. `Shift+Tab` on TONE → SOURCE.

### SMC-PAD

1. `PAD BANK` → Edit page → the top row says «tone», «envelope», «play», «filter».
2. The next row says «pad fx», «hit», «source», «peak −1 dB».
3. Turn the page knob from left to right → the pages go in the title order.

### Renders

The sound stays unchanged. No new render is necessary.
The catalogue frames `renders/screens/pads-edit-*-80x26.ansi` and `renders/screens/pads-edit-*-120x40.ansi` show the new title and block order.
