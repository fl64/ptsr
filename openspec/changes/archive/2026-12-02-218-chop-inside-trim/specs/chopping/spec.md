## ADDED Requirements

### Requirement: A new chop of a trimmed pad covers the trim

The owner can open Chop from a pad that plays its own piece of a file when no chop of that file exists. Then the new chop SHALL use that piece as the Chop region.
The chop SHALL add no cuts at the piece edges. Slice 1 SHALL start at the piece start.
The pad SHALL keep its piece until the owner puts a slice on that pad.
An existing chop of the file SHALL keep its region and its cuts.

#### Scenario: Chop inside the trim

- **WHEN** pad 1 plays frames 20 000 to 70 000 of a recording and the owner opens Chop from it
- **THEN** the Chop region is 20 000 to 70 000, the chop has no cuts and slice 1 starts at 20 000

#### Scenario: The trimmed pad keeps its trim after the slices go to other pads

- **WHEN** the owner chops inside the trim of pad 1 and puts the slices on pads 5 to 8
- **THEN** pad 1 still plays frames 20 000 to 70 000 and pads 5 to 8 play slices inside that piece
