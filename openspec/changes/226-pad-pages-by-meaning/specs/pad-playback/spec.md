## MODIFIED Requirements

### Requirement: The pad panel in blocks

The system SHALL group the parameter rows in this order: TONE, ENV, FILTER, SOURCE, FX, HIT.
Each block SHALL show its page name above its rows. The current page name SHALL be bright. `Tab` turns the pages in this order, `I` `K` walk
the parameters in this order, and the frame title names the pages in this order.

#### Scenario: Blocks
- **WHEN** the pad edit is open
- **THEN** the panel shows the lines TONE, ENV, FILTER, SOURCE, FX, HIT in this order, each over its rows

#### Scenario: SOURCE last
- **WHEN** the edit is on the reso of the FILTER page and the owner presses `K`
- **THEN** the program selects Source on SOURCE.
- **AND** `K` moves from the last row of SOURCE to Drive on FX.
- **AND** `K` moves from the last row of FX to Velocity on HIT.
- **AND** `K` moves from the last row of HIT to Volume on TONE.

### Requirement: The mute group is set like any pad parameter
The system SHALL set the mute group as the third parameter of the HIT page of the pad
edit, by the value keys (off, 1, …, 8, then it stops at 8) and by knob 3 of the page, for
the change scope: every pad of the scope takes the group the selected pad steps to. The
panel shows it on its own row of the HIT block, under the curve: `mute    off` or
`mute    1`. `Ctrl+Z` undoes a change of it as any pad change.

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
