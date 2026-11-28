## MODIFIED Requirements

### Requirement: A1 overview browses time and bars

On the Pattern screen, effective J/L and Left/Right SHALL move one time cell. I/K SHALL select the row. U/O SHALL move the bar page. SMC-PAD knob 1 SHALL select the row outside Step Edit and move the step in Step Edit. SMC-PAD LEFT and RIGHT SHALL move bar pages when the panel is hidden. Help SHALL name the active controls. Pad play, transport, grid view, bank changes and pattern actions SHALL keep their roles.

#### Scenario: Overview browses cells and bars with both inputs
- **WHEN** the owner moves the time cell with J/L, the bar page with U/O, and the bar page with SMC-PAD LEFT and RIGHT while the Pattern screen is open
- **THEN** U/O and LEFT/RIGHT move through the same bar pages, and the selected cell stays visible
- **AND** the help shows the controls for the active mode
