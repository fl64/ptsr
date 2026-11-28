## ADDED Requirements

### Requirement: Step Edit help names the pads mode keys

In Step Edit, the short help SHALL name the pad action of the current pads mode, the Tab switch and the exit key.
After an SMC-PAD input, it SHALL name the SMC-PAD controls. Full Help SHALL list the Pattern screen keys of change 176 in the PATTERN group.

#### Scenario: Step Edit help follows the pads mode
- **WHEN** the owner opens Step Edit, reads the short help, presses Tab and reads it again after a key and after an SMC-PAD hit
- **THEN** the help says `pads = steps` or `pads = sounds`, names Tab and Enter, and names the SMC-PAD controls after an SMC-PAD hit
- **AND** F1 lists J/L, I/K, U/O, Y/H, B, Backspace and Ctrl+Backspace in the PATTERN group
