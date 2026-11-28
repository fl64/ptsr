## 1. Setup line focus

- [x] 1.1 Bind `N` in `[screens.pads]` to `pattern.controls`. Open the Pattern screen with the focus from Pads and from `Alt+N` on every screen.
- [x] 1.2 Draw the focus on the setup line: the bright selected field, the `[SETUP]` badge, the short help keys. Remove the side panel.
- [x] 1.3 Keep I/K, J/L, Enter, Esc and the clear question on the four fields. L on clear shows the question.
- [x] 1.4 Show the restriction of the selected field on the detail line.
- [x] 1.5 Apply the pattern encoder context on the whole Pattern screen. Keep the `A1 setup` cell for the focus.
- [x] 1.6 Outside Step Edit, let knob 1 select the shown pad row without sound. Name the role `row` or `step`.

## 2. Tests

- [x] 2.1 Update the tests of the modified scenarios. The scenario names do not change.
- [x] 2.2 Add tests for the new scenarios "Setup line focus selects and changes a field", "Setup line focus shows its badge and keys" and "Knob 1 selects a row outside Step Edit".
- [x] 2.3 Remove the tests of the two removed side panel requirements.
- [x] 2.4 Run keyboard and raw MIDI paths for N, Alt+N, the setup cell and the knobs.
- [x] 2.5 Compare the ANSI catalogue with the base: `pads-pattern-controls-*`, `pads-pattern-overview-*`.

## 3. Documents

- [x] 3.1 Update `docs/CONTROLLER-PATHS.md` for the knob route without the setup cell.
