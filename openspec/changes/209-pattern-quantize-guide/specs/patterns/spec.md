## ADDED Requirements

### Requirement: Pattern ruler shows recording positions

The Pattern ruler SHALL mark each visible step that contains at least one recording grid line. During playback with live pad input it SHALL show the destination step for a live hit at the current transport position. The destination SHALL use the current record quantize and strength. The ruler SHALL keep the beat numbers or pad keys and the playback and edit cursor marks.

#### Scenario: Recording grid lines follow the view
- **WHEN** the player changes the view or recording division on the Pattern grid
- **THEN** each visible cell that contains a recording line shows a dot or the destination diamond
- **AND** record quantize Off removes both marks

#### Scenario: Hit destination follows capture rounding
- **WHEN** the transport plays and the player views the Pattern grid
- **THEN** the destination uses the capture rule for midpoints, strength and the loop seam
- **AND** a paused, stopped or unavailable clock, count-in or finishing shows no destination

#### Scenario: Editing and erasing keep only the recording lines
- **WHEN** the transport plays during Step Edit or pad erasure
- **THEN** the ruler keeps the recording grid lines and hides the destination
- **AND** the destination returns when live pad input resumes

#### Scenario: Pattern ruler keeps the destination visible
- **WHEN** the player views a pattern at 80x26 or 120x40
- **THEN** the ruler shows the destination apart from playback, beat numbers and step keys
- **AND** a destination outside the visible page shows its bar and step
