## Context

Changes 174 to 176 made the Pattern screen, the setup line and the step input. The owner reviewed the SMC-PAD model of the pattern track on 2026-11-27 (`docs/plans/SMC-PAD-INTEGRATION.md`, section 2.5).
This change applies that model to the shipped panel file, to the shipped SMC-PAD profile and to the words on the screen.

## Process decisions

- The owner approved one PR for 175–179 (175–178 on 2026-11-27, 179 joined on 2026-11-28).
- Batches are checked by the owner later (2026-11-28). No change of the batch waits for an acceptance before the next change starts.

## Decisions

### The Pattern actions view

| Device pads | Cells |
| --- | --- |
| P5–P8 | `record`, `step`, `erase`, `tap` |
| P9–P12 | `grid -`, `grid +`, `steps / sounds`, `clear` |
| P13–P16 | `rows`, `metro`, `count-in`, `next hit` |

A cell that keeps its action keeps its device pad: `record`, `step`, `erase`, `tap`, the grid pair, `clear` and `rows` stay where they are.
The new cells take the cells that the list frees: P11 (`A1 setup`), P14 and P15 (`prev hit`, `next hit`). `next hit` moves to P16 and goes round from the last hit to the first, so one cell replaces two.
Reason: the hand of the owner finds the old places, and `grid -` and `grid +` stay on one row with the lower role on the left.

The view has no setup cell. The knobs change the setup values on the whole Pattern screen (175).

`clear` keeps the action of `clear A1`: it clears the pattern after a question. It does not clear one row.
The row clear of change 176 (Ctrl+Backspace) has the shared path `erase` and a hit on the pad of that row.

`steps / sounds` acts only in Step Edit. Outside Step Edit the cell is grey and a press says to open Step Edit, as the hit cells do today.

### The count-in cell is a display

Decision: `count-in` is a display cell. It shows «count-in» and «1 bar». A press runs no action.

Reason: the owner decided on 2026-11-28 that the count-in stays one bar and only shows.
The count-in has no keyboard action. The setup line shows `count-in 1 bar` and does not change it, and `config/keymap.toml` has no count-in action.
So the reach rule stays true without an exception:

- No keyboard action needs a controller path for the count-in.
- The display cell has no action, so no controller action needs a key.

The plan says that the count-in "has a keyboard path on the setup line". That was true before the decision of 2026-11-27 and is stale now.

Rejected option: no count-in cell and a reach exception. It gives the owner no count-in on the panel. An exception also has nothing to record, because no keyboard action exists.

A display cell is a new kind of cell. It is not one of the four looks of an action cell, and it is not an empty cell, because it shows text. It uses the dim color.

### Knob pairs

| Physical row | Left knob | Right knob |
| --- | --- | --- |
| Top | 7 strength | 8 master |
| Third | 5 view grid | 6 record quantize |
| Second | 3 bars | 4 tempo |
| Bottom | 1 step position | 2 row |

The shipped profile gets these roles in `[screens.pattern]`. Each pair gets an entry in the knob pairs of the profile layout, so the layout check rejects a split or a reversed pair.

### Knob 1 and knob 2

- In Step Edit, knob 1 moves the step and knob 2 selects the row (owner default, 2026-11-27).
- Outside Step Edit, knob 1 selects the row (175). Default: knob 2 selects the row there too, so the two knobs do not differ outside Step Edit.
- The row knobs move through the shown rows: the pads with visible hits and the selected pad, in bank order. A pad without hits becomes a shown row when the owner hits that pad.
- Knob 5 changes the view grid one division per step. A step to the right makes the grid finer. The view stops at 1/64 and 1/4.
- The two new roles are shipped roles of the profile. They add no action to MIDI learn.

### The knob strip names plain roles

