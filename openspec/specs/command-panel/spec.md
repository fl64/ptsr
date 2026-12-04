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

The panel SHALL draw 16 cells in the physical pad order. Each cell SHALL show the number printed on the device for that pad. The bottom row SHALL contain the fixed controls. Device pad 1 leaves the current level. Pads 2, 3 and 4 run undo, redo and accept. Redo SHALL be dim when no applicable step waits. Pad 4 SHALL be empty when the view has nothing to accept. The panel SHALL NOT show Panic.

#### Scenario: Fixed cells stay on the bottom row
- **WHEN** the owner changes panel views or screens
- **THEN** device pads 1 through 4 keep leave, undo, redo and accept in physical left-to-right order
- **AND** P3 runs Redo when a step waits, and no cell shows Panic

#### Scenario: Cells show the device numbers
- **WHEN** the panel shows at either supported size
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

The screens view SHALL come first. Pads SHALL have the pages Pad and Edit. Each other screen SHALL have one action page. Opening the panel or changing screens SHALL show the first action page of that screen. LEFT and RIGHT SHALL select adjacent pages without wrap. The header SHALL show the current page name in square brackets and a direction arrow for each neighbor. A question SHALL keep its cells and ignore LEFT and RIGHT.

#### Scenario: The panel opens on the screen actions
- **WHEN** the owner reveals the panel on Chop
- **THEN** the cells show the Chop actions
- **AND** the header names the screens view on the left and no page on the right

#### Scenario: LEFT and RIGHT move through the views
- **WHEN** the owner presses LEFT and RIGHT on the visible panel of Pads
- **THEN** LEFT shows the screens view and RIGHT shows the Pad page again
- **AND** one more RIGHT shows Edit and a further RIGHT keeps Edit

#### Scenario: A screen hit opens that screen with its actions
- **WHEN** the owner hits `files` in the screens view
- **THEN** Files opens and the panel shows the Files actions

### Requirement: The screens view opens screens and global actions

The screens view SHALL show the cells of the screens table. The cell of the open screen SHALL be bright white. `project` SHALL open the project list. `help` SHALL open Controller Help. Global actions SHALL appear only in the screens view. The screens view SHALL NOT show learn or a screen that does not exist.

#### Scenario: Global actions live in the screens view
- **WHEN** the owner visits the screens view and every action page of each screen
- **THEN** `save`, `project` and `exit` appear only in the screens view
- **AND** no action page shows help or learn, and no cell says `mixer`

#### Scenario: Setup keeps Settings open on a second selection
- **WHEN** the owner selects P5 `settings`, changes the Settings tab and selects `settings` again
- **THEN** both selections show the Settings actions and keep Settings open
- **AND** the second selection keeps the current tab
- **AND** F12 still closes Settings

#### Scenario: The open screen is white in the screens view
- **WHEN** the owner opens the screens view from Chop
- **THEN** `chop` is bright white and the other screen cells keep the screens colour

| Row | Cells |
| --- | --- |
| P13–P16 | pads, chop, pattern, fx |
| P9–P12 | files, project, save, — |
| P5–P8 | settings, help, —, exit |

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

A one-hit operation is a copy, a swap, a file or a recorded take in hand, or `to pads`. During it, a first-layer pad hit SHALL place the item, and all 16 pads of the bank SHALL be targets. With the panel open, device pads 5 to 16 SHALL also place the item without sound. The panel SHALL then show the action page again. The existing results, questions, connection ownership and held releases SHALL apply. A placement by hand SHALL accept the same targets, and each hit SHALL place one slice.

#### Scenario: All sixteen pads take an item in hand
- **WHEN** the owner takes a file and hits playing-layer device pad 1
- **AND** the owner takes another file and hits playing-layer device pad 16
- **THEN** each pad gets its file with the existing placement result and no layer change

#### Scenario: Command layer pads 5 to 16 take a copy
- **WHEN** the owner presses `copy pad` on the open panel and then device pad 14 without a layer change
- **THEN** pad 14 gets the copy with the existing placement result and no sound
- **AND** the panel shows the Pad page again

#### Scenario: Pads 1 to 4 need the playing layer
- **WHEN** a copy is in hand, the panel is open and the owner presses device pad 1
- **THEN** the copy is cancelled and no pad changes
- **AND** in a separate run, PAD BANK and device pad 1 place the copy on pad 1

