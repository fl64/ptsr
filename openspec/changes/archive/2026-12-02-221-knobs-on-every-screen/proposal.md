## Why

The SMC-PAD has 8 knobs in two banks. Many knobs do nothing on a screen, and the strip shows `-` for them. With the PAD BANK lamp on, knobs 1 to 7 do nothing on every screen. On FX, the rows have numbers 1 to 4, but knobs 2 to 5 change them.

## What Changes

- Bank 2 knobs 1 to 7 do the same as bank 1, so a knob does the same with the lamp on or off.
- Each knob with a role changes an item that the screen shows. A test checks this on each screen and mode.
- Pads and pad edit: knob 2 selects the edit page, and knob 4 selects the bank.
- FX: knobs 7, 5, 3 and 6 change rows 1 to 4 from top to bottom, as in pad edit. Knob 2 selects the slot.
- Settings: knob 3 selects the tab.
- Files gets its knob roles in change 223, together with the target pad.

## Capabilities

### Modified Capabilities

- `controller-reach`: Knob roles of both banks on each screen.

## Impact

The change affects the SMC-PAD profile, the knob strip and Controller Help. Sound and saved formats stay unchanged.

## Owner Checks

- SMC-PAD: On Pads, turn knob 2 and knob 4. Check the page line and the bank row.
- SMC-PAD: Tap PAD BANK. Turn knob 1 on Pads, Chop and Pattern. It does the same as with the lamp off.
- SMC-PAD: On FX, turn knobs 7, 5, 3 and 6. Rows 1 to 4 change from top to bottom.
- SMC-PAD: On Settings, turn knob 3. The tab changes.
- No new render: the sound stays the same.
