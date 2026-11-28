## 1. Step input

- [x] 1.1 Open Step Edit with Enter on the Pattern screen. Keep F7 for one release with the moved-key notice.
- [x] 1.2 Add the pads = steps mode as the default and the `pattern.pads_mode` action on Tab.
- [x] 1.3 Map the 16 keyboard and SMC-PAD pads to the first 16 cells of the page. Add one step with the hit velocity and play it once. Remove one step silently.
- [x] 1.4 Give the resolved Pads actions their Pattern screen meaning: step, row, bar page, coarser view, delete and Step Edit.
- [x] 1.5 Bind Y and Ctrl+Backspace in `config/keymap.toml`. Add `pattern.row_delete` with its question.
- [x] 1.6 Show moved-key notices for Alt+E, Alt+N, Alt+Up, Alt+Down, Alt+Z and F7 unless the owner keymap binds them.
- [x] 1.7 Use one time-ordered history for Ctrl+Z and Ctrl+Y on the Pattern screen. Name the newer edit in a refusal.
- [x] 1.8 Show the pads mode badge and the pad keys over the steps.

## 2. Tests

- [x] 2.1 Add keyboard and raw MIDI tests. Name each test after its scenario:
  - «Four kicks need four pad hits», «Pads as steps keep the hit velocity» and «Pads as steps follow fine and short pages».
  - «Pads mode switch keeps the pattern», «Backspace deletes one hit at the cursor» and «Clear a row after a question».
  - «One Undo history covers passes and steps», «Pattern screen keys act with the right hand» and «Pattern screen keys follow owner bindings».
  - «Old pattern keys act and name the new key», «Owner bindings hide the moved-key notice» and «Tab switches the pads mode in Step Edit».
  - «Step Edit badge and pad keys show the pads mode», «Step Edit help follows the pads mode» and «SMC-PAD pads write steps in Step Edit».
- [x] 2.2 Update the tests of the modified scenarios: entry keys, contextual keys, view keys, the pads = sounds add and row target, and the selected position.
- [x] 2.3 Offline render test «Pads as steps beat plays on its steps» with `renders/176-pattern-steps.wav` and the automatic checks.
- [x] 2.4 Catalogue fixtures at 80x26 and 120x40: `pads-pattern-step-steps`, `pads-pattern-step-sounds` and `pads-pattern-step-fine-page`.
- [x] 2.5 Add pads = steps and pads = sounds to the mode walker in `crates/app/src/input_tests/controller_reach.rs`.
- [x] 2.6 Add the keymap consistency entries: `pattern.row_delete` ends in `delete`. Tab in Step Edit selects the pads mode group.

## 3. Documents

- [ ] 3.1 (change 177 writes these routes in the same PR) Add the routes «write four kicks» and «delete a hit» for the keyboard and the SMC-PAD to `docs/CONTROLLER-PATHS.md` with press counts.
- [x] 3.2 Update `docs/VISION.md` section 12 for pads = steps.
