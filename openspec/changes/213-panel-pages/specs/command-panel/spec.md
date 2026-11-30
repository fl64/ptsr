## MODIFIED Requirements

### Requirement: Panel views move with LEFT and RIGHT

The screens page SHALL be first. Chop SHALL have Sample and Slice pages. Pads SHALL have Play and Edit pages. Pattern SHALL have Record and Steps pages. Files, FX and Settings SHALL each have one action page.
A reveal SHALL show the actions. LEFT and RIGHT SHALL select adjacent pages without wrap. The header SHALL put the current page name in square brackets. Neighbor names SHALL show a direction arrow.
A screen change SHALL show the actions of the new screen.
A question or the target view SHALL keep its cells, and LEFT and RIGHT SHALL do nothing.

#### Scenario: The panel opens on the screen actions
- **WHEN** the owner reveals the panel on Chop
- **THEN** the cells show the Chop actions
- **AND** the header names the screens view on the left

#### Scenario: LEFT and RIGHT move through the views
- **WHEN** the owner presses LEFT and RIGHT on the visible panel of Pads
- **THEN** LEFT shows the screens view and RIGHT shows the actions again
- **AND** one more RIGHT shows Edit and a further RIGHT keeps Edit

#### Scenario: A screen hit opens that screen with its actions
- **WHEN** the owner hits Files in the screens view
- **THEN** Files opens and the panel shows the Files actions

### Requirement: Each view has at most 12 actions

Each action page SHALL have at most 12 actions in cells 1 through 12.
Cells 1–4 SHALL be device pads 13–16, cells 5–8 device pads 9–12 and cells 9–12 device pads 5–8.
An action that does not fit SHALL go to its own screen or mode.
The loader SHALL accept a second layout row for Pattern Steps. It SHALL report extra rows for other views.
The shipped actions SHALL match the table. A dash is an empty cell.

#### Scenario: Shipped action pages match the table
- **WHEN** the layout test reads each view of the shipped panel file
- **THEN** each action group has the cells with the labels and actions of the table by device pad

#### Scenario: A second action page is rejected
- **WHEN** a panel file gives Chop a second layout row
- **THEN** a notice names the file and view, and the first page keeps its cells

| View | P5–P8 | P9–P12 | P13–P16 |
| --- | --- | --- | --- |
| Pads | edit pad, copy pad, chop pad, clear pad | swap pads, mark pad, mark bank, play mode | pitch gate, record output, hide pads, strip view |
| Pad edit | play mode, copy pad, pitch gate, reset pad | tone page, env page, filter page, source page | fx page, —, —, pin sample |
| Pattern Record | record, step, `erase`, tap | —, —, —, clear | —, metro, count-in, — |
| Pattern Steps | —, step, —, — | grid -, grid +, steps / sounds, — | rows, —, —, next hit |
| Files | load to pad, take file, listen file, chop file | star folder, —, —, — | —, —, —, — |
| Chop Sample | cut here, cut by hits, fewer hits, equal parts | put on pads, fill pads, edit slice, trim silence | `remove all cuts`, loop play, —, — |
| Chop Slice | norm, join left, join right, hear as pad | prev slice, next slice, —, — | —, loop play, play range, cursor step |
| Settings | choose, —, —, — | —, —, —, — | —, —, —, — |

### Requirement: Pattern actions view

The Record and Steps groups SHALL use the Pattern rows in the shipped action table.
Both groups SHALL keep the bottom row. A page change SHALL leave the transport alone.

#### Scenario: Pattern actions view shows its cells
- **WHEN** the owner holds PAD BANK on the Pattern screen at 80x26 and 120x40
- **THEN** the Record page shows recording controls and RIGHT shows the grid and hit controls on Steps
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
