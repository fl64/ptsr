## ADDED Requirements

### Requirement: Pattern knob strip names plain roles

At 120x40, the knob strip on the Pattern screen SHALL name the eight roles of bank 1 in plain words: `step` on knob 1 in Step Edit, `row` on knob 1 outside Step Edit and on knob 2, and `bars`, `tempo`, `grid`, `quantize`, `strength` and `master` on knobs 3 to 8.
Each name SHALL show whole. No role SHALL read `STEP`.
At 80x26, the status row SHALL name the knob 1 role with the same word.

#### Scenario: Knob strip names the pattern roles in plain words
- **WHEN** the owner opens the Pattern screen with the SMC-PAD at 120x40 and at 80x26, outside Step Edit and inside it
- **THEN** at 120x40 the strip shows `row`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength` and `master` on knobs 1 to 8 outside Step Edit, and `step` on knob 1 inside it
- **AND** each name shows whole and no role reads `STEP`
- **AND** at 80x26 the status row says «E1 row» outside Step Edit and «E1 step» inside it

## MODIFIED Requirements

### Requirement: A1 modes show their state on A1

The Pattern screen SHALL show `COUNT N` during the count-in and `REC A1` with its stop control during the recording. The step edit SHALL name the step, that a pad hit adds or removes a hit, and its close control. With the SMC-PAD, the setup focus SHALL name the knobs of its values and its close control.

#### Scenario: A1 shows the count-in and the recording
- **WHEN** the owner presses RECORD on the Pattern screen
- **THEN** the Pattern screen shows `COUNT 4` and then `REC A1` with the stop control

#### Scenario: Step edit names its next step and close control
- **WHEN** the owner opens the step edit on the Pattern screen with the SMC-PAD
- **THEN** the mode line names the step, says that a pad hit adds or removes a hit and ends with «PAD BANK + 1 close»
- **AND** the line names «P16 next hit» when the cell holds more than one hit

#### Scenario: A1 setup names its knobs
- **WHEN** the setup focus is on and the last input is from the SMC-PAD
- **THEN** the mode line names knob 3 bars, knob 4 tempo, knob 6 quantize, knob 7 strength and «PAD BANK + 1 close»

### Requirement: Panel cells show what they can do

An action cell that replaces or removes work SHALL use the orange warning color. An action cell that cannot act now SHALL be grey. An empty cell SHALL show no label. A display cell SHALL show its name and its value in dim.

#### Scenario: Grey, orange and empty cells look different
- **WHEN** the panel shows Pads with an empty selected pad, and then Chop with cuts, at either supported size
- **THEN** the pad cells that need a sound are grey, the Chop cut actions are orange and the free cells show no label
