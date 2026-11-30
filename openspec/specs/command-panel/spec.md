# command-panel Specification

## Purpose
Provide SMC-PAD commands through the second pad bank while the first bank continues to play samples.

## Requirements

### Requirement: SMC-PAD second bank opens a command panel

With Hold panel off, the Master port SHALL map 16 second-bank notes to physical panel cells. An owner binding MAY replace a cell outside a question, except for P4 recovery on an idle screen. The first bound press SHALL reveal the hidden panel. P1 SHALL cancel A1 count-in before reveal. Later presses SHALL run one visible cell. Releases SHALL run no cell. A first-bank press SHALL hide the panel and keep its pad action and release. With Hold panel on, the hold SHALL control the panel.

#### Scenario: First second-bank hit only reveals the panel
- **WHEN** the owner starts transport and sends a second-bank press and release of a non-recovery cell while the panel is hidden
- **THEN** the panel appears in the pad-grid area and no cell action runs
- **AND** transport and sounding voices continue without a new hit or stop

#### Scenario: Two second-bank presses keep input order
- **WHEN** two second-bank presses reach the MIDI dispatcher before one UI redraw
- **THEN** the first reveals the panel without action and the second runs its visible cell once
- **AND** either release runs no cell

#### Scenario: First-bank hit leaves the panel and keeps its Gate
- **WHEN** the panel is visible and the owner presses a first-bank Gate pad, then releases it after a bank or screen change
- **THEN** the press hides the panel and sounds once at its normal physical position
- **AND** the original release ends that Gate once without releasing another pad

#### Scenario: P1 cancels count-in before panel reveal
- **WHEN** command P1 reaches the A1 overview during count-in with a hidden panel and the PAD BANK hold is off or unavailable
- **THEN** the first press cancels count-in, the overview stays open and the panel stays hidden
- **AND** a P1 press in the playing layer still plays its pad

### Requirement: Panel fixed cells keep physical positions

The panel SHALL show the 16 printed pad numbers. P1 SHALL identify the first exit action for the current state. P2 SHALL use Undo and P3 SHALL use Redo where available. Target selection and questions SHALL use their operation rows. P4 SHALL remain inactive when there is nothing to apply or accept. No panel cell SHALL run Panic.

#### Scenario: Fixed cells stay on the bottom row
- **WHEN** a player opens a work page with no active operation
- **THEN** the bottom row shows Close, Undo, Redo and an inactive P4
- **AND** P1 closes the panel and P3 runs Redo only when a step is available

#### Scenario: Cells show the device numbers
- **WHEN** the panel appears at either supported terminal size
- **THEN** the bottom-left cell shows 1 and the top-right cell shows 16

### Requirement: Panel configuration names logical actions

`config/panel.toml` SHALL name action pages, starting at page 1, with short labels and logical action IDs. The loader SHALL reject cells outside 1 through 12, repeated cells, unknown actions and labels with a line wider than eight terminal cells. It SHALL name the file and cell in a notice. A bad cell SHALL stay inactive while valid cells and pad play continue. A valid cell SHALL use normal action dispatch and existing confirmation checks.

#### Scenario: Invalid panel cells do not disable pad play
- **WHEN** a panel file names an unknown action and repeats a cell
- **THEN** each bad cell is inactive and a notice names its file and cell
- **AND** a valid screen cell still acts and first-bank pads still sound

#### Scenario: A destructive cell cannot confirm itself
- **WHEN** a panel cell requests a destructive action with an occupied target or other required question
- **THEN** the normal visible question opens without changing the target yet
- **AND** the same press cannot answer or bypass that question

### Requirement: Panel state belongs to its controller

The panel SHALL belong to the Master connection that revealed it. Another controller SHALL keep its own pads, buttons and held releases. Disconnect SHALL clear the SMC-PAD panel and its mark. Reconnect SHALL start hidden. Invalid shared MIDI state SHALL reject new panel presses but preserve earlier accepted Gate releases.

