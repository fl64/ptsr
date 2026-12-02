## ADDED Requirements

### Requirement: A knob jumps to a letter

On Files, knob 2 of the SMC-PAD SHALL move the selection to the first row with the next or previous first letter in the list. Letters with no row SHALL be skipped. A notice SHALL show the letter, for example «letter B». The preview SHALL follow the selection. The keyboard filter SHALL stay.

#### Scenario: Knob 2 jumps to a letter
- **WHEN** Files lists `amen.wav`, `bass.wav`, `bell.wav` and `drum.wav`, `amen.wav` is selected, and the owner turns knob 2 one step forward
- **THEN** `bass.wav` is selected and the notice shows «letter B»
- **AND** one more step forward selects `drum.wav`

### Requirement: Files selects the target pad

On Files, knob 3 of the SMC-PAD SHALL select the target pad and knob 4 SHALL select its bank. These SHALL change the same selected pad as on Pads. The pad grid on Files SHALL mark the target pad. The knob strip SHALL name knob 3 «pad». `load to pad` SHALL load the file to that pad.

#### Scenario: Load to the pad that knob 3 selects
- **WHEN** the owner selects a file on Files, turns knob 3 to pad 2 and taps `load to pad`
- **THEN** the pad grid on Files marks pad 2 before the tap
- **AND** the file loads to pad 2, and Pads shows pad 2 selected
