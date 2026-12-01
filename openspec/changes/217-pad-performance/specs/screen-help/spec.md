## ADDED Requirements

### Requirement: Repeat instructions follow the input device

Repeat SHALL show FREE or the grid rate, start, end, held pads and its exit on Pads and Pattern.
Instructions SHALL follow the last input device and the current command or playing layer.
Full Help SHALL explain that release ends the temporary effect and preserves the original sound.
The instructions SHALL fit at 80x26 and 120x40 without moving the fixed help band.

#### Scenario: Repeat hints follow keyboard and controller input
- **WHEN** separate keyboard and raw MIDI runs enter Repeat and adjust its controls at both supported sizes
- **THEN** each view shows the effective controls, current group state and exit for that input
- **AND** a missing keyboard release shows its limit without limiting a MIDI hold
- **AND** keyboard input shows Shift+N, Ctrl+J/L, Alt+J/L and Ctrl+Alt+Left/Right
- **AND** SMC-PAD input shows bank 1 knobs 3 start, 4 end and 7 repeat
- **AND** the command layer shows PAD BANK to play and P1 repeat off
- **AND** the playing layer shows how to open the panel and leave Repeat
