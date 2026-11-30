## MODIFIED Requirements

### Requirement: Pattern help names the controls of the last input

After SMC-PAD input, the short help and mode line SHALL show only controller actions. Use cell labels and knob numbers with their roles.
After a key, they SHALL name keys only. The setup route SHALL show its effective key. With Setup open, the screen SHALL show field selection, value change and Back. A turn of a setting knob SHALL show its number, role and accepted value.
The lines SHALL fit at 80x26 and 120x40.

#### Scenario: Pattern help follows the last input device
- **WHEN** the player uses the `step` cell, E2, Enter and Tab on the Pattern screen at both supported sizes
- **THEN** after the SMC-PAD input the help names the `steps / sounds` cell and knob 2 as `row`, and names no Enter, Tab or letter key
- **AND** after the keys the help names Enter and Tab, and names no pad number or knob