#### Scenario: Two controllers keep separate routes during panel use
- **WHEN** the SMC-PAD panel is visible and an X-Session control acts between SMC-PAD cell presses
- **THEN** the X-Session keeps its current action and no panel cell runs from that input
- **AND** held pads on either connection keep their own release target

#### Scenario: Disconnect clears the panel without a stuck Gate
- **WHEN** the SMC-PAD disconnects while its panel shows and one of its Gate pads is held
- **THEN** the panel and mark disappear and that Gate receives its original release once
- **AND** another device's held control remains active and a reconnect starts with a hidden panel

### Requirement: Configured symmetric pairs share a panel row

The shipped panel map SHALL identify both roles of each symmetric action pair.
The lower, earlier or negative role SHALL be left of its neighbor.
The layout check SHALL reject a split or reversed pair.

#### Scenario: Layout rejects a split or reversed panel pair
- **WHEN** one member of a shipped panel pair moves to a different row or the pair reverses
- **THEN** the layout check reports that the positions are invalid

### Requirement: Shipped panel labels use short words

Every shipped panel label SHALL use approved words in one or two lines.
A label of two words SHALL show each word on its own line.
Each line SHALL use at most eight cells.
A one-line cell, at a small size, SHALL show the label on its one line.
A label SHALL have one meaning on every screen.
The label check SHALL include fixed cells and the shipped panel file.

#### Scenario: Shipped labels fit the panel glossary
- **WHEN** a shipped panel label line exceeds eight cells or uses an unknown word
- **THEN** the label check fails

#### Scenario: A two-word label uses two lines
- **WHEN** the panel shows `join left` at 80×26 and at 120×40
- **THEN** the cell shows «join» on its first line and «left» on its second line

#### Scenario: A short two-word label also uses two lines
- **WHEN** the panel shows `copy pad` at 80×26 and at 120×40
- **THEN** the cell shows «copy» on its first line and «pad» on its second line

### Requirement: Panel views move with LEFT and RIGHT

With the panel open, LEFT and RIGHT SHALL browse adjacent pages without wrapping. Screens SHALL come first. The header SHALL list every available page in order, with the current page in brackets. Browsing SHALL preserve the selected object, playback and saved edits. A question SHALL take priority. In To pads, LEFT SHALL open Screens and P1 or Esc SHALL return to the plan. Closing the command layer SHALL reveal all 16 target pads.

#### Scenario: The panel opens on the screen actions
- **WHEN** a player opens the command layer on Chop
- **THEN** the panel opens on the applicable work page and shows all available pages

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
| Pads: Play | — · — · Rec mic · Rec output | Pad grid · Wave view · Pin wave · — | Play mode · Pitch gate · — · — | Close · Undo · Redo · — |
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

### Requirement: Visible questions answer with pads 1 and 4

Device P1 cancels and P4 confirms a visible question, except for normal MIDI binding edits. Those edits SHALL accept only keyboard confirmation. SMC-PAD recovery SHALL accept answers only from its Master or the keyboard. Pad answers SHALL work from either layer without a hold and with owner bindings. A release, another pad, PLAY or STOP SHALL NOT answer. Other pads SHALL stay silent. PLAY and STOP MAY keep their transport roles. Keyboard answers SHALL keep their rules.

#### Scenario: Pad 1 and pad 4 answer a visible question on the first hit
- **WHEN** a question accepts controller confirmation and the owner presses pad 1 or 4 from a hidden panel in separate runs
- **THEN** pad 1 cancels and pad 4 confirms through the normal question action
- **AND** neither press first reveals the panel or acts as an ordinary cell

#### Scenario: A question takes pads 1 and 4 without a hold
- **WHEN** a question that accepts controller confirmation is visible, the hold shortcut is on and PAD BANK is not held
- **THEN** device pads 1 and 4 from either note bank answer the question
- **AND** a hit on another pad stays silent and the question stays

