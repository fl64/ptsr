## ADDED Requirements

### Requirement: Roll instructions follow the input device

Roll SHALL show the rate, held pads and its exit on Pads and Pattern.
Instructions SHALL follow the last input device and the current command or playing layer.
Full Help SHALL explain that release ends the roll and preserves the original sound.
The instructions SHALL fit at 80x26 and 120x40 without moving the fixed help band.

#### Scenario: Roll hints follow keyboard and controller input
- **WHEN** separate keyboard and raw MIDI runs enter Roll and change its rate at both supported sizes
- **THEN** each view shows the effective control, current group state and exit for that input
- **AND** a missing keyboard release shows its limit without limiting a MIDI hold
- **AND** keyboard input shows Shift+N and Left/Right
- **AND** SMC-PAD input shows bank 1 knob 7 rate
- **AND** the command layer shows PAD BANK to play and P7 roll off
- **AND** the playing layer shows how to open the panel and leave Roll
