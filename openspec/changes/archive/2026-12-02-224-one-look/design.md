## Context

The audit compared `renders/screens/*.ansi` with docs/ui/STYLE.md and docs/plans/VISUAL.md. The common title function is `title` in `crates/tui/src/widgets.rs`. Each screen builds its fixed badge spans itself.

## Decisions

- Screen badge width: 14 cells, the width of ` F12 SETTINGS `. The name stays left in the badge. The state slot is 10 cells, as on PADS and CHOP. A blank slot uses the background.
- PATTERN keeps its own status text (state, length, page). The text follows the badges in muted color.
- Selection mark: `▸` and cyan bold for the selected row. Rows without selection start with a space. A list does not use an inverse bar any more.
- Edit frame title: `EDIT ·`, then the page names, the open page inverse magenta. Settings names AUDIO INPUT MIDI PATHS as pages.
- Key spelling: the keymap names for keys, the uppercase names for SMC-PAD buttons, `P<n>` for device pads, `E<n>` for knobs. Alternatives use a space. A text that names both devices picks the last input device.
- The rows of a value block keep their own labels. Row numbers and block widths stay as they are. They can be a later change.
- The question answer rows (`Enter: replace · Esc: keep`) keep the colon form of VISUAL.md 2.8.

## Not in this change

- Badge order of ASK and transport, the empty pad glyph, and overlap of the question box with the pad panel. The audit classed them as rare or cosmetic.

## Open questions

- Must a list keep an inverse bar for the selected row on FILES? Default: no, `▸` and cyan as on every list.
- The pad panel is 38 cells wide at 120×40. `EDIT ·` and the six pages need 40 cells. Default: the pad edit frame drops `EDIT ·`, and the screen title badge shows EDIT. Other option: shorter page names or a wider panel.
