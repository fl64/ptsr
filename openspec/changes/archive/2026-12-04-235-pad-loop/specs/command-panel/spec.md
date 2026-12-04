## MODIFIED Requirements

### Requirement: Each view has at most 12 actions

Each action page SHALL have at most 12 actions in cells 1 through 12. Cells 1–4 SHALL be device pads 13–16, cells 5–8 device pads 9–12 and cells 9–12 device pads 5–8.
The loader SHALL accept a second action page for Pads only. It SHALL report a second page for other screens.
One row SHALL hold the cells of one task. A cell that erases work SHALL be the last filled cell of its row. The shipped actions SHALL match the table. A dash is an empty cell.

#### Scenario: Shipped action pages match the table
- **WHEN** the layout test reads each view of the shipped panel file
- **THEN** each action page has the cells with the labels and actions of the table by device pad

#### Scenario: The play cell opens the PLAY page
- **WHEN** the owner presses device pad 12 on the Edit page of Pads
- **THEN** the PLAY page opens with `loop` selected, and knobs 1 and 2 turn `loop` and `xfade`

#### Scenario: A second action page is rejected
- **WHEN** a panel file gives Chop a second action page
- **THEN** a notice names the file and view, and the first page keeps its cells

| Page | P13–P16 | P9–P12 | P5–P8 |
| --- | --- | --- | --- |
| Pads: Pad | chop pad, —, rec mic, rec output | play mode, pitch gate, copy pad, swap pads | mark pads, mark all 16, roll, clear pad |
| Pads: Edit | tone, sound, envelope, filter | pad fx, source, peak −1 dB, play | pad grid, wave / rhythm, pin wave, — |
| Chop | auto cut, trim silence, hear as pad, clear cuts | cursor step, next slice, play range, loop | cut here, join left, join right, to pads |
| Pattern | metro, —, —, — | pads are, next hit, empty rows, — | place hits, `erase hits`, roll, clear pattern |
| Files | folder up, open folder, star folder, — | listen, —, —, — | load to pad, take file, chop file, — |
| FX | prev slot, next slot, —, — | —, —, —, — | mute return, —, —, — |
| Settings | prev tab, next tab, —, — | —, —, —, — | choose, —, —, — |
