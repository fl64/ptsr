## Context

The audit items 223.1 to 223.8 list routes that need typed text or that are long. This change gives an SMC-PAD route where a fixed choice is enough. Text input, such as a name, stays on the keyboard.

## Decisions

- The letter jump replaces typed text for the most common search: a file that starts with a known letter. The keyboard filter stays.
- Knob 3 and knob 4 on Files change the same selected pad as on Pads. The selected pad is one value for the whole program, so Pads shows the same pad after a load.
- Knob 1 stays the list on Files, as on Chop and Settings. Lists use knob 1 on all screens.
- The new project cell uses the date name of change 138. The owner can rename it later from the keyboard.
- Save, Settings and Exit stay on the Screens page. A copy on each view would put one action on different cells, which the owner rejected.

## Knob table for Files

| 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| file | letter | pad | bank | - | - | - | master |

## Not in this change

- Pad edit pages and the FX send route (223.6, 223.7) keep their routes. Change 221 gives their knobs.

- Knob 3 on Files uses the screen selector role `smc.position`, as knob 1 on Pads. On Files it selects the pad, so the knob strip names it «pad».
- The keyboard route for the letter jump is the filter line (`/`). The route test accepts the filter as the keyboard path.
- A letter jump treats folders and files as rows. The first character of the name gives the letter, without case.

## Open questions

- Which cell holds `new project` in the picker? Default: cell 1 (P13), the first free cell of the picker panel. The test finds the cell by its label.
- How does the screen show the letter? Default: a notice «letter B». A notice needs no new screen area.
