## Context

Change 174 made F5 the Pattern screen. Change 175 put the setup on the setup line.
Step Edit still works as change 98a made it: the time cursor selects a column and a pad changes its own hit there.

## Process decisions

- The owner runs changes 174–178 as one batch without acceptance between them (2026-11-27).
- The owner approved one PR for changes 175–178 (2026-11-27). Each change keeps its own specifications, tests and commits.
- The owner checks the batch later (2026-11-28).

## Decisions

### Pads mode

Step Edit opens in pads = steps. The 16 pads are the steps of the selected row on the visible page. They follow the order of the pad grid:
`1 2 3 4` are steps 1–4 and `Q W E R` are steps 5–8. `A S D F` are steps 9–12 and `Z X C V` are steps 13–16.
The SMC-PAD playing pads follow the same screen pad numbers.

A page with more than 16 cells maps the pads to its first 16 cells. U/O and LEFT/RIGHT move the page.
A page with fewer than 16 cells leaves the extra pads without a step. They do nothing and make no sound.

A new step uses the first tick of its cell and the received velocity, as a pads = sounds edit does. A new step plays the row's pad once.
A removal is silent. When a cell holds several hits of the row, a pad hit removes the selected event, as in pads = sounds.

`Tab` switches to pads = sounds. The mode stays for the next Step Edit until the project changes.
Rule 3 of `KEYMAP-CLEANUP.md` gives `Tab` the next page or group. Here the pads mode is the group of Step Edit, so `Tab` keeps that role.

### Keys

The Pattern screen is a Pads mode inside the program (174). Its keys come from `[screens.pads]` and the global section.
The Pattern screen gives the resolved Pads actions their Pattern meaning, as the overview already does for J/L:

| Resolved action | Pads key | Pattern screen meaning |
|---|---|---|
| `edit.value_dec` / `edit.value_inc` | J / L | step left / right |
| `edit.param_prev` / `edit.param_next` | I / K | row up / down |
| `bank.prev` / `bank.next` | U / O | previous / next bar page |
| `pad.mode_next` | H | coarser view |
| `pad.clear` | Backspace | delete the hit at the cursor |
| `pad.edit` | Enter | Step Edit on / off |

New bindings in `[screens.pads]`: `Y = "pattern.view_next"`, `"Ctrl+Backspace" = "pattern.row_delete"`,
`Tab = "pattern.pads_mode"` stays screen-local through the Pattern screen. `pattern.row_delete` ends in `delete`,
so keymap rule 2 holds with `marker.delete` on Chop.
An owner binding moves the Pattern meaning with the action. `none` removes it.

Up/Down select an event in a cell with several hits of the selected row, because I/K now select the row.

### Old keys

Alt+E, Alt+N, Alt+Up, Alt+Down, Alt+Z and F7 keep their action for one release.
After the action, the notice row names the new key, for example `· step edit moved to Enter`. An action that shows its own result keeps that notice.
A key that the owner's `keymap.toml` binds shows no notice.

### One Undo

Common history already holds passes and step edits. On the Pattern screen, Ctrl+Z and Ctrl+Y use that history in time order.
The rule that a pattern Undo does not cross a newer structural edit stays. The refusal names the newer edit.
Chop keeps its local Undo outside the Pattern screen.

### Render

`renders/176-pattern-steps.wav` renders a one-bar beat at 120 BPM. The test writes it only through pads = steps.
The kicks are loud, the hats are soft and medium and the snare is medium. The render checks finite samples, no clipping, onsets within one sample and no clicks.
The test uses generated sounds.

## Open questions

- Should pads = sounds stay the mode after the project changes? Default: no, Step Edit opens in pads = steps after a project change.
- Should the extra pads on a page with fewer than 16 cells show a dim mark? Default: no mark, the beat row shows only the used keys.

## B stays off the left half

The owner task named B for tap tempo. The repository rule "No command on the left half"
(test `no_command_on_the_left_half`) counts B as a left-half key. Tap tempo stays on Alt+B
with no moved-key notice. Open question: the owner can pick another right-hand key later.
