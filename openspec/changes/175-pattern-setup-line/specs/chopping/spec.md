## MODIFIED Requirements

### Requirement: Listen mode

In Chop listen mode, bank actions SHALL change banks. Until a slice of this file lies on a pad, the grid SHALL act as a slice keyboard outside pattern work. Key k SHALL play and select slice 16·b + k, where b is the selected bank. The row SHALL name the slice range and cells SHALL draw slice waves. An active recording phase SHALL instead show and play real pads of the chosen bank.

#### Scenario: Before the layout
- **GIVEN** a sample has 8 slices, none lies on a pad and no pattern work is active
- **WHEN** the owner hits the third pad key on Chop
- **THEN** slice 3 plays and is selected, the grid names the cells `slice 1`…`slice 8`, and the row over it says `slices 1–8`

#### Scenario: Record real pads while an unassigned chop is open
- **WHEN** an unassigned chop is open and pattern count-in or recording becomes active
- **THEN** the grid names real pads and pad input plays those assignments, not an unassigned slice preview
- **AND** only accepted recording-phase hits enter A1 and ending pattern work restores the slice keyboard
