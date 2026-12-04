## MODIFIED Requirements

### Requirement: The pad panel in blocks

The system SHALL group the parameter rows in this order: TONE, ENV, PLAY, FILTER, FX, HIT, SOURCE.
Each block SHALL show its page name. Only the block of the knob page SHALL show its rows, with the pad edit open or closed. Its name SHALL be bright. The other blocks SHALL show only their `▸` title lines. `Tab` turns the pages in this order, `I` `K` walk
the parameters in this order, and the frame title names the pages in this order.

#### Scenario: Blocks
- **WHEN** the pad edit is open
- **THEN** the panel shows the lines TONE, ENV, PLAY, FILTER, FX, HIT, SOURCE in this order
- **AND** only the block of the knob page shows its rows, and its name is bright

#### Scenario: SOURCE last
- **WHEN** the edit is on the reso of the FILTER page and the owner presses `K`
- **THEN** the program selects Drive on FX
- **AND** `K` moves from the last row of FX to Velocity on HIT
- **AND** `K` moves from the last row of HIT to Source on SOURCE
- **AND** `K` moves from the last row of SOURCE to Volume on TONE

### Requirement: The pad panel fits the window
The pad panel SHALL fit any window height and width.
Unopened page blocks SHALL show `▸` title lines (`─ SOURCE ▸ ──`) at every window size.
Top pad, scope, file and mode rows SHALL always stay visible.

#### Scenario: A shorter window folds the blocks
- **WHEN** the window is 100×40, the edit of a pad with effects is open on TONE
- **THEN** the TONE rows and the scope row are seen
- **AND** ENV, PLAY, FILTER, FX, HIT and SOURCE show only their titles with `▸`
- **AND** on SOURCE the SOURCE rows are seen and TONE folds

## ADDED Requirements

### Requirement: Pad edit page cells in the page order

The Edit page SHALL have seven page cells in the page order: `tone`, `envelope`, `play` and `filter` on device pads 13 to 16, then `pad fx`, `hit` and `source` on pads 9 to 11. A press SHALL select that page for the knobs and SHALL NOT open or close pad edit. The selected cell SHALL be bright white. The line under the bank row SHALL name the page. In an open pad edit, LEFT and RIGHT with the panel closed SHALL go around the pages as Tab and Shift+Tab do.

#### Scenario: The fx page cell opens FX in one press
- **WHEN** the selected page is TONE and the owner presses device pad 9 on the Edit page
- **THEN** the page is FX and the `pad fx` cell is bright white
- **AND** the knobs change the pad sends

#### Scenario: LEFT on TONE opens the last page
- **WHEN** pad edit is open on TONE, the panel is hidden and the owner presses LEFT
- **THEN** the page is SOURCE

#### Scenario: A page cell does not open pad edit
- **WHEN** pad edit is closed and the owner presses `envelope` on the Edit page
- **THEN** pad edit stays closed and the line under the bank row names ENV
- **AND** a knob turn changes an envelope value of the selected pad

## REMOVED Requirements

### Requirement: Pad edit page cells
**Reason**: the cells follow the new page order, and LEFT on TONE now opens SOURCE (237).
**Migration**: see "Pad edit page cells in the page order".
