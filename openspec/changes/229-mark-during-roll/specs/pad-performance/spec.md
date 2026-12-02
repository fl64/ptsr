## ADDED Requirements

### Requirement: Marking pauses Roll

During Roll, `mark pads`, `mark all 16` and the mark key SHALL start marking. Marking start SHALL end the held rolls. While marking is on, a pad hit SHALL follow the marking rules and SHALL NOT repeat. When marking ends, Roll SHALL continue with the same rate. The title SHALL show the MARK badge and the ROLL badge. Copy, swap, place and erase SHALL still refuse during Roll.

#### Scenario: Marking pauses Roll
- **WHEN** Roll is on at 1/16, the owner presses `mark pads` and hits pads 1 and 2
- **THEN** pads 1 and 2 are marked and each hit sounds once, without repeats
- **AND** after `mark off`, a held pad repeats at 1/16

#### Scenario: Copy still refuses during Roll
- **WHEN** Roll is on and the owner presses `copy pad`
- **THEN** a notice says that Roll is on and names the control that ends it