#### Scenario: A panel action followed by pad 4 confirms only the question
- **WHEN** a destructive panel cell opens a question that accepts controller confirmation and device pad 4 arrives before the next redraw
- **THEN** pad 4 confirms only that visible question once
- **AND** no earlier cell action repeats and no second target changes

#### Scenario: PLAY and STOP do not answer a pad 1 and pad 4 question
- **WHEN** a question is visible and PLAY or STOP sends a tap
- **THEN** the context playback action runs where available
- **AND** the question and its target stay unchanged

#### Scenario: A held pad 4 release does not answer
- **WHEN** the owner holds device pad 4 as a Gate pad, a question opens and the owner releases the pad
- **THEN** the Gate sound ends once and the question stays open

### Requirement: Placement targets use the playing layer

An item in hand is a file, a recording, a copy or a swap. With an item in hand or an open Assign plan, a first-layer pad hit without a hold SHALL place the item on that pad. The existing placement result and questions SHALL apply. All 16 pads of the current bank SHALL be targets. Without a hold, LEFT and RIGHT SHALL change the target bank. Panel commands SHALL belong to the connection that owns the panel. Original held releases SHALL keep priority.

#### Scenario: All sixteen pads take an item in hand
- **WHEN** a file is in hand and the owner hits device pad 1, then takes another file and hits device pad 16
- **THEN** each pad gets its file with the existing placement result and no layer change

#### Scenario: Assign places slices on the playing layer and applies on a hold
- **WHEN** the owner opens Assign, hits device pads 1 and 16 without a hold, holds PAD BANK and presses pad 4
- **THEN** the plan places the next two slices on those pads and applies once
- **AND** pad 1 during the hold cancels the plan instead in a separate run

#### Scenario: LEFT and RIGHT change the Assign bank
- **WHEN** the owner opens Assign, releases PAD BANK and presses RIGHT
- **THEN** the next bank shows and a pad hit plans the next slice on that bank

#### Scenario: Target pads keep their connection and release
- **WHEN** another SMC-PAD sends a panel cancel or a held first-layer pad releases during target choice
- **THEN** the item stays in hand and the original held pad releases
- **AND** a later pad hit places the item as before

### Requirement: A hold in target mode shows the mode commands

During a PAD BANK hold with an item in hand, P1/P2/P3 SHALL show Cancel/Undo/Menu. Other cells SHALL be empty. To pads SHALL use its factory operation row. LEFT SHALL open Screens without changing targets or bank. P1 or Esc SHALL return to To pads. Help and questions SHALL take priority. With PAD BANK Off, the same controls SHALL follow a reveal. A playing-layer hit SHALL hide the panel and select its target.

#### Scenario: A hold in target mode shows only the mode commands
- **WHEN** an item is in hand and the owner holds PAD BANK
- **THEN** the panel shows Cancel, Undo and Menu on the control row and the other cells are empty
- **AND** a release without a hit keeps the item in hand

#### Scenario: Placement opens Screens without losing targets
- **WHEN** manual or ordered placement has pending targets and the player presses LEFT with the command panel open
- **THEN** Screens opens without changing the plan, selected method or target bank
- **AND** P1 or Esc returns to To pads, where P3 still runs Redo

#### Scenario: Help closes before the placement menu
- **WHEN** the player opens Screens and Help over a placement plan, then presses P1 three times
- **THEN** the first press closes Help and the second returns to To pads without changing targets
- **AND** the third press cancels placement without changing the pads

#### Scenario: A saved Back binding closes the placement menu
- **WHEN** a saved SMC-PAD cell runs Back with the placement menu open
- **THEN** it returns to To pads without changing targets
- **AND** a saved screen action keeps its own behavior, with no hint that it returns to targets

### Requirement: Assign shows its method and waits for the start pad

To pads SHALL be one operation with two entry methods on Sample. P13 starts manual placement and P14 starts ordered placement. Once the plan is open, the same positions SHALL identify the methods. Selecting the active method SHALL retain all planned targets. P4 SHALL only apply a valid plan. An existing replacement question SHALL identify occupied targets. P1 SHALL cancel the plan. Layer changes SHALL preserve the plan.

