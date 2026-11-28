## 1. Pattern actions view

- [x] 1.1 Replace the pattern view in `config/panel.toml`: P5 `record`, P6 `step`, P7 `erase`, P8 `tap`, P9 `grid -`, P10 `grid +`, P11 `steps / sounds`, P12 `clear`, P13 `rows`, P14 `metro`, P15 `count-in`, P16 `next hit`. Keep the grid pair.
- [x] 1.2 Bind the cells to the actions of their keys: `step` is `pattern.step_edit`, `steps / sounds` is `pattern.pads_mode`, `metro` is `metronome.toggle`. `steps / sounds` (P11) needs 176.
- [x] 1.3 Add the display cell to the panel: a name and a fixed value, no action, dim. A press lights the cell and changes nothing. The loader accepts a cell with no action.
- [ ] 1.4 Show `steps / sounds` grey outside Step Edit. A press says to open Step Edit. Needs 176: the pads mode action and Step Edit keys are not in this branch.
- [x] 1.5 Show «used» or «all» under `rows`.
- [x] 1.6 Replace the previous and next hit cells with P16 `next hit`, which goes round the hits of the cell. The Step Edit mode line names «P16 next hit» when the cell holds more than one hit. Test: "The panel selects and removes the second hit".
- [x] 1.7 Remove the setup cell. No panel cell opens the setup focus.

## 2. Knobs, buttons and words

- [x] 2.1 Set the shipped pattern roles in `config/devices/smc-pad.toml`: e1 position, e2 row, e3 bars, e4 tempo, e5 view grid, e6 record quantize, e7 strength, e8 master.
- [x] 2.2 Let knob 2 select the shown row without sound on the Pattern screen. Outside Step Edit, let knob 1 do the same. In Step Edit, let knob 1 move the step.
- [x] 2.3 Let knob 5 change the view grid one division per step. Stop at 1/64 and 1/4.
- [x] 2.4 Mark the four pairs in the knob pairs of the profile layout. Let the layout check reject a split or a reversed pair.
- [x] 2.5 Name the eight roles on the knob strip in plain words, each whole in its cell. At 80x26, name the knob 1 role on the status row.
- [x] 2.6 Keep LEFT and RIGHT on bar pages with the panel hidden, outside and inside Step Edit.
- [x] 2.7 Let the layout review offer the earlier shipped pattern roles as changes to the new roles. Keep the bindings of the owner.
- [x] 2.8 In the mode line of the setup focus, name knob 3 bars, knob 4 tempo, knob 6 quantize and knob 7 strength.
- [x] 2.9 Without a pattern after SMC-PAD input, show «No pattern · RECORD record» on the mode line. Show «RECORD makes the first pattern» on the second line.

## 3. Tests

Each test name contains the name of its scenario. Each input test runs with keyboard events and with raw MIDI through the shipped SMC-PAD profile, the profile seeding and the production dispatch.

New scenarios:
- [x] 3.1 "Pattern actions view shows its cells" (command-panel).
- [x] 3.2 "Grid cells share one row" (command-panel).
- [x] 3.3 "Steps and sounds label fits its cell" (command-panel).
- [x] 3.4 "Setup has no pattern cell" (command-panel).
- [x] 3.5 "Pattern cells match the keyboard" (command-panel).
- [ ] 3.6 "Steps and sounds waits for Step Edit" (command-panel). Needs 176: the pads mode action and Step Edit keys are not in this branch.
- [x] 3.7 "Count-in cell shows one bar and does nothing" (command-panel).
- [x] 3.8 "Knob 2 selects the row in Step Edit" (controller-reach).
- [x] 3.9 "Knobs 1 and 2 both select a row outside Step Edit" (controller-reach).
- [x] 3.10 "Pattern knob pairs share one row" (controller-reach).
- [x] 3.11 "Pattern knobs change their own values" (controller-reach).
- [x] 3.12 "View grid knob stops at the ends" (controller-reach).
- [x] 3.13 "LEFT and RIGHT move bar pages on the Pattern screen" (controller-reach).
- [ ] 3.14 "Six pattern routes take the counted presses" (controller-reach). Count the presses of each route. Needs 176: the pads mode action and Step Edit keys are not in this branch.
- [x] 3.15 "Saved pattern roles change only after a review" (controller-reach).
- [x] 3.16 "Setup values and a row clear have controller routes" (controller-reach).
- [x] 3.17 "No pattern cue names RECORD after SMC-PAD input" (screen-help).
- [ ] 3.18 "Pattern help follows the last input device" (screen-help). Needs 176: the pads mode action and Step Edit keys are not in this branch.
- [x] 3.19 "Knob strip names the pattern roles in plain words" (screen-layout).

