## 1. Review the layout

- [x] 1.1 List all 12 pages and seven operation modes in physical pad order.
- [x] 1.2 Specify the first P1 action for Help over placement, empty panels and questions.
- [ ] 1.3 Reconcile the final layout with changes 211 and 213 before runtime integration. Resolve rules for old fixed positions in the affected capabilities.

## 2. Implement the factory pages

- [ ] 2.1 Add Organize and the new factory rows. Preserve custom mappings and show the active binding.
- [ ] 2.2 Implement the dynamic P1 label and bind each label to its visible action.
- [ ] 2.3 Add the microphone toggle and linked-pad peak action to Pads. Keep each prior action available from the keyboard and SMC-PAD.
- [ ] 2.4 Wire both placement methods, trim actions and direct joins. Preserve a pending plan and earlier pad releases.
- [ ] 2.5 Update hints, the glossary and the route table. Check the keyboard and raw MIDI paths for each changed action.

## 3. Test the result

- [ ] 3.1 Cover every new scenario, test mode exit and check the 80×26 and 120×40 catalogues. Check P1 with a question or Help over another mode.
- [ ] 3.2 Test custom maps, Preset 3, hold mode and disconnection. Check the smallest grid and view changes during active audio.
- [ ] 3.3 Run format, Clippy, changed tests, screen comparisons and fast tests before the code push.
- [ ] 3.4 Run the scoped keyboard and physical controller checks with the owner.
