## ADDED Requirements

### Requirement: A file in hand keeps the list

While a file is in hand on Files, Up and Down SHALL select a target pad row, and LEFT and RIGHT SHALL select the target bank. The file list, its selection and its filter SHALL stay until the owner places the file or puts it back.
With a file in hand, `Ctrl+Enter` SHALL load that file.

#### Scenario: A file in hand gives the arrows to the target pad
- **WHEN** the owner takes a file in hand and presses Down, then RIGHT
- **THEN** the target pad moves one row down, the bank changes, and the folder and the file selection stay
- **AND** after the owner puts the file back, Down selects the next file and LEFT opens the parent folder

## MODIFIED Requirements

### Requirement: A relative knob selects files

On Files, a knob bound to `files.scroll` SHALL move the selected row by its signed steps and clamp at the ends. It SHALL use the existing preview behavior after selection changes. Outside Files, this target SHALL do nothing. The keyboard list keys SHALL keep their roles. While a file is in hand, the knob SHALL select the target pad, as knob 3 does, and the knob strip SHALL name it «pad».

#### Scenario: Relative file selection previews the last row
- **WHEN** Files shows several sounds and a relative knob moves past them in both directions
- **THEN** the selection stops at the list ends and the preview follows the final selected file
- **AND** skipped previews do not start after the final one

#### Scenario: Knob 1 selects the target of the file in hand
- **WHEN** the owner takes a file in hand and turns knob 1 two steps forward
- **THEN** the target pad moves two pads forward, the file selection stays and no other file plays
- **AND** a pad hit places the file in hand on the hit pad

### Requirement: A knob jumps to a letter

On Files, knob 2 of the SMC-PAD SHALL move the selection to the first row with the next or previous first letter in the list. Letters with no row SHALL be skipped. A notice SHALL show the letter, for example «letter B». The preview SHALL follow the selection. The keyboard filter SHALL stay. While a file is in hand, knob 2 SHALL do nothing, and the knob strip SHALL show it as not available.

#### Scenario: Knob 2 jumps to a letter
- **WHEN** Files lists `amen.wav`, `bass.wav`, `bell.wav` and `drum.wav`, `amen.wav` is selected, and the owner turns knob 2 one step forward
- **THEN** `bass.wav` is selected and the notice shows «letter B»
- **AND** one more step forward selects `drum.wav`
