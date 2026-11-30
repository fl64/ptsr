## MODIFIED Requirements

### Requirement: Panel fixed cells keep physical positions

The panel SHALL show the 16 printed pad numbers. P1 SHALL identify the first exit action for the current state. P2 SHALL use Undo and P3 SHALL use Redo where available. Target selection and questions SHALL use their operation rows. P4 SHALL remain inactive when there is nothing to apply or accept. No panel cell SHALL run Panic.

#### Scenario: Fixed cells stay on the bottom row
- **WHEN** a player opens a work page with no active operation
- **THEN** the bottom row shows Close, Undo, Redo and an inactive P4
- **AND** P1 closes the panel and P3 runs Redo only when a step is available

#### Scenario: Cells show the device numbers
- **WHEN** the panel appears at either supported terminal size
- **THEN** the bottom-left cell shows 1 and the top-right cell shows 16

### Requirement: Panel views move with LEFT and RIGHT

The panel SHALL show Screens and then the work pages for the current screen. Each page name SHALL appear in square brackets when selected. With the panel open, LEFT and RIGHT SHALL move by one adjacent page without wrapping. Browsing a page SHALL preserve the selected object, playback and any saved edit. A target or question SHALL take precedence over browsing. Closing the command layer during placement SHALL reveal all 16 target pads.

#### Scenario: The panel opens on the screen actions
- **WHEN** a player opens the command layer on Chop
- **THEN** the panel opens on the applicable work page and identifies its available neighbors

#### Scenario: LEFT and RIGHT move through the views
- **WHEN** a player moves right from Play on Pads twice
- **THEN** the panel shows Edit and then Organize
- **AND** another move to the right keeps Organize open

#### Scenario: A screen hit opens that screen with its actions
- **WHEN** a player selects Files in Screens
- **THEN** the Files page opens with the current selection

### Requirement: The screens view opens screens and global actions

Screens SHALL group work screens, program actions and files as shown in the factory table. P6 SHALL show Project and open the project list. Selecting Settings again SHALL preserve the current tab. Save, Project and Exit SHALL appear only on Screens. Help SHALL keep its controller route. The factory map SHALL leave unused cells empty.

#### Scenario: Global actions live in the screens view
- **WHEN** a player opens Screens
- **THEN** the file row shows Save, Project and Files
- **AND** Exit appears on the program row

#### Scenario: Setup keeps Settings open on a second selection
- **WHEN** a player opens Settings, changes tabs and selects Settings on Screens again
- **THEN** the Settings actions use the selected tab and F12 keeps its existing toggle

### Requirement: Each view has at most 12 actions

Each factory page SHALL have at most twelve action cells above its bottom row. The factory map SHALL use the positions below. A position label identifies the logical action. For a choice or toggle, the cell SHALL show the result or value for the current state. Invalid configuration SHALL NOT replace a valid page. A saved owner binding SHALL retain its action, and its label and hints SHALL describe that action.

#### Scenario: Shipped action pages match the table
- **WHEN** the application loads its factory map at either supported terminal size
- **THEN** the 12 work and navigation pages use the following positions
- **AND** the grid has no row captions, extra dividers or group legend

| Page or mode | P13–P16 | P9–P12 | P5–P8 | P1–P4 |
| --- | --- | --- | --- | --- |
| Chop: Sample | By hand · In order · — · — | Trim start · Trim end · Reset trim · Trim silence | Cut by hits · Fewer hits · Equal parts · Clear cuts | Close · Undo · Redo · — |
| Chop: Slice | Prev slice · Next slice · Cursor step · — | Play range · Loop · Hear as pad · — | Cut here · Join left · Join right · — | Close · Undo · Redo · — |
| Screens | Pads · Chop · Patterns · FX | Settings · Help · — · Exit | Save · Project · Files · — | Close · Undo · Redo · — |
| Pads: Play | — · — · Rec mic · Rec output | Pad grid · Wave/rhythm · Pin wave · — | Play mode · Pitch gate · — · — | Close · Undo · Redo · — |
| Pads: Edit | Tone · Sound · Peak -1 dB · — | Envelope · Filter · Pad FX · — | Source · Chop pad · — · — | Close · Undo · Redo · — |
| Pads: Organize | Mark pad · Mark bank · — · — | Copy pad · Swap pads · — · — | — · — · — · Clear pad | Close · Undo · Redo · — |
| Files | Star folder · — · — · — | Load to pad · Take file · — · — | Listen · Chop file · — · — | Close · Undo · Redo · — |
| Patterns: Record | — · — · — · Clear pat. | Tap tempo · Metronome · — · — | Record · Erase hits · — · — | Close · Undo · Redo · — |
| Patterns: Steps | — · — · — · Next hit | Grid - · Grid + · Rows · — | Step edit · Steps/sounds · — · — | Close · Undo · Redo · — |
| FX | Mute return · — · — · — | — · — · — · — | — · — · — · — | Close · Undo · Redo · — |
| Settings | — · — · — · — | — · — · — · — | Selected row · — · — · — | Close · Undo · Redo · — |
| Help | — · — · — · — | — · — · — · — | Up · Down · — · — | Close · — · — · — |

#### Scenario: A second action page is rejected
- **WHEN** a configuration gives Settings a second action page
- **THEN** the application reports the invalid entry and keeps the valid pages