#### Scenario: Assign places slices on the playing layer and applies on a hold
- **WHEN** the owner opens a keyboard placement by hand
- **AND** hits playing-layer device pads 1 and 16
- **THEN** the next two slices are on those pads at once, and the panel shows no apply cell
- **AND** pad 1 on the open panel reads `place off` and ends the placement

#### Scenario: LEFT and RIGHT change the Assign bank
- **WHEN** the owner presses `to pads` and then RIGHT
- **THEN** the next bank shows and a pad hit places the slices from that bank

#### Scenario: Target pads keep their connection and release
- **WHEN** another SMC-PAD sends a panel cancel or a held first-layer pad releases during target choice
- **THEN** the item stays in hand and the original held pad releases
- **AND** a later pad hit places the item as before

### Requirement: The panel title keeps the screen name

The screen title SHALL stay visible under the panel. The panel header SHALL name the active view or target operation. Badges, tempo and the mode line SHALL keep their columns. Text SHALL stop at its column boundary. LEFT and RIGHT hints SHALL name page navigation with action cells, and bank navigation with target pads.

#### Scenario: The panel title names the screen without overlap
- **WHEN** the panel shows on Chop with LISTEN on, and on Files with a file in hand, at both supported sizes
- **THEN** the title names CHOP or FILES and each badge reads in full or cut at its end
- **AND** the LEFT and RIGHT hint names pages on Chop and banks with a file in hand

### Requirement: Cells behind a question show only the answers

While a question is visible and the panel shows, device pad 1 SHALL read `no` and device pad 4 SHALL read `yes`. All other cells SHALL be empty.

#### Scenario: The panel behind a question shows no and yes
- **WHEN** a replace question opens from a panel cell
- **THEN** the panel shows `no` on pad 1, `yes` on pad 4 and no other label

### Requirement: Every mode shows its way out on a hold

A PAD BANK hold SHALL reveal the applicable controls in every mode. Preset 3 SHALL keep them visible while its verified lamp is on. P1 SHALL name the top exit or remain empty on Screens. Help SHALL show its controls in the border, with P5 and P6 for navigation. Lists SHALL use P4 to accept. Learning and recovery SHALL keep their existing rules. Grey cells SHALL explain the refusal.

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
- **WHEN** the owner binds pad mode to the panel cell of device pad 10 and shows the screens view
- **THEN** the cell shows the pad mode label and no longer shows `project`

### Requirement: Panel cells have four looks

A panel cell SHALL have one of four looks. A bright cell SHALL act now. An orange cell SHALL act and remove the owner's work. A grey cell SHALL have an action that cannot act now, and a press SHALL say why and what to do first. An empty cell SHALL have no action. A bright cell that shows the current choice SHALL be white. Only `clear pad`, `clear cuts`, `clear pattern` and `exit` SHALL be orange.

#### Scenario: Pad cells on an empty pad are grey
- **WHEN** the selected pad is empty and the owner opens the panel on Pads
- **THEN** `copy pad`, `chop pad`, `clear pad`, `play mode` and `pitch gate` are grey
- **AND** a press on `copy pad` says «Copy what? This pad holds nothing.»

#### Scenario: Remove all cuts without cuts is grey
- **WHEN** the chop has no cut and the owner opens the panel on Chop
- **THEN** `clear cuts` and `to pads` are grey and a press on `clear cuts` says «no cuts to remove»

#### Scenario: Load to pad on a folder is grey
- **WHEN** the Files cursor is on a folder and the owner opens the panel
- **THEN** `load to pad`, `take file` and `chop file` are grey
- **AND** a press on `load to pad` says «P14 opens the folder»

#### Scenario: Erase hits during the count-in is grey
- **WHEN** the A1 count-in runs and the owner opens the panel on Pattern
- **THEN** `erase hits` and `place hits` are grey and a press says «wait for the count-in»

#### Scenario: Destructive cells are orange
- **WHEN** the owner opens the panel on Chop with cuts and on Pads with a sound on the selected pad
- **THEN** `clear cuts` and `clear pad` are orange
- **AND** `auto cut`, `trim silence`, `join left` and `join right` are not orange

### Requirement: Destructive actions ask when work goes and name the undo

Before replacing hand cuts or removing a pad sound, the program SHALL ask. P4 SHALL mean yes and P1 SHALL mean no. Cuts made by the program SHALL be replaced without a question. The question SHALL name what goes and the undo control. A question SHALL say «This cannot be undone.» only when no undo exists. After the action, a notice SHALL name the result and the undo control. The notice SHALL use the words of the last input device. The question, the cell and the notice SHALL use the same verb.

