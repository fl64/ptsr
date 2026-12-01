# Command panel layout

This plan describes the factory layout from change 216 and the Roll mode from change 217.
The requirements are in the main specs and the active OpenSpec change.
The owner accepted the base layout on 2026-11-30. The physical walk is still open.

## Rules

1. Knobs change amounts. Cells select modes and start actions. A cell does not repeat a knob or a button tap. A cell can repeat a button hold, because the screen does not show a hold.
2. Device pad 1 goes up one level. Its label names the result: `no`, `close`, `cancel`, `mark off`, `place off`, `erase off`, `roll off` or `screens`. `cancel` appears only when the press discards a pending operation.
3. Changes apply at once. There is no save step. To leave a mode keeps the changes. P2 undo brings the old state back.
4. A one-hit operation shows the pads. Device pads 5 to 16 take the hit with the panel open. The hit ends the operation and the panel returns.
5. A work mode keeps the page and its framed cells in their rows. Its cell is white with `on`. A cell that cannot act in the mode is grey. The pad grid shows the marks, steps or held pads when the panel closes.
6. Each screen has one action page. Only Pads has a second page. LEFT and RIGHT move what the panel area shows: panel pages or pad banks.
7. One row holds the cells of one task. A cell that removes work is last in its row and orange. Its label names the object: `clear 12 pads`.
8. A grey cell says why and what to do first. An empty cell does nothing.

## Pages

Read each row from left to right in the order printed on the controller. A dash is an empty cell. The bottom row is `P1 · undo · redo · P4` on every page.

| Page | P13–P16 | P9–P12 | P5–P8 |
| --- | --- | --- | --- |
| Screens | pads · chop · pattern · fx | files · project · save · — | settings · help · — · exit |
| Pads: Pad | chop pad · — · rec mic · rec output | play mode · pitch gate · copy pad · swap pads | mark pads · mark all 16 · roll · clear pad |
| Pads: Edit | tone · sound · envelope · filter | pad fx · source · peak −1 dB · — | pad grid · wave / rhythm · pin wave · — |
| Chop | auto cut · trim silence · hear as pad · clear cuts | cursor step · next slice · play range · loop | cut here · join left · join right · to pads |
| Pattern | metro · — · — · — | pads are · next hit · empty rows · — | place hits · `erase hits` · roll · clear pattern |
| Files | folder up · open folder · star folder · — | listen · — · — · — | load to pad · take file · chop file · — |
| FX | prev slot · next slot · — · — | — · — · — · — | mute return · — · — · — |
| Settings | prev tab · next tab · — · — | — · — · — · — | choose · — · — · — |

The rows of Chop are the whole sample, listening, and the selected slice. The rows of the Pad page are the sound source, the selected pad, and several pads.
The owner chose `cursor step` instead of `prev slice` on P9. Select a slice with knob 1 or `next slice`.

## Operations and modes

| State | Panel area with the panel open | P1 | P4 |
| --- | --- | --- | --- |
| Copy, swap, file or take in hand | Pads of rows 2 to 4, which take the hit | cancel | — |
| `to pads` before the first hit | Pads of rows 2 to 4. One hit places all slices in order | cancel | by hand |
| `to pads` by hand | Pads of rows 2 to 4. Each hit takes the next slice | cancel | apply |
| `mark pads` | The framed cells of the Pad or Edit page | mark off | — |
| `place hits` | The framed cells of the Pattern page | place off | — |
| `erase hits` | The framed cells of the Pattern page | `erase off` | — |
| `roll` | The framed cells of the Pad or Pattern page | roll off | — |
| Question | Only the answers | no | yes |
| Help | P5 up · P6 down, LEFT and RIGHT for tabs | close | — |
| Project or folder list | Knob 1 moves | close | open |

Learning, the SMC-PAD map editor, text entry and the recovery entry keep their current cells.

Roll temporarily uses bank 1 knob 7 for the rate. The other knobs keep their roles.
The rate affects all held sounds. Release ends the roll and preserves the original sounds.
An A1 recording pass records each roll hit as an ordinary hit.

## Routes

The counts start with the panel open on the first page of the screen. A knob turn counts as zero.

| Task | Route | Presses |
| --- | --- | --- |
| Change the play mode of all pads of a bank | `mark all 16` → `play mode` → `mark off` | 3 |
| Change three pads | `mark pads` → PAD BANK → three hits → PAD BANK → `play mode` → `mark off` | 8 |
| Copy a pad to a pad of rows 2 to 4 | `copy pad` → hit | 2 |
| Copy a pad to a pad of the bottom row | `copy pad` → PAD BANK → hit | 3 |
| Cut a break and put it on pads | knob 7 → `to pads` → hit | 2 |
| Put three slices on pads by hand | `to pads` → P4 `by hand` → three hits → P4 `apply` | 6 |
| Change the cut method | `auto cut` | 1 |
| Load a file from a folder | `open folder` → knob 1 → `load to pad` | 2 |
| Change the filter of all pads of a bank | `mark all 16` → RIGHT → `filter` → knobs → `mark off` | 4 |
| Place four kicks | `place hits` → PAD BANK → four hits → PAD BANK → `place off` | 8 |
| Open another screen | `screens` → screen cell | 2 |

## What left the panel

| Cell | Control now |
| --- | --- |
| cut by hits, fewer hits, equal parts | `auto cut` and knob 7 |
| trim start, trim end, reset trim | Knobs 5 and 6 |
| grid −, grid + | Knob 5 on Pattern |
| tap | Knob 4 on Pattern, Alt+B |
| record | RECORD |
| count-in | The recording status line |
| edit pad | RIGHT to the Edit page |
| put on pads, fill pads, the method cell | `to pads`, then P4 `by hand` for a plan by hand |
| edit slice, norm | Keyboard. `peak −1 dB` is on the Edit page of Pads |
| prev slice | Knob 1. `next slice` stays on P10 |
| mixer | No screen exists |

## Open points

See the open questions in the design of change 216. A keyboard map that mirrors the panel is a separate change.
