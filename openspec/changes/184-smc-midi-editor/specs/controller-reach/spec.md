## ADDED Requirements

### Requirement: Recovery opens a map editor without a reset

The recovery question SHALL show P5 Edit in addition to Keep and Reset. P5 from either layer of the originating Master SHALL open Settings MIDI without a map change. P1 or Esc SHALL return to the prior work screen, bank, pad and Pattern position. Back SHALL close Help or a question first. Disconnect of the owner SHALL end the editor and return to the prior screen.

#### Scenario: Recovery opens the editor without resetting bindings
- **WHEN** an SMC-PAD owner opens recovery from Pattern and presses P5 from the playing layer
- **THEN** MIDI editor replaces the question and the stored map stays unchanged
- **AND** P1 returns to the same Pattern position without a map change

### Requirement: Editor navigation does not use the saved map

The editor SHALL show LEFT and RIGHT for rows, P5 for groups and P1 for Back at both supported sizes. These controls SHALL work without USB hold detection or encoders. P5 SHALL open or close a group or the layout review. A held press SHALL NOT repeat. A second Master SHALL NOT operate these controls in the editor. The usual routes outside the editor SHALL stay.

#### Scenario: Fixed editor controls work with remapped arrows and pads
- **WHEN** the owner opens the editor with reassigned arrows and command pads and turns Hold panel off
- **THEN** LEFT and RIGHT move one row per press and P5 opens or closes a group
- **AND** another Master and a held repeat do not move the row
- **AND** the controls stay visible after PAD BANK release at 80×26 and 120×40
