## Why

The owner puts slices on chosen pads one by one. Today each hit only plans the slice. The pads change only after a separate apply, and one Undo takes back the whole plan. The owner cannot hear the result before the apply, and must press P4 and answer a question at the end.

## What Changes

- By hand, each pad hit puts the selected slice on that pad at once and plays it.
- Each hit is one undo step. A replaced pad gets back its sound and trim.
- A hit replaces a pad with a sound without a question. Its target mark shows the sound before the hit.
- The selection moves to the next free slice. When all slices are on pads, it stays, so one slice can go on more pads.
- P1 reads `place off` and ends the placement. P4 is empty by hand.
- The keyboard Assign by hand works the same way.
- All in order does not change.

## Capabilities

### Modified Capabilities

- `chopping`: Assign by hand puts each slice at once.
- `command-panel`: The placement by hand has no apply and no plan.

## Impact

The change affects the Chop assign mode, its panel and undo. Sound, saved formats and the in-order placement stay unchanged.

## Owner Checks

- SMC-PAD (preset 3): `PAD BANK` → `to pads` → P4 `by hand` → hit P13 → hear slice 1 → turn E1 to slice 5 → hit P10 → hear it → P2 undo → P10 gets its old sound → P1 `place off`.
- Keyboard: in Chop press P, hit Q, 1, W, E. Each pad plays its slice at once. Press Ctrl+Z once and check that E gets its old sound back.
- Count the presses. 4 slices by hand take one press to open, 4 hits and one press to end.
- No new render: the slices and pads sound the same as before.
