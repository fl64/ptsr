## Why

The owner asked that all screens look alike. An audit of the screen catalogue found six differences that the owner sees on every use:

- The screen badges have different widths, so the transport moves between screens.
- PATTERN draws its title and mode badge in its own style.
- An item in hand shows its hint on PADS and FILES only.
- A selected row has four different marks.
- Edit frames name their pages in different forms.
- Keys are spelled in several forms: `I K` and `I/K`, `Enter: edit`, `Enter/P4`.

The owner also could not tell the panel page from the knob page in the panel line «‹ Screens Pad [Edit] · SOURCE».

## What Changes

- Each screen badge has the same width and a ten-cell state slot after it, on every screen and on PATTERN. The transport badge stands in one column.
- PATTERN uses the same title: the inverse screen badge, the slot, then the badges. Its mode badge uses the pad-mode badge style, without brackets.
- Copy, swap and a file in hand show the IN HAND help group on every screen.
- A selected row starts with `▸` in cyan on every list and edit frame.
- Every edit frame title starts with `EDIT ·` and names its pages, with the open page lit. This includes Settings.
- Hints, help groups and frame footers separate alternative keys with a space, never with `/`. A key and its words have no colon. Question answer rows keep their form. A text names the controls of the last input device only.
- The panel line says `PANEL`, separates the pages with ` · `, and names the knob page at its end as `knobs SOURCE`.
- docs/ui/STYLE.md gets the rules.

## Capabilities

### Modified Capabilities

- `screen-layout`: One title row, one selection mark, one edit frame title, one key spelling, the item in hand hint and the panel line.

## Impact

The change affects drawing on all screens. Keys, actions, sound and saved formats stay unchanged.

## Owner Checks

- Both: F2 → F3 → F6 → F4 → F12 → F5. The transport «■ 120.0» stays in one column. PATTERN looks like the other screens.
- Both: on FILES, Settings, CHOP slice edit, FX and pad edit, the selected row starts with «▸».
- SMC-PAD: [P11] `copy pad` → F3 → the help shows «IN HAND … put back».
- SMC-PAD: PAD BANK → the panel line says «PANEL ‹ Screens · Pad · [Edit]» and «knobs TONE».
- Screen catalogue: run `task screens`, open `renders/screens/*-80x26.ansi` of the six screens.
- No new render: the sound stays the same.
