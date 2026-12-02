## ADDED Requirements

### Requirement: A knob name matches its turn

The knob strip SHALL name a knob only when a turn acts on the current screen, list, overlay or mode. Other knobs SHALL show a grey `-`, or a grey name while Assign locks them. Knob 8 SHALL change master in the lists and under a question. Under Help, bank 2 knob 1 SHALL select the recipe as knob 1 does.

#### Scenario: A knob name matches its turn over lists, questions and modes
- **WHEN** the owner turns each knob of both banks on each screen, in each list and mode, under Help and under a question
- **THEN** each knob that the strip names changes a shown value or selection
- **AND** each grey knob changes nothing
