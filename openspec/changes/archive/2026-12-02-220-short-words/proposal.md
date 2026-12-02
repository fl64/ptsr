## Why

The owner reads the screen while the hands play. Today many texts are full sentences. The hint line has 10 to 19 words. A notice can have 9 words or grow with the slice count. After an SMC-PAD input, 13 notices still name `Ctrl+Z`. Chop names "PAD BANK + 16" and "PAD BANK + 9" for cells that are now P8 and P4. One device pad has five spellings: `P1`, `pad 1`, `PAD BANK + 1`, `Pad B2` and `Pad bank 2`. F1 THIS SCREEN has 156 to 245 words for each screen.

## What Changes

- The hint line has at most 5 items. Each item is a control and at most 2 words.
- A notice has at most 8 words. Names and numbers are not counted. A notice that grows with a count gives the count, not a list.
- After an SMC-PAD input, the hint line, the mode line, notices and question answers name no keyboard key.
- The undo control has one source of words. After an SMC-PAD input it is `P2 undo`.
- A device pad has one spelling, `P<n>`, in all texts after an SMC-PAD input.
- Chop names the real cells of `to pads` and `by hand`. The words come from the panel, not from fixed text.
- A panel label has at most 2 words.
- F1 THIS SCREEN has at most 12 rows for each screen. A step has at most 5 words. Long details stay closed.

## Capabilities

### Modified Capabilities

- `screen-help`: Short hints, short notices, no keyboard names after SMC-PAD input, short F1 steps.
- `screen-layout`: One pad spelling in the mode line, panel labels of at most 2 words.

## Impact

The change affects texts only: hints, notices, mode line, panel labels and F1. Keys, actions, saved files and sound stay unchanged. The screen catalogue changes.

## Owner Checks

- Keyboard: On each screen, read the bottom line. Each item is a key and 1 or 2 words.
- SMC-PAD: Cut a slice, then tap `[P2]` undo. The notice says «P2 undo», not «Ctrl+Z».
- SMC-PAD: On `CHOP`, open the panel. The words for to pads and by hand name the cells that do them.
- SMC-PAD: Open a question. The mode line says «P4 yes · P1 no».
- Both: Press F1 on each screen. THIS SCREEN fits without scrolling at 120x40.
- No new render: the sound stays the same.
