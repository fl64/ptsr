## 1. Help tabs

- [ ] 1.1 Add the `THIS SCREEN` tab and open F1 on it. Keep the tab order `THIS SCREEN`, `KEYS`, `CONTROLLER`, `MESSAGES`.
- [ ] 1.2 Add the recipe data for the sets in the design. Draw each step with the effective keys or, after an SMC-PAD input, the SMC-PAD route.
- [ ] 1.3 Add the `more` line: Up/Down and knob 1 select a recipe, Enter and P4 open or close it, F1 opens with all lines closed.
- [ ] 1.4 Replace the Help tab with `KEYS`: current screen keys first, then global keys, in the task groups. Move undo and redo to the global EDIT group and tap tempo to the Pattern keys. Move the Pitch Gate paragraph to its `more` line.

## 2. Tests

- [ ] 2.1 Test "F1 opens on the tasks of the current screen" and "Recipes follow the effective bindings".
- [ ] 2.2 Test "Recipes name SMC-PAD controls after a controller input" with raw MIDI through the shipped profile.
- [ ] 2.3 Test "Pitch Gate details open under its recipe" with keyboard and raw MIDI.
- [ ] 2.4 Test "Undo and tap tempo sit in their task groups" and "Keys tab uses two columns at 120 columns".
- [ ] 2.5 Test "Every current action appears in F1" and "No action appears under another screen".
- [ ] 2.6 Test "Catalogue covers help tasks and keys". Add the fixtures `pads-help-keys`, `pads-pattern-help` and `pads-pattern-help-keys` at 80x26 and 120x40 beside `pads-help`.
- [ ] 2.7 Update the tests of the modified scenarios: grouped help, message history, stable window, view lifecycle, page controls, controller tab and Pitch Gate help.

## 3. Documents

- [ ] 3.1 Update `docs/USER-STORIES.md` and `docs/CONTROLLER-PATHS.md` where they name the F1 tabs.