#### Scenario: Equal parts asks before it replaces hand cuts
- **WHEN** the owner made 4 cuts by hand and presses `auto cut` with the method equal parts at 2
- **THEN** a question asks «Replace 4 hand cuts with 2 equal parts? P2 undo brings them back.»
- **AND** after yes a notice says «4 cuts replaced · P2 undo brings them back»

#### Scenario: Cut by hits replaces program cuts without a question
- **WHEN** the chop has only cuts by parts and the owner presses `auto cut` to cut by hits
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
- **WHEN** `auto cut` by hits made 9 slices from 5 and the owner presses undo
- **THEN** the chop has 5 slices and the notice says «undo: 5 slices back (were 9)»

#### Scenario: Undo after a join names the split
- **WHEN** the owner joins slices 1 and 2 and presses undo
- **THEN** the notice says «undo: slices 1 and 2 split again»

#### Scenario: Undo with nothing to undo is grey
- **WHEN** nothing can be undone and the owner opens the panel on Chop
- **THEN** the undo cell is grey and a press says «nothing to undo»

### Requirement: P1 leaves the active mode first

Device pad 1 on the open panel SHALL leave the top state first. The order SHALL be a question, Help or a list, a one-hit operation or an Assign plan, a work mode, an action page. The screen SHALL stay. The next press SHALL leave the next level.
Leaving a work mode SHALL keep all changes made in it. A notice SHALL say that the changes stay.

#### Scenario: P1 stops the A1 erase and stays on A1
- **WHEN** erasure is on in A1 and the owner presses device pad 1 on the open panel
- **THEN** erasure is off, A1 stays on the screen and a notice says `erase off · the changes stay`

#### Scenario: P1 cancels a copy and stays on Pads
- **WHEN** a copy is in hand on Pads and the owner presses device pad 1 on the open panel
- **THEN** the copy is cancelled and Pads stays on the screen

#### Scenario: Mark off keeps the changes
- **WHEN** three pads are marked, the owner presses `play mode` and then P1 `mark off`
- **THEN** no pad is marked and the three pads keep the new play mode
- **AND** the next P1 press opens the screens view

#### Scenario: P1 closes Help before it cancels an operation
- **WHEN** a copy is in hand, Help is open over it and the owner presses device pad 1 twice
- **THEN** the first press says `close` and closes Help with the copy still in hand
- **AND** the second press says `cancel` and cancels the copy

#### Scenario: Close Help before canceling placement
- **WHEN** Help covers a slice plan and the owner presses P1 twice
- **THEN** the first press closes Help and keeps the plan
- **AND** the second press cancels the plan without changing a pad

#### Scenario: Keyboard and P1 close the same top input
- **WHEN** Step Edit owns input and the owner presses Esc or P1 in separate runs
- **THEN** Step Edit closes and the pattern, step position and existing hits stay

#### Scenario: A question keeps priority over the panel and Help
- **WHEN** a question covers a panel, with or without Help, and the owner presses Esc or P1
- **THEN** the press declines only the question and keeps the lower states
- **AND** declining a To pads replacement also ends that pending operation, without changing a pad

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

### Requirement: SMC-PAD selects one hit in Step Edit

P10 `next hit` SHALL select the next hit of the current pad and cell in Step Edit, and return to the first after the last. The screen SHALL show the selected index and velocity, also while the panel is open at 80×26 and 120×40. The cell SHALL stay grey outside Step Edit.

#### Scenario: The panel selects and removes the second hit

- **WHEN** the owner selects the second of two hits with P10 and hits its pad in Step Edit
- **THEN** the screen shows the second hit index and velocity before removal
- **AND** the first hit keeps its position and velocity, and Undo restores the second hit

### Requirement: Pattern cells act as their keys

`place hits` SHALL open and close Step Edit as Enter does.
`pads are` SHALL switch the pads mode as Tab does, only in Step Edit. Outside Step Edit, that cell SHALL be grey.
`erase hits`, `clear pattern`, `metro` and `empty rows` SHALL run pattern erasure, clear, the metronome and the all-rows switch.

#### Scenario: Pattern cells match the keyboard
- **WHEN** separate runs press each Pattern cell through raw MIDI and its key on the Pattern screen
- **THEN** each cell and its key give the same Step Edit, pads mode, erasure, pattern, metronome and rows
- **AND** each question and notice names the control of the last input device

