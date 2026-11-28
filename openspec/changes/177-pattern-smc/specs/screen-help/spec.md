## ADDED Requirements

### Requirement: No pattern cue names the SMC-PAD record control

Without a pattern on the Pattern screen, the mode line and the second line of the absent state SHALL name the way to make the first pattern.
After a key, they SHALL name the setup key. After SMC-PAD input, they SHALL name RECORD and no panel cell, because no cell opens the setup focus.
The texts SHALL fit at 80x26 and 120x40.

#### Scenario: No pattern cue names RECORD after SMC-PAD input
- **WHEN** the owner opens the Pattern screen without a pattern after SMC-PAD input, then after a key, at 80x26 and 120x40
- **THEN** after the SMC-PAD input the mode line says «No pattern · RECORD record» and the second line says «RECORD makes the first pattern»
- **AND** no text names a setup cell
- **AND** after the key the lines name the record key and the setup key

### Requirement: Pattern help names the controls of the last input

On the Pattern screen after SMC-PAD input, the short help and the mode line SHALL name SMC-PAD controls only: cells by their label and knobs by number and role.
After a key, they SHALL name keys only.
The lines SHALL fit at 80x26 and 120x40.

#### Scenario: Pattern help follows the last input device
- **WHEN** the owner enters Step Edit from the `step` cell and turns knob 2, then presses Enter and Tab on the Pattern screen, at 80x26 and 120x40
- **THEN** after the SMC-PAD input the help names the `steps / sounds` cell and knob 2 as `row`, and names no Enter, Tab or letter key
- **AND** after the keys the help names Enter and Tab, and names no pad number or knob