### Requirement: P1 leaves the active mode first

P1 SHALL act on the top input state. Its label SHALL describe what the press does. Use Close to dismiss a panel, list or Help, Cancel to discard a pending operation and No to decline a question. The panel SHALL keep a specific recovery label when a save fails. Leaving a completed edit SHALL retain its values. A regular pad hit in the playing layer SHALL retain its sound except when that layer selects a target or answers a question.

#### Scenario: P1 stops the A1 erase and stays on A1
- **WHEN** erase is active and a player presses P1 in the panel
- **THEN** erase stops and the pattern remains on screen

#### Scenario: P1 cancels a copy and stays on Pads
- **WHEN** a copy is pending and the player presses Cancel
- **THEN** the selection remains on Pads and no target changes

#### Scenario: Close Help before canceling placement
- **WHEN** a player opens Help over a slice placement plan and presses P1 twice
- **THEN** the first P1 says Close and closes Help without losing the plan
- **AND** the second P1 says Cancel and discards the plan without changing a pad

### Requirement: Assign shows its method and waits for the start pad

To pads SHALL be one operation with two entry methods on Sample. P13 starts manual placement and P14 starts ordered placement. Once the plan is open, the same positions SHALL identify the methods. Selecting the active method SHALL retain all planned targets. P4 SHALL only apply a valid plan. An existing replacement question SHALL identify occupied targets. P1 SHALL cancel the plan. Layer changes SHALL preserve the plan.

#### Scenario: Assign shows its method
- **WHEN** a player starts ordered placement and returns to the command layer
- **THEN** To pads shows the selected method and the same pending targets
- **AND** page browsing from Slice does not enter placement

#### Scenario: Apply waits for the start pad
- **WHEN** ordered placement has no start pad and the player presses P4
- **THEN** the plan remains open and the screen asks for a start pad

## ADDED Requirements

### Requirement: Related commands share a row

Related factory actions SHALL occupy the same physical row. On Chop, knobs 3 and 4 SHALL keep their roles for the selected slice bounds. On Sample, trim commands SHALL act on the whole sample. On Slice, P10 SHALL show the loop state. Both joins SHALL act directly. No other page SHALL have a second factory loop switch. The panel SHALL keep the existing keyboard shortcuts and original held-note releases.

#### Scenario: Adjust a loop and join the selected slice
- **WHEN** a player selects a slice with a right neighbor, enables Loop, moves a bound and presses P7 on Slice
- **THEN** the right neighbor joins the selected slice and the panel remains on Slice
- **AND** the next keyboard or controller preview uses the resulting bounds

### Requirement: Operation layouts appear only during the task

Target selection, lists, questions, learning, map editing and text input SHALL take the positions below only while active. The normal work pages SHALL not include these operation layouts in their arrow order. A cell with several alternatives SHALL show only the applicable action. In an empty project list P4 SHALL offer to create a project.

#### Scenario: Browse pages without entering a task
- **WHEN** a player visits each work page without starting a task
- **THEN** no target picker, question, learn mode or text input opens
- **AND** entering a task by its command shows its operation layout

| Page or mode | P13–P16 | P9–P12 | P5–P8 | P1–P4 |
| --- | --- | --- | --- | --- |
| To pads | By hand · In order · — · — | — · — · — · — | — · — · — · — | Cancel · Undo · Redo · Apply |
| Select a pad | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · Undo · Menu · — |
| List | — · — · — · — | — · — · — · — | — · — · — · — | Close · — · — · Open / Pick |
| Question | — · — · — · — | — · — · — · — | — · — · — · — | No / Close · — · — · Yes / Retry |
| Learn | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |
| SMC map | — · — · — · — | — · — · — · — | Choose · `Remove` · — · — | Close / Cancel · — · — · Confirm |
| Text input | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |

### Requirement: Pad tools use the selected pad

On Pads, Peak -1 dB SHALL use the selected pad's slice and the same matching rules as Chop normalization. It SHALL name the number of affected pads, preserve pad volumes and source data, and create one undo step. An empty or unavailable selection SHALL disable the cell. Ctrl+G on Pads SHALL run the same action. The existing Chop shortcut and custom action SHALL retain their behavior.

#### Scenario: Peak adjustment follows the selected pad
- **WHEN** the player selects a loaded slice pad while another slice is selected in Chop and presses Peak -1 dB
- **THEN** only the pads of the selected pad's slice receive the sound gain
- **AND** one Undo restores their gain and their volume controls and source data stay intact

#### Scenario: Empty pads cannot change the peak
- **WHEN** the player selects an empty pad and presses Peak -1 dB or Ctrl+G
- **THEN** no gain changes and the screen asks for a loaded slice pad

### Requirement: Microphone capture has a panel toggle

On Pads Play, Rec mic SHALL start microphone capture with one press and stop it with the next press. Its cell SHALL show the capture state. Rec output SHALL keep its own toggle and state. A press for the other source during capture SHALL retain the active source and show the existing refusal. The dedicated record hold and its release SHALL keep their behavior.

#### Scenario: The microphone cell toggles capture
- **WHEN** the player presses Rec mic on Pads Play twice
- **THEN** the first press starts microphone capture and the second stops it
- **AND** each cell state identifies the active source
