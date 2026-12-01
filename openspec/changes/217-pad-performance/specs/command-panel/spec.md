## MODIFIED Requirements

### Requirement: Each view has at most 12 actions

Each action page SHALL have at most 12 actions in cells 1 through 12. Cells 1–4 SHALL be device pads 13–16, cells 5–8 device pads 9–12 and cells 9–12 device pads 5–8.
The loader SHALL accept a second action page for Pads only. It SHALL report a second page for other screens.
One row SHALL hold the cells of one task. A cell that erases work SHALL be the last filled cell of its row. The shipped actions SHALL match the table. A dash is an empty cell.

#### Scenario: Shipped action pages match the table
- **WHEN** the layout test reads each view of the shipped panel file
- **THEN** each action page has the cells with the labels and actions of the table by device pad

#### Scenario: A second action page is rejected
- **WHEN** a panel file gives Chop a second action page
- **THEN** a notice names the file and view, and the first page keeps its cells

| Page | P13–P16 | P9–P12 | P5–P8 |
| --- | --- | --- | --- |
| Pads: Pad | chop pad, —, rec mic, rec output | play mode, pitch gate, copy pad, swap pads | mark pads, mark all 16, repeat, clear pad |
| Pads: Edit | tone, sound, envelope, filter | pad fx, source, peak −1 dB, — | pad grid, wave / rhythm, pin wave, — |
| Chop | auto cut, trim silence, hear as pad, clear cuts | cursor step, next slice, play range, loop | cut here, join left, join right, to pads |
| Pattern | metro, —, —, — | pads are, next hit, empty rows, — | place hits, `erase hits`, repeat, clear pattern |
| Files | folder up, open folder, star folder, — | listen, —, —, — | load to pad, take file, chop file, — |
| FX | prev slot, next slot, —, — | —, —, —, — | mute return, —, —, — |
| Settings | prev tab, next tab, —, — | —, —, —, — | choose, —, —, — |

### Requirement: P1 names the result of the press

The P1 label SHALL name the result of the press. A question SHALL use `no`. Help and lists SHALL use `close`. Pending operations and plans SHALL use `cancel`. Work modes SHALL use `mark off`, `place off`, `erase off` or `repeat off`. Action pages SHALL use `screens`. `cancel` SHALL appear only when the press discards a pending operation. On the screens view P1 SHALL be empty.

#### Scenario: P1 names the result of the press
- **WHEN** the owner reads P1 on an action page, in mark mode, with a copy in hand and behind a question in separate runs
- **THEN** P1 reads `screens`, `mark off`, `cancel` and `no`
- **AND** no view reads `back` or `done` on P1

#### Scenario: P1 on an action page opens the screens view
- **WHEN** the owner presses P1 on the Edit page of Pads with no mode active
- **THEN** the screens view opens in one press and P1 is empty there

### Requirement: Work modes keep the page and grey what does not apply

`mark pads`, `place hits`, `erase hits` and `repeat` SHALL be work modes. A work mode SHALL keep the action page and all cell positions. Its own cell SHALL be white with the state `on`, and a press on it SHALL turn the mode off as P1 does. The cells of the work mode table SHALL act. The other action cells SHALL be grey, and a press SHALL say how to leave the mode. Pad hits for a work mode SHALL use the playing layer.

#### Scenario: Mark mode greys the cells for one pad
- **WHEN** the owner presses `mark pads` on Pads
- **THEN** `mark pads` is white with `on`, `mark all 16` is bright and P1 reads `mark off`
- **AND** `chop pad`, `rec mic`, `rec output`, `copy pad` and `swap pads` are grey, and a press on one of them names `mark off`

#### Scenario: The mode cell turns its mode off
- **WHEN** Step Edit is on and the owner presses `place hits` on the open panel
- **THEN** Step Edit closes, the hits stay and a notice says «place hits off · the changes stay»

#### Scenario: Place hits greys the cells that do not apply
- **WHEN** the owner presses `place hits` on Pattern
- **THEN** `pads are`, `next hit`, `metro` and `empty rows` act
- **AND** `erase hits` and `clear pattern` are grey and P1 reads `place off`

| Mode | Cells that act | P1 |
| --- | --- | --- |
| mark pads | mark all 16. With one mark or more: play mode, pitch gate, clear N pads, tone, sound, envelope, filter, pad fx, source, peak −1 dB | mark off |
| place hits | pads are, next hit, metro, empty rows | place off |
| erase hits | metro, empty rows | erase off |
| repeat | repeat, rec output, metro, empty rows | repeat off |

### Requirement: Pattern has one action page

The Pattern screen SHALL have one action page with the Pattern row of the shipped action table. The page SHALL keep the bottom row. The page SHALL have no cell for the grid, tempo, bar or pattern recording. Outside Repeat, knobs 5 and 4, closed-panel LEFT and RIGHT, and RECORD SHALL keep these roles. An open panel SHALL leave the transport alone.

#### Scenario: The Pattern page shows its cells
- **WHEN** the owner opens the panel on the Pattern screen at 80x26 and 120x40
- **THEN** the page shows `metro`, `pads are`, `next hit`, `empty rows`, `place hits`, `erase hits`, `repeat` and `clear pattern`
- **AND** the bottom row shows `screens`, undo and redo, and no cell says `A1`, `record`, `tap` or `grid`

#### Scenario: Pattern settings have no cell
- **WHEN** the owner opens the Pattern actions with Repeat off
- **THEN** no cell opens the setup focus
- **AND** knobs 3 to 7 change bars, tempo, the view grid, record quantize and strength without a cell

## ADDED Requirements

### Requirement: Repeat keeps its targets and way out visible

Repeat SHALL use P7 on the Pad and Pattern pages and SHALL show its on state.
The open panel SHALL keep the bank and held-pad marks above its cells.
Its caption SHALL show the method, temporary window and PAD BANK route to play.
P1 SHALL read `repeat off` and end the mode. Questions and Help SHALL keep their higher exit priority.
Output recording SHALL remain available on the Pad page during Repeat.
A1 pattern recording SHALL refuse with the active mode name.

#### Scenario: The Repeat panel keeps the live gesture visible
- **WHEN** the owner enters Repeat and holds two playing pads at 80x26 and 120x40
- **THEN** P7 shows repeat on, P1 shows repeat off and the bank shows the held pads
- **AND** leaving the mode ends the gesture, preserves the original sounds and keeps A1 playing
