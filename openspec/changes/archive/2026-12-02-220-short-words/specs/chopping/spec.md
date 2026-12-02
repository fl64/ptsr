## MODIFIED Requirements

### Requirement: Slices on pads are marked
The system SHALL mark in the row over the wave where every slice lies: a slice on a pad gets a plate in the color of the bank of its first pad across the slice's width, with the slice number and its pads on it (`5 2-Q`); a slice on no pad shows its number with a dim `○` and no plate. The bank row of the chop screen is shown in the listen mode too and marks the banks that hold slices of this file. While slices with `○` stand next to slices on pads, the hint says how to place them.

#### Scenario: A cut leaves a slice on no pad
- **WHEN** slices 1–8 lie on pads and the owner cuts inside slice 5
- **THEN** slice 5 wears a plate in the color of its bank saying `5 1-A`, the new slice 6 shows a dim `○` and no plate, and the hint says "P to pads · J L slice · pad place"