Changed scenarios, same names:
- [x] 3.20 "Erase hits during the count-in is grey": the cells are `erase` and `step`.
- [x] 3.21 "Shipped action pages match the table": the Pattern row of the table.
- [x] 3.22 "Every state cell shows one of its states": `rows` shows «used» or «all».
- [x] 3.23 "P6 and F7 can add the first A1 step": the cell is `step`, and a pad hit adds one step.
- [x] 3.24 "Step edit names its next step and close control": the line names no hit cell.
- [x] 3.25 "A1 setup names its knobs": knobs 3, 4, 6 and 7.
- [x] 3.26 "Overview browses cells and bars with both inputs": SMC-PAD knob 1 selects the row, and LEFT and RIGHT move bar pages.

Tests of scenarios that keep their text:
- [x] 3.27 The pattern knobs moved. Turn knobs 3, 6 and 7 for bars, quantize and strength, and knob 4 for tempo. Enter Step Edit with the `step` cell. Update these tests: "A1 encoders follow the open controls on every screen", "Knob 1 selects a row outside Step Edit", "Tempo turns act only on the Pattern transport page", "SMC-PAD pads write steps in Step Edit", "Every reachable mode shows its badge" and "A1 Setup shows only applicable edit actions".
- [x] 3.28 Remove the test of "The panel selects and removes the second hit", the scenario of the removed requirement.
- [x] 3.29 The panel pair test counts one shipped pair, the grid pair.

Layout and inventory tests:
- [ ] 3.30 Add catalogue fixtures at 80x26 and 120x40. Add `pads-pattern-actions` (the Pattern actions on the Pattern screen), `pads-pattern-actions-step` (the actions in Step Edit) and `pads-pattern-knobs` (the roles on the strip and on the status row). Compare `pads-pattern-controls-*`, `pads-pattern-overview-*` and `pads-panel-*` with the base.
- [x] 3.31 In the mode walker in `crates/app/src/input_tests/controller_reach.rs`: enter Step Edit with the `step` cell and erase with the `erase` cell. Enter the setup focus with the keyboard (F5, N), because no cell opens it. Remove the setup cell case. Check the way back with device pad 1.
- [x] 3.32 In the panel label glossary test: add `step`, `steps / sounds`, `grid -`, `grid +`, `record`, `erase`, `tap`, `metro`, `rows` and `count-in`. Remove the labels that no view shows.
- [x] 3.33 In the reach test from the keyboard to the controller: `pattern.controls` uses the knob path, and `pattern.row_delete` uses `erase` with a pad hit. Add the new knob roles to the reach test from the controller to the keyboard. Add no exception to the inventory.

## 4. Documents

- [x] 4.1 Add the six pattern routes to `docs/CONTROLLER-PATHS.md` in a new section, with the press counts of the design for the keyboard and for the SMC-PAD.
- [x] 4.2 In `docs/CONTROLLER-PATHS.md`, update the rows that name `edit steps`, `erase hits`, `tap tempo`, `A1 setup`, `prev hit`, `next hit` and the pattern knobs.
- [ ] 4.3 In `docs/plans/SMC-PAD-INTEGRATION.md` section 2.5: the count-in cell is a display, and the view has no hit cells.
- [ ] 4.4 In `docs/VISION.md` section 17 and in `docs/plans/README.md`: the Pattern knob pairs, the Pattern actions without a setup cell and the cue without a pattern.
- [ ] 4.5 In `docs/LIVE-CHECKS.md`: the checks of the proposal and the six routes on the physical SMC-PAD.
- [ ] 4.6 In the PR, name open question 4 of the design: the SMC-PAD does not select one of several hits in a cell. The owner decides. No reach exception enters the inventory before that.
- [ ] 4.7 Tell the owner what is done, what to check by hand, and the walk level: a targeted walk of the six routes, 10–15 minutes. Say that no result on the physical SMC-PAD is verified.
