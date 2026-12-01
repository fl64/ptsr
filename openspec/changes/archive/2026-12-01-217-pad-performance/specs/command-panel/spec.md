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
| Pads: Pad | chop pad, —, rec mic, rec output | play mode, pitch gate, copy pad, swap pads | mark pads, mark all 16, roll, clear pad |
| Pads: Edit | tone, sound, envelope, filter | pad fx, source, peak −1 dB, — | pad grid, wave / rhythm, pin wave, — |
| Chop | auto cut, trim silence, hear as pad, clear cuts | cursor step, next slice, play range, loop | cut here, join left, join right, to pads |
| Pattern | metro, —, —, — | pads are, next hit, empty rows, — | place hits, `erase hits`, roll, clear pattern |
| Files | folder up, open folder, star folder, — | listen, —, —, — | load to pad, take file, chop file, — |
| FX | prev slot, next slot, —, — | —, —, —, — | mute return, —, —, — |
| Settings | prev tab, next tab, —, — | —, —, —, — | choose, —, —, — |

### Requirement: P1 names the result of the press

The P1 label SHALL name the result of the press. A question SHALL use `no`. Help and lists SHALL use `close`. Pending operations and plans SHALL use `cancel`. Work modes SHALL use `mark off`, `place off`, `erase off`. Action pages SHALL use `screens`. `cancel` SHALL appear only when the press discards a pending operation. On the screens view P1 SHALL be empty.

#### Scenario: P1 names the result of the press
- **WHEN** the owner reads P1 on an action page, in mark mode, with a copy in hand and behind a question in separate runs
- **THEN** P1 reads `screens`, `mark off`, `cancel` and `no`
- **AND** no view reads `back` or `done` on P1

#### Scenario: P1 on an action page opens the screens view
- **WHEN** the owner presses P1 on the Edit page of Pads with no mode active
- **THEN** the screens view opens in one press and P1 is empty there

### Requirement: Work modes keep the page and grey what does not apply

`mark pads`, `place hits` and `erase hits` SHALL be work modes. A work mode SHALL keep the action page and all cell positions. Its own cell SHALL be white with the state `on`, and a press on it SHALL turn the mode off as P1 does. The cells of the work mode table SHALL act. The other action cells SHALL be grey, and a press SHALL say how to leave the mode. Pad hits for a work mode SHALL use the playing layer.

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

### Requirement: Pattern has one action page

The Pattern screen SHALL have one action page with the Pattern row of the shipped action table. The page SHALL keep the bottom row. The page SHALL have no cell for the grid, tempo, bar or pattern recording. Outside Roll, knobs 5 and 4, closed-panel LEFT and RIGHT, and RECORD SHALL keep these roles. An open panel SHALL leave the transport alone.

#### Scenario: The Pattern page shows its cells
- **WHEN** the owner opens the panel on the Pattern screen at 80x26 and 120x40
- **THEN** the page shows `metro`, `pads are`, `next hit`, `empty rows`, `place hits`, `erase hits`, `roll` and `clear pattern`
- **AND** the bottom row shows `screens`, undo and redo, and no cell says `A1`, `record`, `tap` or `grid`

#### Scenario: Pattern settings have no cell
- **WHEN** the owner opens the Pattern actions with Roll off
- **THEN** no cell opens the setup focus
- **AND** knobs 3 to 7 change bars, tempo, the view grid, record quantize and strength without a cell

## ADDED Requirements

### Requirement: Roll is a play toggle

Roll SHALL NOT be a work mode. P7 `roll` on the Pad and Pattern pages SHALL show on or off, and a press SHALL toggle Roll.
P1 SHALL keep `screens`, and the screens view SHALL stay available.
Roll SHALL stay on between Pads and Pattern and keep its rate. Another screen SHALL end Roll with the notice `roll off`.
The owner selected this on 2026-12-01: a roll is recorded on the Pattern screen.

#### Scenario: Roll stays on between Pads and Pattern
- **WHEN** Roll is on with rate 1/32 on Pads and the owner opens the screens view and selects Pattern
- **THEN** Roll stays on with rate 1/32 and P7 shows roll on
- **AND** selecting Chop ends Roll with the notice `roll off`

#### Scenario: Pad modes wait for Roll off
- **WHEN** Roll is on and the owner presses `mark pads`, `copy pad`, `swap pads`, `place hits` or `erase hits`, or uses their keys
- **THEN** the mode does not start and the notice names P7 as the way out

### Requirement: Roll keeps its targets and way out visible

With the open panel, the SMC-PAD help line SHALL show `ROLL`, the rate and the PAD BANK route to play, without numbers in percent.
It SHALL name P7 as the way out. Questions and Help SHALL keep their exit priority on P1.
Output recording SHALL remain available on the Pad page during Roll.
RECORD SHALL start an A1 pass during Roll.

#### Scenario: The Roll panel keeps the live gesture visible
- **WHEN** the owner enters Roll and holds two playing pads at 80x26 and 120x40
- **THEN** P7 shows roll on, P1 shows screens and the help line names PAD BANK to play and P7 to leave
- **AND** leaving the mode ends the gesture, preserves the original sounds and keeps A1 playing

### Requirement: Work modes keep the panel cells

In a work mode, the open panel SHALL draw the framed cells of its action page, as outside the mode.
The work mode rules for white, grey and active cells SHALL apply to these cells.
The pad grid SHALL show the marks, steps or held pads when the panel closes.
After SMC-PAD input, the help line SHALL name PAD BANK as the way back to the pads.
The owner selected this on 2026-12-01: a text layout with a short pad strip broke the common look.

#### Scenario: A work mode keeps the panel cells
- **WHEN** mark mode is on with two marked pads and the panel is open at 80x26 and at 120x40
- **THEN** the panel shows the framed cells with `mark pads`, `clear 2 pads` and `mark off`
- **AND** no text strip of pad names replaces the cells
- **AND** after SMC-PAD input the help line names PAD BANK

## REMOVED Requirements

### Requirement: The pads stay in view during a work mode

**Reason**: The owner rejected the text layout on 2026-12-01. It did not use the framed cells of the other panel pages, and its pad strip was too small to read.
**Migration**: The panel keeps its framed cells in a work mode. The pad grid shows the marks, steps and held pads when the panel closes.