#### Scenario: Steps and sounds waits for Step Edit
- **WHEN** the owner presses `pads are` outside Step Edit, then inside it
- **THEN** outside Step Edit the cell is grey, the pads mode does not change and a press says to turn on place hits
- **AND** inside Step Edit the press switches the pads mode and the badge follows

### Requirement: Settings Choose shows its availability

The Settings page and Controller Help SHALL dim P5 choose on Audio and Input. A press there SHALL explain the refusal and change no tab, row or value. On MIDI and Paths, choose SHALL keep its existing safe-row actions.

#### Scenario: Settings Choose is dim on Audio and Input
- **WHEN** the owner opens the action panel on Audio and Input and presses P5 on each tab
- **THEN** choose is dim in the action panel and in Controller Help
- **AND** each press shows why there is no choice and leaves the tab, row and value unchanged
- **AND** P5 still opens the selected folder picker on Paths

### Requirement: Related commands share a row

Related factory actions SHALL share one physical row. Chop SHALL group whole-sample operations, listening and selected-slice operations in separate rows. Knobs 3 and 4 SHALL retain the slice bounds. Loop SHALL appear only on Chop, on P12. Both joins SHALL act directly. Keyboard shortcuts and earlier held-note releases SHALL stay unchanged.
P9 SHALL switch cursor step and P10 SHALL select the next slice. Knob 1 SHALL also select the slice under the cursor.

#### Scenario: Adjust a loop and join the selected slice
- **WHEN** a player selects a slice with a right neighbor, enables Loop, moves a bound and presses P7 on Chop
- **THEN** the right neighbor joins the selected slice and the panel remains on Chop
- **AND** the next keyboard or controller preview uses the resulting bounds

#### Scenario: Cursor step stays available on the single Chop page
- **WHEN** the owner presses P9 on the Chop action page through the factory SMC-PAD profile
- **THEN** the cursor step changes as its keyboard action does, without a second action page
- **AND** P10 selects the next slice and knob 1 moves the cursor and selects its slice

### Requirement: Operation layouts appear only during the task

Target choice, lists, questions, learning, map editing and text entry SHALL use operation layouts only while active. They SHALL stay outside the normal page order. Target views SHALL show pads 5 to 16 above cancel, undo and redo. P4 SHALL show by hand for a new To pads operation, Apply for a manual plan, and remain empty for other one-hit operations. Lists, questions, learning and recovery SHALL keep their existing control rows.

#### Scenario: Browse pages without entering a task
- **WHEN** a player visits each work page without starting a task
- **THEN** no target picker, question, learn mode or text input opens
- **AND** entering a task by its command shows its operation layout

| Page or mode | P13–P16 | P9–P12 | P5–P8 | P1–P4 |
| --- | --- | --- | --- | --- |
| To pads | Target pads | Target pads | Target pads | Cancel · Undo · Redo · By hand |
| Manual plan | Target pads | Target pads | Target pads | Cancel · Undo · Redo · Apply |
| Select a pad | Target pads | Target pads | Target pads | Cancel · Undo · Redo · — |
| List | — · — · — · — | — · — · — · — | — · — · — · — | Close · — · — · Open / Pick |
| Question | — · — · — · — | — · — · — · — | — · — · — · — | No / Close · — · — · Yes / Retry |
| Learn | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |
| SMC map | — · — · — · — | — · — · — · — | Choose · `Remove` · — · — | Close / Cancel · — · — · Confirm |
| Text input | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |

### Requirement: Pad tools use the selected pad

On Pads, Peak -1 dB SHALL use the sample of the selected pad and the same rules as Chop normalization. It SHALL name the number of affected pads, preserve pad volumes and source data, and create one undo step. An empty or unavailable selection SHALL disable the cell. Ctrl+G on Pads SHALL run the same action. The existing Chop shortcut and custom action SHALL retain their behavior.

#### Scenario: Peak adjustment follows the selected pad
- **WHEN** the player selects a loaded slice pad while a pad of another file is loaded and presses Peak -1 dB
- **THEN** only the pads of the selected pad's sample receive the sound gain
- **AND** one Undo restores their gain and their volume controls and source data stay intact

#### Scenario: Empty pads cannot change the peak
- **WHEN** the player selects an empty pad and presses Peak -1 dB or Ctrl+G
- **THEN** no gain changes and the screen asks for a loaded slice pad

### Requirement: Microphone capture has a panel toggle

