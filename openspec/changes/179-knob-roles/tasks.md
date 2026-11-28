## 1. Knob model

- [ ] 1.1 Pads without pad edit: knob 1 selects a pad without sound. The pad edit value knobs act on the current page.
- [ ] 1.2 Pad edit: knob 1 selects a pad. Use knobs 7, 5, 3 and 6 for the values.
- [ ] 1.3 Help: only knob 1 and knob 8 act while Help shows.
- [ ] 1.4 Knob labels: `-` for a knob without a role. Remove `swing`.
- [ ] 1.5 Layout review: add the FX return knob. Show a notice on connection when the review has changes.

## 2. Tests

- [ ] 2.1 Test "Knob 1 selects a pad without sound" with raw MIDI through the shipped profile.
- [ ] 2.2 Test "Pad knobs change the selected pad values" and "Pad edit knobs follow the screen rows".
- [ ] 2.3 Test "Knobs change nothing behind Help" on each screen.
- [ ] 2.4 Test "A knob without a role shows no name".
- [ ] 2.5 Test "The layout review offers a missing shipped role" and "A new role waits for the owner".
- [ ] 2.6 Update the tests of the scenarios that this change modifies.

## 3. Documents

- [ ] 3.1 Update the Pads and pad edit knob routes in `docs/CONTROLLER-PATHS.md`.
- [ ] 3.2 Update the pad edit pair table in `docs/plans/SMC-PAD-INTEGRATION.md`.
