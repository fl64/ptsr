## Why

The SMC-PAD knobs follow different rules on different screens. On Pads without pad edit, bank 1 knobs 1–7 do nothing, but the keyboard changes the selected pad values there. In pad edit, knob 1 changes a value on some pages. Some knobs act behind the open Help. An existing saved map does not get the FX return knob of change 111. The pattern setup strip names `swing`, which the program does not have.

## What Changes

- One knob rule on every screen: knob 1 selects, knobs 2–7 change values in screen order, knob 8 changes master volume.
- On Pads without pad edit, knob 1 selects the next or previous pad without sound. The value knobs of pad edit also act there.
- In pad edit, knob 1 selects the pad. The page values use knobs 7, 5, 3 and 6, from top to bottom.
- While Help shows, only knob 1 (recipe selection) and knob 8 (master) act.
- The SMC-PAD layout review proposes shipped roles that a saved map does not have, for example the FX return knob. A notice names the review when it has changes. The owner accepts or keeps each role.
- A knob without a role shows the dim `-` label. The `swing` label goes away.
- Chop, Chop Assign, Files, FX, Settings, the pickers and the Pattern screen keep their knob roles.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- controller-reach: Pads and pad edit knobs, Help input and knob labels.
- input-devices: the layout review of an existing SMC-PAD map.

## How to check

Use the SMC-PAD at 80x26 and 120x40.

### Keyboard

The keyboard does not change. Use J and L on Pads to compare the values that the knobs change.

### SMC-PAD

1. `PADS` → turn knob 1 → the selected pad moves without sound.
2. Turn knob 7 → «volume» of the selected pad changes. Turn knobs 5, 3 and 6 → the other page values change.
3. `[P9]` edit pad → turn knob 1 → the pad changes. Knob 6 changes the fourth value on ENV and SOUND.
4. Open F1 → turn knobs 2–7 → nothing changes behind Help. Knob 1 selects a recipe. Knob 8 changes master.
5. Use a saved map from before change 111. Connect → a notice names the layout review.
6. F12 MIDI → «SMC-PAD layout review» → accept «FX return» → `FX` → knob 5 changes the return.
7. Open pattern setup → knob 6 shows `-`.

### Sound

The change does not change sound processing. It needs no new render.