On the Pads Pad page, P15 rec mic SHALL start microphone capture and stop it on the next press. P16 rec output SHALL keep its toggle. Both cells SHALL show their capture state. A conflicting source request SHALL keep the active source and show the existing refusal. The RECORD hold and its release SHALL keep their behavior.

#### Scenario: The microphone cell toggles capture
- **WHEN** the player presses Rec mic on the Pads Pad page twice
- **THEN** the first press starts microphone capture and the second stops it
- **AND** each cell state identifies the active source

### Requirement: Target view shows pads and fixed controls

During a one-hit operation, the open panel SHALL show target pads 5 to 16 of the current bank. Each pad SHALL show its target mark. The bottom row SHALL show `cancel`, undo and redo. Pad 4 SHALL be empty. For `to pads` it SHALL read `by hand` before the first hit and `apply` in a plan by hand. The header SHALL name the operation and say that pads 1 to 4 need the playing layer. The view SHALL show no action cell and no menu cell.

#### Scenario: Target view shows pads without a menu cell
- **WHEN** an item is in hand and the owner opens the panel
- **THEN** the panel area shows the pads of rows 2 to 4 and `cancel`, undo and redo on the bottom row
- **AND** no cell says `menu` and a close without a hit keeps the item in hand

### Requirement: P1 names the result of the press

The P1 label SHALL name the result of the press. A question SHALL use `no`. Help and lists SHALL use `close`. Pending operations and plans SHALL use `cancel`. Work modes SHALL use `mark off`, `place off`, `erase off`. Action pages SHALL use `screens`. `cancel` SHALL appear only when the press discards a pending operation. On the screens view P1 SHALL be empty.

#### Scenario: P1 names the result of the press
- **WHEN** the owner reads P1 on an action page, in mark mode, with a copy in hand and behind a question in separate runs
- **THEN** P1 reads `screens`, `mark off`, `cancel` and `no`
- **AND** no view reads `back` or `done` on P1

#### Scenario: P1 on an action page opens the screens view
- **WHEN** the owner presses P1 on the Edit page of Pads with no mode active
- **THEN** the screens view opens in one press and P1 is empty there

### Requirement: LEFT and RIGHT follow what the panel area shows

In a work mode, LEFT and RIGHT SHALL move only between the action pages of the screen. In the one-hit view, the panel area shows pads, and LEFT and RIGHT SHALL change the pad bank.

#### Scenario: Mark mode moves between Pad and Edit only
- **WHEN** mark mode is on and the owner presses RIGHT, then LEFT twice on the visible panel
- **THEN** the panel shows Edit, then Pad, and the second LEFT keeps Pad
- **AND** the marks stay

#### Scenario: LEFT and RIGHT change the bank in the one-hit view
- **WHEN** a copy is in hand, the panel is open and the owner presses RIGHT
- **THEN** the panel area shows the pads of the next bank and a hit on device pad 14 places the copy there

### Requirement: A cell does not repeat a knob or a button tap

A shipped action cell SHALL NOT run an action that a knob of the SMC-PAD profile changes on the same screen. It SHALL NOT run an action that a tap of PLAY, STOP, RECORD, LEFT or RIGHT runs on that screen with the panel open. A cell MAY repeat a button hold, because the screen does not show a hold.

#### Scenario: No action page repeats a knob role
- **WHEN** the layout test compares each shipped action page with the knob roles of the SMC-PAD profile for that screen
- **THEN** no cell runs trim start, trim end, the view grid, the tempo or the hit threshold step
- **AND** `rec mic` and `metro` stay as cells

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

### Requirement: Mark mode follows the marks

Mark mode SHALL be on while marking is on or a pad is marked. `mark pads` SHALL start marking as M does. `mark off` SHALL drop all marks as Esc does. `mark all 16` SHALL act as Ctrl+A. In mark mode, `clear pad` SHALL read `clear` and the number of marked pads with a sound.

#### Scenario: Mark all marks the bank without a pad hit
- **WHEN** the owner presses `mark all 16` and then `play mode` on the open panel
- **THEN** all pads of the bank with a sound get the new play mode and one Undo restores them
- **AND** the owner used no layer change

#### Scenario: Clear names the number of marked pads
- **WHEN** 16 pads are marked and 12 of them hold a sound
- **THEN** the cell on device pad 8 reads «clear 12 pads» and is orange

### Requirement: To pads places all slices from one pad hit

