## MODIFIED Requirements

### Requirement: The pad panel in blocks

The system SHALL group the parameter rows in this order: TONE, ENV, FILTER, SOURCE, FX, HIT.
Each block SHALL show its page name. Only the block of the knob page SHALL show its rows, with the pad edit open or closed. Its name SHALL be bright. The other blocks SHALL show only their `▸` title lines. `Tab` turns the pages in this order, `I` `K` walk
the parameters in this order, and the frame title names the pages in this order.

#### Scenario: Blocks
- **WHEN** the pad edit is open
- **THEN** the panel shows the lines TONE, ENV, FILTER, SOURCE, FX, HIT in this order
- **AND** only the block of the knob page shows its rows, and its name is bright

#### Scenario: SOURCE last
- **WHEN** the edit is on the reso of the FILTER page and the owner presses `K`
- **THEN** the program selects Source on SOURCE.
- **AND** `K` moves from the last row of SOURCE to Drive on FX.
- **AND** `K` moves from the last row of FX to Velocity on HIT.
- **AND** `K` moves from the last row of HIT to Volume on TONE.

### Requirement: The mute group is set like any pad parameter
The mute group SHALL be the third parameter of the HIT page of the pad edit.
The value keys and knob 3 of the page SHALL set it: off, 1, …, 8, then it stops at 8.
Every pad of the change scope SHALL take the group that the selected pad steps to.
The panel SHALL show it on its own row of the HIT block, under the curve: `mute      off`
or `mute      1`. `Ctrl+Z` SHALL undo a change of it as any pad change.

#### Scenario: A group for the marked pads
- **WHEN** the owner presses `M`, hits pads Q, W and E, presses `M`, opens the edit,
  steps to "mute group" and presses `L` once
- **THEN** pads Q, W and E are in group 1, pad R keeps the group off, and the panel says
  `mute    1` under the curve

#### Scenario: Undo a group
- **WHEN** the owner puts pad Q into group 2 and presses `Ctrl+Z`
- **THEN** pad Q has the group off again

### Requirement: Pad edit page cells

The Edit page SHALL have six page cells: `tone`, `hit`, `envelope` and `filter` on device pads 13 to 16, `pad fx` on pad 9 and `source` on pad 10. A press SHALL select that page for the knobs and SHALL NOT open or close pad edit. The selected cell SHALL be bright white. The line under the bank row SHALL name the page. In an open pad edit, LEFT and RIGHT with the panel closed SHALL go around the pages as Tab and Shift+Tab do.

#### Scenario: The fx page cell opens FX in one press
- **WHEN** the selected page is TONE and the owner presses device pad 9 on the Edit page
- **THEN** the page is FX and the `pad fx` cell is bright white
- **AND** the knobs change the pad sends

#### Scenario: LEFT on TONE opens FX
- **WHEN** pad edit is open on TONE, the panel is hidden and the owner presses LEFT
- **THEN** the page is HIT

#### Scenario: A page cell does not open pad edit
- **WHEN** pad edit is closed and the owner presses `envelope` on the Edit page
- **THEN** pad edit stays closed and the line under the bank row names ENV
- **AND** a knob turn changes an envelope value of the selected pad

### Requirement: The pad panel fits the window
The pad panel SHALL fit any window height and width.
Unopened page blocks SHALL show `▸` title lines (`─ SOURCE ▸ ──`) at every window size.
Top pad, scope, file and mode rows SHALL always stay visible.

#### Scenario: A shorter window folds the blocks
- **WHEN** the window is 100×40, the edit of a pad with effects is open on TONE
- **THEN** the TONE rows and the scope row are seen
- **AND** ENV, FILTER, SOURCE, FX and HIT show only their titles with `▸`
- **AND** on SOURCE the SOURCE rows are seen and TONE folds

### Requirement: Narrow pad panel labels

When labels and values do not fit, labels SHALL shorten (`vol`, `pit`, `atk`…) and the frame title SHALL name only the open page and its position (`TONE 1/7`).

#### Scenario: A narrow window
- **WHEN** the window is 70×40 and the edit is open on TONE
- **THEN** the rows say `vol`, `pit`, `pan`, `fine` with their whole values, and the frame title
  says `TONE 1/7`

## REMOVED Requirements

### Requirement: Pad page rows stay visible
**Reason**: The owner could not see which block the knobs change (226). Only the block of the knob page shows its rows now.
**Migration**: The other pages show their names. A page cell, Tab or the page knob opens a page and shows its rows.

## REMOVED Scenarios

#### Scenario: Every row in sight
**Reason**: Change 226 shows only the block of the knob page. `A shorter window folds the blocks` covers the current panel.
