## Context

The pad pages come from one list, `PAGES` in `crates/app/src/pads.rs`. `Tab`, `I` and `K`, the page knob, the title and the help use this list. The panel blocks in `crates/tui/src/pads.rs` have their own order. The Edit page cells are in `config/panel.toml`.

## Decisions

### The order follows how often the owner uses a page

TONE (volume and pitch) and ENV (the decay of a drum) change most often. PLAY (loop and reverse) comes next. FILTER and FX color the sound. The owner sets HIT one time. The owner put SOURCE last on 2026-12-04, because the Chop screen sets the start and the end more often than the pad edit does.

### The panel cells follow the page order

One order on the screen and on the SMC-PAD panel is easier to remember. `peak −1 dB` is a command, not a page. It moves to device pad 12, after the page cells.

### The command-panel table says `hit`

The shipped panel file says `hit`, and the screen uses `HIT`. The table said `sound`. This change makes the table agree, so backlog item 54 is complete.

### The SOURCE last scenario

The merged scenario had a stray line from a mute group scenario. The new text removes it and describes the new walk.

## Risks

- The owner's fingers know the old cell positions. The check list walks the new cells.

## Open questions

None.
