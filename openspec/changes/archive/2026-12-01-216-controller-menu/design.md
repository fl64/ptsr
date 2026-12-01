## Context

Change 215 is merged and archived. This change applies the corrected owner bundle to that baseline.
The source is `files (10).zip`, SHA-256 `f01504cbc4f1631c05f642916c509d5e645d57a100776960fb0a7c2506d6dd77`.
The bundle contains Markdown requirements, not application code.

The owner tested three layouts in a clickable mockup: the shipped map, the first draft of this change and the map below. The owner accepted the map below step by step. [Command panel layout](../../../docs/plans/PANEL-LAYOUT.md) gives the rules, the full tables and the press counts.

Preset 3 latches PAD BANK. The panel follows the lamp (211). The panel draws over the pad grid. These two facts caused the main problem: a command that needs a pad hit left the owner on the command layer without the pads.

## Decisions

- **Knobs change amounts. Cells select modes and start actions.** A cell does not repeat a knob role or a button tap. `rec mic` and `metro` stay as cells, because a button hold is not visible on the screen.
- **P1 goes up one level and names the result.** The order is question, Help or list, one-hit operation, work mode, action page, screens view. `cancel` appears only when the press discards something. A work mode uses `<mode> off`, because its changes are already applied. There is no save step.
- **Two kinds of pad operations.** A one-hit operation ends on the first pad hit. A work mode stays until the owner turns it off. Do not mix their screens.
- **One-hit operations use the command layer.** The panel area shows the pads. Device pads 5 to 16 place the item. The bottom row stays the control row, so pads 1 to 4 need the playing layer. The lamp stays true: the panel returns after the hit.
- **Work modes keep the page.** Positions do not move. A cell that cannot act in the mode is grey and says why. The pads of the bank stay in view above the cells, because the owner must see the marks and the steps.
- **`to pads` is a one-hit operation.** The hit pad takes slice 1 and the other slices follow in order. P4 reads `by hand` before the first hit. It opens the plan by hand, where each hit takes the next slice and P4 reads `apply`. P4 is the only free cell of that view, and its label names the result at each step. The plan has no cell that returns to the placement in order: P1 `cancel` and a new `to pads` do that.
- **The controller has no pad edit mode.** The knobs change the pad values at all times (179). The Edit page cells only select the parameter page. The keyboard keeps its edit layer.
- **LEFT and RIGHT move what the screen shows.** With action cells in view, they move the panel pages. With pads in view, they move the banks. The screens view stays the leftmost page (213).
- **One word for one result.** `clear` removes work and asks first. `erase` is only the pattern mode `erase hits`. `off` ends a work mode. `cancel` discards a pending operation.
- Keep saved owner bindings, the question answers on P1 and P4, the recovery route (183 to 185) and the Hold panel preference.

## Other requirements to reconcile before code

Task 1 writes the deltas for these requirements. Stop and ask the owner only when a requirement leaves a choice.

- `controller-reach`:
  - "The PAD BANK hold routes pad hits"
  - "The list buttons follow the current SMC-PAD mode"
  - "Controller routes keep short press paths"
  - "Pattern routes have counted presses"
  - "Browse screen action groups"
  - "Sound and Rhythm strip controls"
  - "SMC-PAD pads follow the Step Edit pads mode"

- `screen-help`: "Help explains current SMC-PAD panel roles", "A1 mode help follows the active SMC panel".
- `screen-layout`: "Panel replaces the pad grid without moving the frame", "Panel state and unavailable cells stay visible", "Panel catalogue includes its states".
- `pad-assignment`: the Assign requirements that name `put on pads`, `fill pads` or the method cell.
- `midi-learn`: "The Setup choose cell changes no binding" (the cell is `choose` on the `settings` screen cell route).
- `recording`: the requirements that name the `record output` cell.

