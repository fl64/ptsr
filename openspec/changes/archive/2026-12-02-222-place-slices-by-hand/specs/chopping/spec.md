## MODIFIED Requirements

### Requirement: Assign mode
The system SHALL, on the "assign" command, show the real pads of the current bank with what lies on them, let the owner change banks, and show which slice goes to which pad and which pads it replaces. By hand, each pad hit SHALL put the selected slice on that pad at once. All in order, the owner hits a start pad, and an application that would overwrite pads SHALL ask first and show what lies there. Leaving the mode SHALL keep the slices that are already on pads and SHALL drop an order plan that is not applied.

#### Scenario: See what is taken
- **WHEN** the owner enters the assign mode
- **THEN** each pad of the bank shows its sample name or that it is empty, the planned pads show the slice number, the pads that would be replaced are highlighted, and a summary says how many slices go to which banks and how many pads are replaced

#### Scenario: By hand
- **WHEN** the owner selects slice 1 and hits pad 1, then hits pad 2
- **THEN** slice 1 is on pad 1 and slice 2 is on pad 2 at once (the selection moved on after the first hit); other slices are not placed

#### Scenario: Start the chain on another pad
- **WHEN** the owner switches to "all in order", turns to bank 3 and hits pad 5
- **THEN** slice 1 is planned on pad 5 of bank 3 and the rest follow from there; nothing is planned before a start pad is hit

#### Scenario: Nine slices
- **WHEN** a break is cut into 9 slices, the plan is all in order from pad 1 of an empty bank 3 and the owner applies it
- **THEN** the slices go to pads 1–9 of bank 3 at once, pads 10–16 are not touched, the status says "slices placed on bank 3"

#### Scenario: More slices than pads to the end of the bank
- **WHEN** 9 slices are applied in order starting from pad 13 of bank 1
- **THEN** slices 1–4 go to pads 13–16 of bank 1, slices 5–9 to pads 1–5 of bank 2, the status says "slices placed on banks 1–2"

#### Scenario: Overwrite only after a question
- **WHEN** the plan covers pads Q and W of bank 2 that hold "kick" and "amen 3" and the owner applies it
- **THEN** nothing changes yet; a question shows which pads would be overwritten and what lies on them ("bank 2, pad Q: kick → slice 1", "bank 2, pad W: amen 3 → slice 2"); confirming places the slices, declining leaves the pads and the plan as they were

#### Scenario: Out of pads
- **WHEN** the slices do not fit before the end of bank 8
- **THEN** the extra slices are not assigned, the summary and the status say how many slices did not fit

#### Scenario: Hear the plan
- **WHEN** the owner hits a pad in the assign mode
- **THEN** the slice that the hit puts or plans on that pad plays

#### Scenario: Leave without changes
- **WHEN** the owner leaves the assign mode all in order before the start pad hit
- **THEN** no pad changes

#### Scenario: Slice playing on a pad is replaced
- **WHEN** a pad plays a slice and a plan with another slice for this pad is applied
- **THEN** the playing sound continues or stops with a fade, without a click; the next hit plays the new slice

### Requirement: Assign slice by slice
The system SHALL open the assign mode by hand with the slice selected before it opened. Each pad hit SHALL put the selected slice on that pad at once and play it. Then the selection SHALL move to the next slice that is not on a pad yet. When all slices are on pads, the selection SHALL stay, and a hit SHALL put the selected slice on one more pad.

#### Scenario: Tap pads in turn
- **WHEN** a chop has 4 slices with slice 1 selected, and the owner presses P and hits pads Q, 1, W, E
- **THEN** after each hit, the next slice lies on its pad: 1 on Q, 2 on 1, 3 on W, 4 on E
- **AND** the status says that all 4 slices are on pads

#### Scenario: Assign the slice just heard
- **WHEN** the owner hits the fifth pad key in the listen mode, presses P and hits pad Q
- **THEN** slice 5 lies on Q at once and no other pad changed

#### Scenario: All placed
- **WHEN** all slices are on pads with slice 4 selected, and the owner hits another pad
- **THEN** slice 4 also lies on that pad and plays

#### Scenario: Undo a tap
- **WHEN** the owner undoes the last tap
- **THEN** that pad gets back what lay on it before, with its trim, and the selection goes back to that slice

### Requirement: An assign order switch asks before placed slices go

With planned slices that are not on pads yet, a switch of the assign order SHALL ask first. The question SHALL name the planned slices that go and the undo. One undo SHALL bring them back. Slices placed by hand are already on their pads, so a switch from by hand SHALL NOT ask.

#### Scenario: A switch with placed slices asks
- **WHEN** an in-order plan from pad 1 has 5 slices planned and the owner presses Tab and answers yes
- **THEN** the placement is by hand with nothing planned and a notice says «by hand · P2 undo brings 5 back»
- **AND** one undo brings back the in-order plan of 5 slices

#### Scenario: A switch from by hand asks nothing
- **WHEN** 2 of 5 slices are on pads by hand and the owner presses Tab
- **THEN** the plan is in order without a question, and the 2 pads keep their slices
