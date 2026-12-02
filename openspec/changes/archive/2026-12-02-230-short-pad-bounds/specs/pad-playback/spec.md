## ADDED Requirements

### Requirement: Short pad bounds

The SOURCE editor SHALL keep Start and End inside the sample. Its minimum length SHALL be 10 ms or the current pad region length, whichever is shorter. A bound at its limit SHALL preserve the region and its undo history.

#### Scenario: Edit the end of a short pad sound
- **WHEN** the owner tries to move End left on a pad that plays an entire 5 ms sample
- **THEN** the editor stays open and the pad keeps its bounds and undo history

#### Scenario: Keep a short stored pad region
- **WHEN** a pad has a region shorter than 10 ms inside a longer sample and the owner tries to shorten it
- **THEN** the editor stays open and keeps the current region