The first `auto cut` uses By hits at -6 dB, as H does. Equal starts at 2 parts.
Knob 7 starts from the unset hit threshold and uses the existing 6 dB hit steps.
One Undo restores the cuts and method before a continuous knob turn.

## Open questions

Questions 1 to 10 record defaults or resolved choices.

1. View cells `pad grid`, `wave / rhythm`, `pin wave` and `empty rows`: they change the picture only. Default: keep them.
2. Resolved by owner choice Q1.1: keep `next slice` and replace `prev slice` with `cursor step`. Knob 1 also selects the slice under the cursor.
3. `tap tempo` has no cell. Default: knob 4 sets the tempo, and Alt+B stays.
4. Bar moves have no cell. Default: LEFT and RIGHT with the panel closed, as now.
5. Resolved on 2026-11-30: placement by hand uses P4 `by hand` in `to pads`. A keyboard-only route contradicts the controller goal.
6. The work mode view uses four pad lines, one caption line and four cell rows at 80×26. Each cell row has two text lines for its label and state. The offline drawing test fits these 13 lines in the grid area. Check the same view in the catalogue.
7. The recovery entry uses P4 on an idle work screen, but P4 shows no label there. Default: keep the route unchanged.
8. P1 `screens` and LEFT give the same result on the first action page. Default: keep both. P1 is the short route from the Edit page.
9. A keyboard map that mirrors the panel (the right 4×4 key block as the 16 cells) is a separate change. This change keeps all keys.

10. Resolved by owner choice Q1.1: `cursor step` replaces `prev slice` on P9 of the single Chop page.
Knob 1 or `next slice` selects a slice. The keyboard keeps both slice directions and its cursor-step control.
A second Chop page and a keyboard-only exception for cursor step are outside this choice.

## Scope and verification

Use the existing action dispatch, placement plans, cut algorithms and page renderer.
Do not replace the input system or change project, profile or sample file formats.
Do not change the audio callback or add a dependency.
Keep the stationary Cut here cursor behavior from change 215.
Keep all page names in the header, including pages beyond the immediate neighbors.

The source profile gives knobs 3 and 4 direct slice-bound roles without an edit-mode condition.
Thus removal of the controller edit-entry cell does not remove bound editing.
Pad Peak -1 dB keeps the selected-slice matching rule, including while pads are marked.
Marks do not give normalization a new target scope.

### State boundaries

| Situation | Required result | Status | Check |
| --- | --- | --- | --- |
| A Gate press precedes a target operation, then its release arrives after a bank move | Release the original voice once | Preserve | Raw MIDI through the real profile |
| Another controller sends a command during target choice | Preserve the panel owner and pending item | Preserve | Two-connection dispatch test |
| A copy reaches an occupied or loading target | Keep the existing question or refusal and preserve data | Preserve | Placement state and undo test |
| A To pads question is declined | Keep every pad and end the one-hit operation | Support now | Raw MIDI P1 and unchanged target snapshots |
| A manual plan has no target | Dim Apply and retain the plan after a refusal | Support now | P4 with no target at both sizes |
| A work mode ends after edits | Keep edits and drop only the mode or marks | Support now | P1, mode cell and undo tests |
| A work mode shares the grid with a long label at 80x26 | Show all pads, cells, states and the exit | Verified offline | 558 catalogue frames, 22 new frames at both sizes, visual check of work modes |
| Saved cells override factory labels | Keep the logical action, correct label and refusal | Preserve | Learned-map routing tests |
| A preview runs while Cut here acts | Cut at the stationary cursor and keep preview running | Preserve | Existing cursor regression tests |
| Cursor step must remain available from the controller | Put cursor step on P9 and retain next slice on P10 | Support now | Raw MIDI through the real profile |
| A queued absolute amount event reaches Help, a question or a placement plan | Keep the cuts, amount and open view | Verified offline | Raw X-Session CC through the saved amount role, with a control run for each method |

Physical pad timing and listening remain owner checks. They are not inferred from offline tests.
