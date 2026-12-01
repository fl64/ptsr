## MODIFIED Requirements

### Requirement: Pad edit page cells

The Edit page SHALL have six page cells: `tone`, `sound`, `envelope` and `filter` on device pads 13 to 16, `pad fx` on pad 9 and `source` on pad 10. A press SHALL select that page for the knobs and SHALL NOT open or close pad edit. The selected cell SHALL be bright white. The line under the bank row SHALL name the page. In an open pad edit, LEFT and RIGHT with the panel closed SHALL go around the pages as Tab and Shift+Tab do.

#### Scenario: The fx page cell opens FX in one press
- **WHEN** the selected page is TONE and the owner presses device pad 9 on the Edit page
- **THEN** the page is FX and the `pad fx` cell is bright white
- **AND** the knobs change the pad sends

#### Scenario: LEFT on TONE opens FX
- **WHEN** pad edit is open on TONE, the panel is hidden and the owner presses LEFT
- **THEN** the page is SOUND

#### Scenario: A page cell does not open pad edit
- **WHEN** pad edit is closed and the owner presses `envelope` on the Edit page
- **THEN** pad edit stays closed and the line under the bank row names ENV
- **AND** a knob turn changes an envelope value of the selected pad