#### Scenario: Assign shows its method
- **WHEN** a player starts ordered placement and returns to the command layer
- **THEN** To pads shows the selected method and the same pending targets
- **AND** page browsing from Slice does not enter placement

#### Scenario: Apply waits for the start pad
- **WHEN** ordered placement has no start pad and the player presses P4
- **THEN** the plan remains open and the screen asks for a start pad

#### Scenario: Apply waits for a manual target
- **WHEN** manual placement has no valid target
- **THEN** P4 stays inactive and a press asks the player to hit a pad
- **AND** selecting a valid target makes Apply available

#### Scenario: Placement shows a saved binding's action
- **WHEN** a saved binding replaces a method cell with a screen action during placement
- **THEN** the cell names that screen action and shows no method selection state
- **AND** a press retains the saved action's behavior

### Requirement: The panel title keeps the screen name

While the panel shows, the title SHALL keep the current screen name, and the header above the cells SHALL name the panel view. Badges, the BPM and the mode line SHALL keep their own columns. Text that does not fit SHALL be cut at its end and SHALL NOT overwrite other text. While the panel shows, the LEFT and RIGHT hint SHALL name the panel views.

#### Scenario: The panel title names the screen without overlap
- **WHEN** the panel shows on Chop with LISTEN on, and on Files with a file in hand, at both supported sizes
- **THEN** the title names CHOP or FILES and each badge reads in full or cut at its end
- **AND** the LEFT and RIGHT hint names the panel views

### Requirement: Cells behind a question show only the answers

While a question is visible and the panel shows, device pad 1 SHALL read `no` and device pad 4 SHALL read `yes`. All other cells SHALL be empty.

#### Scenario: The panel behind a question shows no and yes
- **WHEN** a replace question opens from a panel cell
- **THEN** the panel shows `no` on pad 1, `yes` on pad 4 and no other label

### Requirement: Every mode shows its way out on a hold

A PAD BANK hold SHALL show the panel in all modes, including Help, project and folder lists, learning and text entry. In Full Help, the border SHALL show its controls. The panel SHALL show only cells that act. Device pad 1 SHALL close or cancel and keep the screen. In Help, cells 9 and 10 SHALL move. In a list, pad 4 SHALL open the selection. In learning, pad 4 SHALL stay a control to learn and Enter SHALL save the choice. Other cells SHALL be empty.

#### Scenario: A hold in Help shows the close cell
- **WHEN** Help shows and the owner holds PAD BANK
- **THEN** the help border shows device pad 1 for close and the navigation roles of device pads 5 and 6
- **AND** device pad 1 closes Help

#### Scenario: No mode is a dead end for the SMC-PAD
- **WHEN** the owner enters each current mode in separate runs and holds PAD BANK
- **THEN** the visible panel controls name device pad 1
- **AND** device pad 1 during the hold leaves that mode or closes its question

### Requirement: A learned panel cell shows its new action

When the owner binds an action to a SMC-PAD panel cell, the panel SHALL show that action on the cell instead of the shipped label. The learning prompt SHALL name the cell by the number printed on the device.

#### Scenario: A cell bound by learning shows the learned action
- **WHEN** the owner binds pad mode to the panel cell of device pad 6 and shows the screens view
- **THEN** the cell shows the pad mode label and no longer shows open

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

### Requirement: Destructive actions ask when work goes and name the undo

Before an action replaces cuts made by hand or removes a pad sound, the program SHALL ask, with P4 yes and P1 no. Cuts made by the program SHALL be replaced without a question. The question SHALL name what goes and the undo control. A question SHALL say «This cannot be undone.» only when no undo exists. After the action, a notice SHALL name the result and the undo control. The notice SHALL use the words of the last input device.

#### Scenario: Equal parts asks before it replaces hand cuts
- **WHEN** the owner made 4 cuts by hand and presses `equal parts`
- **THEN** a question asks «Replace 4 hand cuts with 2 equal parts? P2 undo brings them back.»
- **AND** after yes a notice says «4 cuts replaced · P2 undo brings them back»

