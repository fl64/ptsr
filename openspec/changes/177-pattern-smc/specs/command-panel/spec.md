## ADDED Requirements

### Requirement: Pattern actions view

The Pattern actions SHALL have twelve cells.
Device pads 5 to 8 SHALL show `record`, `step`, `erase` and `tap`.
Pads 9 to 12 SHALL show `grid -`, `grid +`, `steps / sounds` and `clear`.
Pads 13 to 16 SHALL show `rows`, `metro`, `count-in` and `next hit`.
The bottom row SHALL stay the control row with back, undo, redo and done.
The view SHALL have no setup cell. No label SHALL say `A1`.

#### Scenario: Pattern actions view shows its cells
- **WHEN** the owner holds PAD BANK on the Pattern screen at 80x26 and 120x40
- **THEN** the cells show `record`, `step`, `erase`, `tap`, `grid -`, `grid +`, `steps / sounds`, `clear`, `rows`, `metro`, `count-in` and `next hit` on device pads 5 to 16 in this order
- **AND** the bottom row shows back, undo, redo and done, and no cell says `A1` or setup

#### Scenario: Grid cells share one row
- **WHEN** the layout check reads the shipped panel file
- **THEN** `grid -` is on device pad 9 and `grid +` on device pad 10, the lower role on the left
- **AND** the check rejects a split or reversed grid pair

#### Scenario: Steps and sounds label fits its cell
- **WHEN** the Pattern actions show at 120x40 and at 80x26
- **THEN** the cell shows «steps» and «/ sounds» on two lines at 120x40, and the same words inside its cell at 80x26
- **AND** no line of the label is cut

#### Scenario: Setup has no pattern cell
- **WHEN** the owner opens the Pattern actions
- **THEN** no cell opens the setup focus
- **AND** knobs 3 to 7 change bars, tempo, the view grid, record quantize and strength without a cell

### Requirement: Pattern cells act as their keys

`step` SHALL open and close Step Edit as Enter does.
`steps / sounds` SHALL switch the pads mode as Tab does, only in Step Edit. Outside Step Edit, that cell SHALL be grey.
`grid -` and `grid +` SHALL change the view as H and Y do.
`record`, `erase`, `clear`, `tap`, `metro` and `rows` SHALL run pattern record, erasure, clear, tap tempo, the metronome and the all-rows switch.

#### Scenario: Pattern cells match the keyboard
- **WHEN** separate runs press each Pattern cell through raw MIDI and its key on the Pattern screen
- **THEN** each cell and its key give the same Step Edit, pads mode, view, recording, erasure, pattern, tempo, metronome and rows
- **AND** each question and notice names the control of the last input device

#### Scenario: Steps and sounds waits for Step Edit
- **WHEN** the owner presses `steps / sounds` outside Step Edit, then inside it
- **THEN** outside Step Edit the cell is grey, the pads mode does not change and a press says to open Step Edit
- **AND** inside Step Edit the press switches the pads mode and the badge follows

### Requirement: Count-in cell only shows the fixed count-in

The `count-in` cell SHALL be a display cell.
It SHALL show «count-in» and «1 bar» in dim.
A press SHALL run no action. It SHALL change no setting and no pass, add no Undo step and show no notice.
The count-in SHALL stay one bar.

#### Scenario: Count-in cell shows one bar and does nothing
- **WHEN** the owner presses `count-in` on the Pattern screen while the transport is stopped and while a pass runs
- **THEN** the cell shows «count-in» and «1 bar» in dim before and after the press
- **AND** no setting, pass, history entry or notice changes

## MODIFIED Requirements

### Requirement: Each view has at most 12 actions

A screen or mode SHALL have one action page with at most 12 actions in cells 1 through 12.
Cells 1–4 SHALL be device pads 13–16, cells 5–8 device pads 9–12 and cells 9–12 device pads 5–8.
An action that does not fit SHALL go to its own screen or mode.
The loader SHALL reject a second action page with a notice.
The shipped actions SHALL match the table. A dash is an empty cell.

#### Scenario: Shipped action pages match the table
- **WHEN** the layout test reads each view of the shipped panel file
- **THEN** each view has one page with the labels and actions of the table by device pad

#### Scenario: A second action page is rejected
- **WHEN** a panel file gives a view a second action page
- **THEN** a notice names the file and view, and the first page keeps its cells

