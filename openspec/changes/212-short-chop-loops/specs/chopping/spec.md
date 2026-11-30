## ADDED Requirements

### Requirement: Repeat short Chop slices

With Loop on, Chop SHALL repeat each nonempty preview interval until an explicit stop or a new playback selection.
Each turn SHALL use the current edges at its start. The seam fade SHALL fit the turn.
Before pad assignment, a slice pad SHALL repeat its own slice with Loop on, independent of the Play range.
With Loop off, a slice pad SHALL play its slice once. Assigned pads SHALL keep their pad playback settings.

#### Scenario: Short Chop loops follow both edges

- **WHEN** the owner shortens a playing loop to 10 ms and then to 1 ms and makes it longer again
- **THEN** the preview repeats at each length and stops on STOP

#### Scenario: Start a short Chop loop

- **WHEN** playback starts with Loop on and the interval already contains 1 ms of sound
- **THEN** the preview repeats that interval until stopped

#### Scenario: Loop a slice from its pad

- **WHEN** Loop is on and the owner hits an unassigned slice on the keyboard or the SMC-PAD
- **THEN** the preview repeats the selected slice and follows its edges, even with the Play range set to `to end`
- **AND** with Loop off the same input plays the slice once
