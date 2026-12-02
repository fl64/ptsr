## Context

Audit items 220.1 to 220.21 list the long and mixed texts. This change sets limits that a test can check on all texts at once. A limit in a test finds new long texts too, so the problem does not come back.

## Decisions

- The tests count limits in words. A word is a run of letters between spaces. Names in quotes, file names, pad names and numbers do not count. Arrows and `·` do not count.
- In test builds, the code that makes a notice checks its limit. Each test that makes a notice then checks it. Release builds do not check.
- The keyboard-name check looks for `Ctrl`, `Alt`, `Shift+`, `Esc`, `Enter`, `Tab`, `Backspace`, `PgUp`, `PgDn` and `F1` to `F12` as whole words. F1 is not checked: it shows both devices on purpose.
- The undo words come from `undo_words()` only. Other texts call it.
- The SMC-PAD words for a panel action come from the panel cell of that action. If the action has no cell on the screen, the text names no SMC-PAD control.
- `P<n>` is the only spelling of a device pad. While the panel is hidden, a pad hit plays a sound. So the mode line names `PAD BANK:` once before the cells, for example «PAD BANK: P4 apply · P1 cancel».
- By hand, a deaf key says «placing: P1 place off» or «placing: Esc place off». There is nothing to apply (222).
- The keyboard undo words are the key of the undo action in the current keymap. Without a key, the text says «undo».

## Not in this change

The audit items with no clear limit go to docs/BACKLOG.md. These items are:

- One word for the pattern (220.9).
- Badge names (220.11) and Pitch Gate names (220.12).
- Settings and Files words (220.14).
- Knob names (220.15) and the word "bank" (220.16).
- The safety line (220.17) and the recording shown three times (220.18).
- The letter keys with Ctrl and Alt (220.20, 220.21).

## Open questions

- Is 8 words enough for a notice? Default: 8. The test gives each longer text, and a short form replaces it.
- Do "hear as pad" and "load to pad" need shorter labels? Default: no. In a panel label, `to` and `as` do not count, so the labels and their specs stay.
- How many placed slices does a notice list? Default: up to 4. Above 4, it gives the count and the first and last pad. This keeps "Assign apply names the pads" for short plans and fits 80 columns.