The strip uses one plain word for each role: `step`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength`, `master`.
Today the strip cuts a role to six cells, so `quantize` and `strength` do not fit. The strip keeps its width of 40 cells. A cell takes the width of its name and two spaces. The longest row has knobs 7 and 8 with the name of bank 2. It takes 39 cells.
At 80x26 the Pattern screen has no strip. Its status row names the knob 1 role with the same word (175).

### Routes that the cell list leaves out

Three keyboard actions have no panel cell after this change. Two keep a controller route, so the reach rule stays true and no exception enters the inventory.

| Keyboard action | Why there is no cell | Controller route |
| --- | --- | --- |
| Setup focus (N) | The owner decided that the knobs change the setup | Knobs 3 to 7 |
| Row clear (Ctrl+Backspace) | One `clear` cell, and it clears the pattern | `erase`, then a hit on the pad of that row |
| One of several hits in a cell (Up, Down) | One `next hit` cell goes round the hits | P16 `next hit` |

### Saved SMC-PAD maps

A profile that the program seeded before keeps its saved pattern group. The layout review offers the earlier shipped roles as changes to the new roles (F12 MIDI, `SMC-PAD layout review`).
The owner's own bindings stay. The earlier roles act until the owner accepts.

### Cues that named the setup cell

The mode line without a pattern said «No A1 · PAD BANK + P11 setup». After SMC-PAD input it now names RECORD. RECORD makes the pattern, and P1 during the count-in keeps it empty.
The Step Edit mode line no longer says «P14/P15 pick». The mode line of the setup focus names the new knob numbers.

### Six routes

Start on `PATTERN` with a kick on pad 1 and a snare on pad 2. Pad hits are separate. A knob turn counts as zero.
The SMC-PAD counts are for PAD BANK held. `docs/CONTROLLER-PATHS.md` also gives the counts for a visible panel and for a reveal.

| Route | Keyboard | SMC-PAD |
| --- | --- | --- |
| Record a beat | Ctrl+R, hit pads, Ctrl+R (2) | RECORD, hit pads, RECORD (2) |
| Write four kicks | Enter, 1 3 Q E, Enter (2) | PAD BANK + P6 `step`, release, P13 P15 P9 P11, PAD BANK + P1 (4) |
| Add a ghost snare | 2, Enter, W, Enter (2) | P14, PAD BANK + P6 `step`, release, P10 soft, PAD BANK + P1 (4) |
| Delete a hit | Enter, W, Enter (2) | PAD BANK + P6 `step`, release, P10, PAD BANK + P1 (4) |
| Change the length | N, L, Esc (3) | Knob 3 (0) |
| Tap the tempo | B, B (2) | PAD BANK, P8 `tap`, P8 `tap` (3) |

The keyboard writes the ghost snare at the default velocity. The SMC-PAD writes it at the velocity of the hit.

### What this change does not do

- It does not change a keyboard key. One requirement of the keyboard specification says that SMC-PAD knob 1 moves cells. This change aligns it with 175, with 176 and with this model.
- It does not change sound, patterns or saved data.
- It does not add a state under `metro`, `erase`, `step` or `steps / sounds`. The header badge and the mode line show these modes.

## Open questions

1. Outside Step Edit, do knobs 1 and 2 both select the row? Default: yes, both select the row and do not differ there.
2. In Step Edit with pads = sounds, what does knob 2 do? Default: it selects the row, as in pads = steps.
3. What does `clear` clear? Default: the pattern, after a question. A row clear uses `erase` and a hit on the pad of that row.
4. How does the SMC-PAD select one of several hits in a cell? Default: P16 `next hit` goes round the hits of the cell. Without it the keyboard Up and Down would have no controller path, and the reach rule permits no exception without the owner.
5. Do `metro`, `erase`, `step` and `steps / sounds` show their state under the label? Default: no.
6. Do the new cells take the freed cells P11, P14 and P15? Default: yes, so that no other cell moves.
7. Do the row and view grid knobs need an entry in MIDI learn? Default: no, they are shipped roles of the profile.
