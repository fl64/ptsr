## MODIFIED Requirements

### Requirement: The Setup choose cell changes no binding

The Settings page SHALL show choose on P5. It SHALL act as Enter only on rows that change no binding: groups, knob response, hold time, PAD BANK preference and the Paths picker. On action, set, reset or layout rows, it SHALL change no binding and say Bindings: keyboard only (F10, Enter). The fixed SMC-PAD editor and recovery routes SHALL remain available.

#### Scenario: Choose opens a group but starts no learning
- **WHEN** the owner selects a group row on the F12 MIDI tab and presses `choose` from the SMC-PAD, and then selects an action row and presses `choose`
- **THEN** the group opens, and on the action row no learning starts and a notice says «Bindings: keyboard only (F10, Enter)»
