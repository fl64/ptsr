## Context

The SMC-PAD has 8 physical knobs. PAD BANK selects a second bank, and the profile names its knobs f1 to f8. The docs and the specs describe "knob 8 in each bank". Only f8 had a role (master).

## Decisions

- Bank 2 repeats bank 1. On preset 3, PAD BANK also opens the panel. Other roles in bank 2 would give a knob two meanings that depend on the lamp. The owner rejected such special cases.
- This reverses the decision of change 126 ("Bank 2 has only the master role"). The owner approved the mirror on 2026-12-02. The delta removes that requirement.
- A saved map keeps its roles. The F12 MIDI SMC-PAD layout review proposes the new roles, and the owner accepts them there. The review update has no undo.
- The FX return moves from knob 5 to knob 6, the knob of row 4. The review offers it on knob 6.
- If the device has no second knob bank, bank 2 never arrives, and nothing breaks.
- Screen rows map to knobs 7, 5, 3 and 6 from top to bottom, as in pad edit. FX follows the same rule.

## Knob table after the change

| Screen | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pads, pad edit | pad | page | row 3 | bank | row 2 | row 4 | row 1 | master |
| Chop | cursor | zoom | slice start | slice end | trim start | trim end | amount | master |
| Pattern | step | row | bars | tempo | grid | quantize | strength | master |
| FX | param | slot | row 3 | - | row 2 | row 4 | row 1 | master |
| Settings | row | value | tab | - | - | - | - | master |
| Files | file | change 223 | change 223 | change 223 | change 223 | change 223 | change 223 | master |

A `-` cell has no other item on that screen that a knob can change.

## Open questions

- Does PAD BANK switch the knob bank on the owner's device? Default: bank 2 repeats bank 1. This is correct in both cases. The owner can check in F12 MIDI: turn knob 1 with the lamp off and on.
