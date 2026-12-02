## ADDED Requirements

### Requirement: Panel labels have at most two words

Each panel cell label SHALL have at most 2 words. Numbers, units and the short words `to` and `as` SHALL NOT count.

#### Scenario: Panel labels have at most two words
- **WHEN** the test reads each panel cell label of each screen
- **THEN** each label has at most 2 words

## MODIFIED Requirements

### Requirement: A mode line shows the next step

A mode line SHALL show above the hints while a mode, an item in hand or an operation is active. It SHALL have four parts in this order: the mode, the item in hand or the target, the next step and the exit control. The line SHALL stay after the owner releases PAD BANK. It SHALL use the words of the last input device. A device pad SHALL be spelled `P<n>`. While the panel is hidden, the line SHALL name `PAD BANK:` once before the cells. It SHALL NOT hide notices. Without an active mode the line SHALL be empty.

#### Scenario: The mode line shows an item in hand
- **WHEN** the owner takes a file with the SMC-PAD and releases PAD BANK
- **THEN** the mode line names the file, says to hit a pad and names PAD BANK and P1 as cancel

#### Scenario: The mode line shows a running recording
- **WHEN** an output recording runs
- **THEN** the mode line shows the recording time and the control that stops it

#### Scenario: The mode line shows the next Assign slice
- **WHEN** a placement by hand with two of nine slices on pads is open
- **THEN** the mode line names slice 3 as the next slice and the exit control `place off`
- **AND** an in-order plan names the apply control and the cancel control

### Requirement: The mode line fits at 80 by 26

At 80×26, the mode line SHALL keep its exit control visible in full. The middle parts SHALL give way first. A line with apply and cancel SHALL keep both. Hint columns SHALL give way to the mode line.

#### Scenario: Assign keeps apply and cancel at 80 by 26
- **WHEN** the owner opens Assign and hits a pad at 80×26
- **THEN** the mode line names the apply and the cancel control in full, or `place off` in full by hand

#### Scenario: Pad edit keeps its close control at 80 by 26
- **WHEN** the owner opens pad edit with the SMC-PAD on each of its five pages at 80×26
- **THEN** the mode line ends with «P1 close» in full
