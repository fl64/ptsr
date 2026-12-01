## 1. Complete the specification

- [x] 1.1 Write the command-panel, chopping and pad-playback deltas from the layout that the owner accepted in the mockup.
- [x] 1.2 Write the deltas for the requirements that design.md lists under "Other requirements to reconcile before code". Change only the cell names, positions, routes and press counts that this layout moves. Stop and ask the owner when a requirement leaves a choice.
- [x] 1.3 Check each open question in design.md against the code. Owner choice Q1.1 resolves `cursor step`: P9 replaces `prev slice`. Check the compact work-mode view in the catalogue before completion. If a default cannot work, stop and give the owner two or three options in Russian.
- [x] 1.4 Run `task specs:check`. Commit this draft before the code. Save the accepted cursor-step choice before implementation.
- [x] 1.5 After the owner choice, check the deltas for conflicts and update `docs/VISION.md` and the affected guides before code.

## 2. Pages and labels

- [x] 2.1 Change `config/panel.toml` to the shipped action table. Accept a second page for Pads only.
- [x] 2.2 Change the screens view cells. Show the open screen in white. Remove `mixer`.
- [x] 2.3 Add the new labels to the glossary test: `auto cut`, `to pads`, `place hits`, `pads are`, `empty rows`, `mark all 16`, `folder up`, `open folder`, `prev slot`, `next slot`, `prev tab`, `next tab`, `screens`, `mark off`, `place off`, `erase off`. Remove the labels that have no cell.
- [x] 2.4 Add the layout test that compares each action page with the knob roles of the SMC-PAD profile.

## 3. P1 and page moves

- [x] 3.1 Resolve the top input state once for the P1 label and the P1 action. Use the labels of "P1 names the result of the press".
- [x] 3.2 Make P1 on an action page open the screens view. Leave P1 empty on the screens view.
- [x] 3.3 Keep LEFT and RIGHT on the panel pages. Limit them to the action pages in a work mode. Move the pad bank in the one-hit view.

## 4. One-hit operations

- [x] 4.1 Show target pad rows 2 to 4 and the control row for each one-hit operation. Include copies, swaps, files and recorded takes.
- [x] 4.2 Route device pads 5 to 16 of the command layer to the placement, without sound. Keep earlier Gate releases on their original pads. Test Preset 3 and the Hold panel profile.
- [x] 4.3 Return to the action page after a placement from the command layer.
- [x] 4.4 Make `to pads` a one-hit operation with the in-order placement rules. Keep the keyboard Assign plan and its `apply` on P4.
- [x] 4.5 Show `by hand` on P4 before the first hit of `to pads`. Open the plan by hand with the keyboard plan rules. Take targets on device pads 5 to 16 with the panel open. Show `apply` on P4, grey without a target.

## 5. Work modes

- [x] 5.1 Keep the page in `mark pads`, `place hits` and `erase hits`. Show the mode cell in white with `on`. Make the cells outside the work mode table grey, with a notice that names the exit.
- [x] 5.2 Draw the pads of the bank above the cells, with marks or steps and the caption. Check 80×26 and 120×40 in the screen catalogue.
- [x] 5.3 Make `clear pad` read the number of marked pads with a sound in mark mode.
- [x] 5.4 Say «the changes stay» in the notice when a work mode ends.

## 6. Chop

- [x] 6.1 Add the `auto cut` action and its state. Keep H, Shift+H and Y, and make them set the method that the cell shows.
- [x] 6.2 Make SMC-PAD knob 7 change the amount of the current method. Keep the question before hand cuts go.
- [x] 6.3 Remove the `cut by hits`, `fewer hits`, `equal parts`, `put on pads`, `fill pads`, `edit slice`, `norm` and `prev slice` cells. Keep `cursor step` on P9, `next slice` on P10, all keys and learn actions.

## 7. Pads and Pattern

- [x] 7.1 Remove `edit pad`, `hide pads` on the Pad page and the copies of `play mode`, `copy pad`, `pitch gate` and `reset pad` on the Edit page.
- [x] 7.2 Make the six page cells select the knob page without pad edit. Name the page under the bank row.
- [x] 7.3 Add `rec mic` as a toggle cell with the shared microphone capture action. Keep the RECORD hold.
- [x] 7.4 Put Pattern on one page. Remove the `record`, `tap`, `grid -`, `grid +` and `count-in` cells. Keep their keys, knobs and buttons.
- [x] 7.5 Add `folder up` and `open folder` on Files, `prev slot` and `next slot` on FX, `prev tab` and `next tab` on Settings.

## 8. Tests and documents

- [x] 8.1 Give each scenario of the deltas a named test. Use keyboard events and raw MIDI through the real profile for the shared scenarios.
- [x] 8.2 Add the one-hit view and the three work modes to the mode walker test in `crates/app/src/input_tests/controller_reach.rs`.
- [x] 8.3 Test the hints and the mode line after an SMC-PAD input and after a key, at 80×26 and at 120×40.
- [x] 8.4 Update the route table and the press counts in `docs/CONTROLLER-PATHS.md`. Update `docs/SMC-PAD.md`, `docs/USER-STORIES.md`, Help and the `docs/plans/` pages that name moved cells.
- [x] 8.5 Run format, Clippy, `task test:changed`, the screen catalogue comparison and `task test:fast` before the code push.

## 9. Owner checks

- [x] 9.1 Recommend a level 2 walk of 15 minutes for Pads, Chop and Pattern. Give the owner the arrow chains of proposal.md.
- [x] 9.2 Put the open physical checks in `docs/LIVE-CHECKS.md`. Include command-layer targets 5 to 16 and both PAD BANK presses while marking.
