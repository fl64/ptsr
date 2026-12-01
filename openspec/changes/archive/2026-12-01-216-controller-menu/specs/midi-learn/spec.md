## MODIFIED Requirements

### Requirement: The Setup choose cell changes no binding

The Settings page SHALL show choose on P5. It SHALL act as Enter only on rows that change no binding: groups, knob response, hold time, PAD BANK preference and the Paths picker. On action, set, reset or layout rows, it SHALL change no binding and say Bindings: keyboard only (F10, Enter). The fixed SMC-PAD editor and recovery routes SHALL remain available.

#### Scenario: Choose opens a group but starts no learning
- **WHEN** the owner selects a group row on the F12 MIDI tab and presses `choose` from the SMC-PAD, and then selects an action row and presses `choose`
- **THEN** the group opens, and on the action row no learning starts and a notice says «Bindings: keyboard only (F10, Enter)»

## ADDED Requirements

### Requirement: The automatic cut amount waits for layout review

The saved Chop knob 7 role `chop.threshold` SHALL remain until the owner accepts the layout review. The review SHALL offer `chop.auto_amount` for that previous factory role. It SHALL keep a different owner role. The existing keyboard confirmation and save checks SHALL apply.

#### Scenario: The old hit threshold role waits for review
- **WHEN** the owner has the previous factory Chop knob 7 role and opens the layout review
- **THEN** the review offers the automatic cut amount, and Cancel keeps the saved threshold role
- **AND** accepting that slot saves the new amount role for the next start
- **AND** a different owner role on knob 7 is absent from the offer
