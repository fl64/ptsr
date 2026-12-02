## MODIFIED Requirements

### Requirement: To pads places all slices from one pad hit

`to pads` SHALL start a one-hit operation. A pad hit SHALL put slice 1 on that pad and the other slices after it with the existing in-order placement rules. The placement SHALL apply at once, after a question that gives the number of target pads with a sound. One Undo SHALL restore all targets. `to pads` SHALL be grey without cuts. Before the first hit, P4 SHALL read `by hand` and SHALL open the plan by hand.

#### Scenario: To pads places the slices from the hit pad
- **WHEN** the chop has 9 slices, the bank is empty and the owner presses `to pads` and then device pad 13 on the open panel
- **THEN** slices 1 to 9 are on pads 13 to 16, 9 to 12 and 5 without a further press
- **AND** the panel shows the Chop page again and a notice names the count, the first and the last pad and the undo

#### Scenario: To pads asks before it replaces sounds
- **WHEN** three target pads hold sounds and the owner presses `to pads` and a pad
- **THEN** a question says that 3 pads are replaced and names the undo
- **AND** P1 keeps all pads and ends the operation

#### Scenario: A keyboard plan keeps apply on pad 4
- **WHEN** the owner opens an Assign plan in order from the keyboard and opens the panel before a start pad hit
- **THEN** P4 reads `apply` in grey and a press says «hit the start pad first»