`to pads` SHALL start a one-hit operation. A pad hit SHALL put slice 1 on that pad and the other slices after it with the existing in-order placement rules. The placement SHALL apply at once, after a question that gives the number of target pads with a sound. One Undo SHALL restore all targets. `to pads` SHALL be grey without cuts. Before the first hit, P4 SHALL read `by hand` and SHALL open the plan by hand.

#### Scenario: To pads places the slices from the hit pad
- **WHEN** the chop has 9 slices, the bank is empty and the owner presses `to pads` and then device pad 13 on the open panel
- **THEN** slices 1 to 9 are on pads 13 to 16, 9 to 12 and 5 without a further press
- **AND** the panel shows the Chop page again and a notice names the count, the first and the last pad and the undo

#### Scenario: To pads asks before it replaces sounds
- **WHEN** three target pads hold sounds and the owner presses `to pads` and a pad
- **THEN** a question says that 3 pads are replaced and names the undo
- **AND** P1 keeps all pads and ends the operation

#### Scenario: A keyboard plan keeps apply on pad 4
- **WHEN** the owner opens an Assign plan in order from the keyboard and opens the panel before a start pad hit
- **THEN** P4 reads `apply` in grey and a press says «hit the start pad first»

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

### Requirement: Place hits opens Step Edit on an empty A1

P5 `place hits` SHALL open and close Step Edit as Enter does. An existing empty A1 SHALL permit Step Edit when no other mode owns input. An absent A1 or an active recording pass SHALL make the cell grey. The notice SHALL name the current refusal. A press during count-in SHALL say «wait for the count-in».

#### Scenario: Place hits and F7 can add the first A1 step
- **WHEN** the owner creates an empty A1 and opens Step Edit with P5 or F7
- **THEN** a pad hit adds one step
- **AND** Undo removes that step
- **AND** the same entry request with no A1 leaves Step Edit closed

### Requirement: Roll is a play toggle

Roll SHALL NOT be a work mode. P7 `roll` on the Pad and Pattern pages SHALL show on or off, and a press SHALL toggle Roll.
P1 SHALL keep `screens`, and the screens view SHALL stay available.
Roll SHALL stay on between Pads and Pattern and keep its rate. Another screen SHALL end Roll with the notice `roll off`.
The owner selected this on 2026-12-01: a roll is recorded on the Pattern screen.
Marking SHALL pause Roll. Other pad modes SHALL wait for Roll off.

#### Scenario: Roll stays on between Pads and Pattern
- **WHEN** Roll is on with rate 1/32 on Pads and the owner opens the screens view and selects Pattern
- **THEN** Roll stays on with rate 1/32 and P7 shows roll on
- **AND** selecting Chop ends Roll with the notice `roll off`

#### Scenario: Pad modes wait for Roll off
- **WHEN** Roll is on and the owner presses `copy pad`, `swap pads`, `place hits` or `erase hits`, or uses their keys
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

### Requirement: By hand places each slice at once

In a placement by hand, a pad hit SHALL put the selected slice on that pad at once and play it. All playing pads and command pads 5 to 16 SHALL accept targets. Each hit SHALL be one undo step. A hit on a pad with a sound SHALL replace it without a question, because one Undo restores it. Before the hit, the pad SHALL show its target mark. P4 SHALL be empty. P1 SHALL read `place off` and SHALL end the placement. The slices that are on pads SHALL stay.

#### Scenario: P4 opens the placement by hand
- **WHEN** the owner presses `to pads` and then P4 `by hand` before a pad hit
- **THEN** the header says «by hand» and P1 reads `place off`
- **AND** hits on device pads 13 and 10 put slices 1 and 2 on those pads at once without a layer change

#### Scenario: Each hit is one undo step
- **WHEN** slices 1 and 2 are on pads 13 and 10 by hand and pad 10 held «kick» before
- **THEN** one Undo gives «kick» back to pad 10 and selects slice 2, and a second Undo makes pad 13 empty

#### Scenario: Place off keeps the slices
- **WHEN** slices 1 and 2 are on pads by hand and the owner presses P1 `place off`
- **THEN** the placement ends, both pads keep their slices and the panel shows the Chop page

### Requirement: Tap tempo from the panel

The Pattern panel SHALL have a `tap tempo` cell on cell 2 (P14), next to `metro`. A tap SHALL do the same as the tap tempo key.

#### Scenario: Tap tempo from the panel
- **WHEN** the owner taps `tap tempo` on the Pattern panel 4 times, 500 ms apart
- **THEN** the tempo is 120 BPM
