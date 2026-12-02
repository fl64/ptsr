## MODIFIED Requirements

### Requirement: State cells show the current state

A cell whose action changes a state SHALL show the current state below its label, in a colour that differs from the label. At 120×40 the cell SHALL show the two label words on two lines and the state on the third line. At 80×26 the cell SHALL show the label on one line and the state on the second line. The state SHALL follow the current state at once. The state cells SHALL be the cells of the table in "State cells and their states".

#### Scenario: Play range shows its state
- **WHEN** the owner holds PAD BANK on Chop at 120×40 and presses `play range`
- **THEN** the cell shows «play», «range» and «slice» before the press and «to end» after it

#### Scenario: Loop play shows its state at 80×26
- **WHEN** the owner holds PAD BANK on Chop at 80×26 with the loop off and presses `loop play`
- **THEN** the cell shows «loop play» on its first line and «off» before the press and «on» after it on its second line

### Requirement: State cells and their states

The panel SHALL show a state for these cells only.

#### Scenario: Every state cell shows one of its states

- **WHEN** the owner opens the panel on each page with a state cell
- **THEN** each cell of the table shows one of its listed states, and no other cell shows a state

| Cell | States |
| --- | --- |
| play mode | 1 shot, gate |
| pitch gate | on, off |
| rec mic | on, off |
| rec output | on, off |
| mark pads | on (only while mark mode is on) |
| pad grid | shown, hidden |
| wave / rhythm | sound, rhythm |
| pin wave | on, off |
| auto cut | off, hand cuts, by hits and the slice count, equal and the slice count |
| hear as pad | on, off |
| play range | slice, to end, to cut |
| loop | on, off |
| metro | on, off |
| pads are | steps, sounds |
| empty rows | hidden, shown |
| place hits | on (only while the mode is on) |
| erase hits | on (only while the mode is on) |
| listen | on, off |
| star folder | on, off |
| mute return | on, off |