| View | P5–P8 | P9–P12 | P13–P16 |
| --- | --- | --- | --- |
| Pads | edit pad, copy pad, chop pad, clear pad | swap pads, mark pad, mark bank, play mode | pitch gate, record output, hide pads, strip view |
| Pad edit | play mode, copy pad, pitch gate, reset pad | tone page, env page, filter page, source page | fx page, —, —, pin sample |
| Pattern | record, step, erase, tap | grid -, grid +, steps / sounds, clear | rows, metro, count-in, next hit |
| Files | load to pad, take file, listen file, chop file | star folder, —, —, — | —, —, —, — |
| Chop | cut here, cut by hits, fewer hits, equal parts | put on pads, fill pads, edit slice, trim silence | remove all cuts, loop play, play range, cursor step |
| Chop edit | norm, join left, join right, hear as pad | —, —, —, — | —, —, —, — |
| Settings | choose, —, —, — | —, —, —, — | —, —, —, — |

### Requirement: Panel cells have four looks

A panel cell SHALL have one of four looks. A bright cell SHALL act now. An orange cell SHALL act and replace or remove the owner's work. A grey cell SHALL have an action that cannot change anything now. An empty cell SHALL have no action. The look SHALL follow the current state at once. A press on a grey cell SHALL show a notice that says why and what to do first. The screens view and the bottom row SHALL keep their colours. A display cell is not an action cell.

#### Scenario: Pad cells on an empty pad are grey
- **WHEN** the selected pad is empty and the owner holds PAD BANK on Pads
- **THEN** `copy pad`, `chop pad` and `clear pad` are grey
- **AND** a press on `copy pad` says «Copy what? This pad holds nothing.»

#### Scenario: Remove all cuts without cuts is grey
- **WHEN** the chop has no cut and the owner holds PAD BANK on Chop
- **THEN** `remove all cuts` is grey and a press says «no cuts to remove»

#### Scenario: Load to pad on a folder is grey
- **WHEN** the Files cursor is on a folder and the owner holds PAD BANK
- **THEN** `load to pad`, `take file` and `chop file` are grey
- **AND** a press on `load to pad` says «RIGHT opens the folder»

#### Scenario: Erase hits during the count-in is grey
- **WHEN** the A1 count-in runs and the owner holds PAD BANK on A1
- **THEN** `erase` and `step` are grey and a press says «wait for the count-in»

#### Scenario: Destructive cells are orange
- **WHEN** the owner holds PAD BANK on Chop with cuts and a sound on the selected pad
- **THEN** `equal parts`, `cut by hits`, `fewer hits`, `remove all cuts` and `trim silence` are orange
- **AND** on Pads `clear pad` is orange

### Requirement: State cells and their states

The panel SHALL show a state for these cells only. The `count-in` display cell is not a state cell: its value is fixed.

| Cell | States |
| --- | --- |
| play range | to end, to cut, slice |
| loop play | on, off |
| cursor step | even, hits, cuts |
| hear as pad | on, off |
| play mode | 1 shot, gate |
| pitch gate | on, off |
| mark pad | on, off |
| strip view | Sound, Rhythm |
| pin sample | on, off |
| rows | used, all |
| listen file | on, off |
| star folder | on, off |

#### Scenario: Every state cell shows one of its states

- **WHEN** the owner holds PAD BANK on each view with a state cell
- **THEN** each cell of the table shows one of its listed states, and no other cell shows a state

### Requirement: P6 opens Step Edit on an empty A1

P6 `step` SHALL open and close Step Edit as Enter does. An existing empty A1 SHALL
permit Step Edit when no other mode owns input. An absent A1 or an active
recording pass SHALL make P6 grey. The notice SHALL name the current refusal.
A press during count-in SHALL say «wait for the count-in».

#### Scenario: P6 and F7 can add the first A1 step
- **WHEN** the owner creates an empty A1 and opens Step Edit with P6 or F7
- **THEN** a pad hit adds one step
- **AND** Undo removes that step
- **AND** the same entry request with no A1 leaves Step Edit closed

### Requirement: SMC-PAD selects one hit in Step Edit

P16 `next hit` SHALL select the next hit of the current pad and cell in Step Edit, and return to the first after the last. The screen SHALL show the selected index and velocity, also while the panel is open at 80×26 and 120×40. The cell SHALL stay grey outside Step Edit.

#### Scenario: The panel selects and removes the second hit

- **WHEN** the owner selects the second of two hits with P16 and hits its pad in Step Edit
- **THEN** the screen shows the second hit index and velocity before removal
- **AND** the first hit keeps its position and velocity, and Undo restores the second hit
