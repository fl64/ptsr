## Context

`PAGES` in `crates/app/src/pads.rs` lists the pad edit pages. The page knobs 7, 5, 3 and 6 turn rows 1 to 4. On the device, knobs 5 and 6 are one row, and knob 7 is beside master on the top row.

## Decisions

- TONE row order: volume, pitch, pan, fine tune. Volume stays on knob 7 beside master. Pitch and fine tune are on knobs 5 and 6, one row.
- HIT row order: velocity, curve, mute group, on knobs 7, 5 and 3.
- The page name is HIT and the cell label is `hit`. The action keeps the name `edit.page_sound`, because saved keymaps, profiles and panel files can name it.
- The one-cent step moves with fine tune to knob 6.

- The owner asked to fold the blocks that the knobs do not change and to light the active block (2026-12-02). The block of the picked parameter is open with the pad edit open or closed, because the page knobs act in both states (179).

## Open questions

None.