#### Scenario: Cut by hits replaces program cuts without a question
- **WHEN** the chop has only cuts by parts and the owner presses `cut by hits`
- **THEN** the cuts change at once and no question shows

#### Scenario: The threshold knob asks before it replaces hand cuts
- **WHEN** the owner made cuts by hand and turns knob 7 on Chop
- **THEN** a question asks before any cut changes, and the cuts stay until the owner answers yes

#### Scenario: Clear pad asks for a pad with a sound
- **WHEN** the selected pad holds a sound and the owner presses `clear pad`
- **THEN** a question names the pad, and after yes a notice says «pad cleared · P2 undo brings it back»

#### Scenario: Copy onto a full pad names the undo
- **WHEN** the owner places a copy on a pad with a sound
- **THEN** the question names the undo and does not say «This cannot be undone.»

### Requirement: Undo says what came back

After undo on Chop, Pads or A1, a new notice SHALL replace the current notice. It SHALL say what came back, in the words of the action. With nothing to undo, the undo cell SHALL be grey and a press SHALL say «nothing to undo».

#### Scenario: Undo after cut by hits names the old slices
- **WHEN** `cut by hits` made 9 slices from 5 and the owner presses undo
- **THEN** the chop has 5 slices and the notice says «undo: 5 slices back (were 9)»

#### Scenario: Undo after a join names the split
- **WHEN** the owner joins slices 1 and 2 and presses undo
- **THEN** the notice says «undo: slices 1 and 2 split again»

#### Scenario: Undo with nothing to undo is grey
- **WHEN** nothing can be undone and the owner holds PAD BANK on Chop
- **THEN** the undo cell is grey and a press says «nothing to undo»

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

#### Scenario: Keyboard and P1 close the same top input
- **WHEN** the command panel is open over the Pattern overview and the player presses Esc or P1
- **THEN** the panel closes and the selected pattern, time step and overview stay on screen

#### Scenario: A question keeps priority over the panel and Help
- **WHEN** a question covers an open panel, with or without Help below it, and the player presses Esc or P1
- **THEN** that press declines the question
- **AND** the panel, Help and the operation below the question keep their state

### Requirement: State cells show the current state

A cell whose action changes a state SHALL show the current state below its label, in a colour that differs from the label. At 120×40 the cell SHALL show the two label words on two lines and the state on the third line. At 80×26 the cell SHALL show the label on one line and the state on the second line. The state SHALL follow the current state at once. The state cells SHALL be the cells of the table in "State cells and their states".

#### Scenario: Play range shows its state
- **WHEN** the owner holds PAD BANK on Chop at 120×40 and presses `play range`
- **THEN** the cell shows «play», «range» and «to end» before the press and «to cut» after it

#### Scenario: Loop play shows its state at 80×26
- **WHEN** the owner holds PAD BANK on Chop at 80×26 with the loop off and presses `loop play`
- **THEN** the cell shows «loop play» on its first line and «off» before the press and «on» after it on its second line

### Requirement: State cells and their states

State cells SHALL follow their logical actions and use the values below. Peak -1 dB SHALL show the number of target pads before a press. A saved binding SHALL keep the state of its bound action.

#### Scenario: Every state cell shows one of its states
- **WHEN** the player opens a page with a state cell
- **THEN** each state describes its logical action and immediately follows that action's current value

| Cells | States |
| --- | --- |
| Loop, Hear as pad, Pitch gate, Mark pad, Pin wave, Listen, Star folder, Rec mic, Rec output, Pad grid, Metronome, Mute return, Erase hits | on, off |
| Play range | to end, to cut, slice |
| Cursor step | even, hits, cuts |
| Play mode | 1 shot, gate |
| Wave view | Sound, Rhythm |
| Rows | used, all |
| Steps/sounds | steps, sounds |
| Record | off, count-in, recording, finishing |
| Peak -1 dB | number of target pads |

