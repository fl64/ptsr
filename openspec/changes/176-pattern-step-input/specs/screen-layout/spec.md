## ADDED Requirements

### Requirement: Step Edit shows the pads mode

In Step Edit, the header badge SHALL say `STEP · pads = steps of <pad>` or `STEP · pads = sounds`.
In pads = steps, the beat row SHALL show the pad key over each step that a pad reaches.
At 80x26 and 120x40, the badge and the keys SHALL fit. A long pad name SHALL end with `…` at a word boundary.

#### Scenario: Step Edit badge and pad keys show the pads mode
- **WHEN** the owner opens Step Edit on a long-named row at 80x26 and 120x40 and switches the pads mode
- **THEN** the badge names the mode and the row, and pads = steps shows `1 2 3 4 Q W E R A S D F Z X C V` over the steps
- **AND** pads = sounds shows the beat numbers again
