## MODIFIED Requirements

### Requirement: Play modes
`O` SHALL cycle Chop play modes in this order:
- "the slice": the whole slice under the cursor.
- "to the end": cursor to region end, or sample end without a region.
- "to the cut": cursor to its slice's end.
A green bar directly above the wave SHALL always show the next play span and follow cursor and cuts immediately.
Help SHALL name the mode.
Chop SHALL open in "the slice" without saving the mode.

#### Scenario: To the cut
- **WHEN** the cursor stands in the middle of slice 3, the mode is "to the cut" and the
  owner presses play
- **THEN** playback runs from the cursor to the end of slice 3 and stops there

#### Scenario: The slice
- **WHEN** the cursor stands in the middle of slice 3, the mode is "the slice" and the
  owner presses play
- **THEN** the whole slice 3 plays, from its start

#### Scenario: The bar shows what plays
- **WHEN** the owner presses `O` and moves the cursor into the next slice
- **THEN** the green bar above the wave changes at once to the span the next play covers,
  and the help line names the mode

#### Scenario: Chop opens in the slice play range
- **WHEN** the owner opens a new chop with cuts, puts the cursor in the middle of slice 2 and presses play
- **THEN** the whole slice 2 plays, from its start
- **AND** one press of `O` selects "to the end"