### Requirement: P6 opens Step Edit on an empty A1

On Steps, P5 `Step edit` SHALL open and close Step Edit as Enter does. An existing empty A1 SHALL
permit Step Edit when no other mode owns input. An absent A1 or an active
recording pass SHALL make P5 grey. The notice SHALL name the current refusal.
A press during count-in SHALL say «wait for the count-in».

#### Scenario: P6 and F7 can add the first A1 step
- **WHEN** the owner creates an empty A1 and opens Step Edit with P5 or F7
- **THEN** a pad hit adds one step
- **AND** Undo removes that step
- **AND** the same entry request with no A1 leaves Step Edit closed

### Requirement: SMC-PAD selects one hit in Step Edit

P16 `next hit` SHALL select the next hit of the current pad and cell in Step Edit, and return to the first after the last. The screen SHALL show the selected index and velocity, also while the panel is open at 80×26 and 120×40. The cell SHALL stay grey outside Step Edit.

#### Scenario: The panel selects and removes the second hit

- **WHEN** the owner selects the second of two hits with P16 and hits its pad in Step Edit
- **THEN** the screen shows the second hit index and velocity before removal
- **AND** the first hit keeps its position and velocity, and Undo restores the second hit

### Requirement: Pattern actions view

The Record and Steps groups SHALL use the Pattern rows in the shipped action table.
Both groups SHALL keep the bottom row. A page change SHALL leave the transport alone.

#### Scenario: Pattern actions view shows its cells
- **WHEN** the owner holds PAD BANK on the Pattern screen at 80x26 and 120x40
- **THEN** the Record page shows recording controls and RIGHT shows the grid and hit controls on Steps
- **AND** the bottom row shows Close, Undo, Redo and an inactive P4, and no cell says `A1` or setup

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

`Step edit` SHALL open and close Step Edit as Enter does.
`steps / sounds` SHALL switch the pads mode as Tab does, only in Step Edit. Outside Step Edit, that cell SHALL be grey.
`grid -` and `grid +` SHALL change the view as H and Y do.
`Record`, `Erase hits`, `Clear pat.`, `Tap tempo`, `metro` and `Rows` SHALL run pattern record, erasure, clear, tap tempo, the metronome and the all-rows switch.

#### Scenario: Pattern cells match the keyboard
- **WHEN** separate runs press each Pattern cell through raw MIDI and its key on the Pattern screen
- **THEN** each cell and its key give the same Step Edit, pads mode, view, recording, erasure, pattern, tempo, metronome and rows
- **AND** each question and notice names the control of the last input device

#### Scenario: Steps and sounds waits for Step Edit
- **WHEN** the owner presses `steps / sounds` outside Step Edit, then inside it
- **THEN** outside Step Edit the cell is grey, the pads mode does not change and a press says to open Step Edit
- **AND** inside Step Edit the press switches the pads mode and the badge follows

### Requirement: Count-in cell only shows the fixed count-in

The factory Record page SHALL show the fixed one-bar count-in beside its header. It SHALL use no action cell. A custom map MAY retain the count_in readout. That readout SHALL show one bar, run no action and add no history entry.

#### Scenario: Count-in cell shows one bar and does nothing
- **WHEN** a custom map retains the count_in readout and the player presses it
- **THEN** the readout remains one bar and no setting, pass, history entry or notice changes

### Requirement: Settings Choose shows its availability

The Settings action panel and Controller Help SHALL dim P5 Selected row on Audio and Input. On these tabs, a press of Selected row SHALL explain why there is no choice without changing the tab, row or value. The Selected row actions on MIDI and Paths SHALL stay the same.

#### Scenario: Settings Choose is dim on Audio and Input
- **WHEN** the owner opens the action panel on Audio and Input and presses P5 on each tab
- **THEN** Selected row is dim in the action panel and in Controller Help
- **AND** each press shows why there is no choice and leaves the tab, row and value unchanged
- **AND** P5 still opens the selected folder picker on Paths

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
