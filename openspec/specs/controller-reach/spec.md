# controller-reach Specification

## Purpose
Provide matching keyboard and SMC-PAD routes for sampler actions. Show the current mode and keep the command panel accessible.

## Requirements

### Requirement: Current actions have paths from both inputs

Each keyboard action that needs no typed text SHALL have a route from the shipped SMC-PAD profile on each current screen and mode. Each shipped SMC-PAD sampler action SHALL have a key or key path with the same result. A Chop slice-bound turn SHALL select the same bound as its key. Routes SHALL use production input dispatch.

#### Scenario: Every current keyboard action has a controller route
- **WHEN** the reach test visits each current screen and mode with the shipped keyboard map, SMC-PAD profile and panel map
- **THEN** each non-text keyboard action reaches the same result through raw SMC-PAD MIDI
- **AND** the test reports the screen, mode and action if no controller route exists

#### Scenario: Every current controller action has a keyboard route
- **WHEN** the reach test visits each shipped SMC-PAD button, pad, panel cell and knob role
- **THEN** each sampler action reaches the same result from the keyboard
- **AND** a Chop slice-bound turn selects the same start or end bound as its keyboard route
- **AND** the test reports any action without a key or key path, apart from panel navigation

### Requirement: Some controller routes use a shared path

Pad banks MAY use the Pads list. Tempo MAY use only Pattern transport. Pad and A1 commands MAY use their screen actions. Assign order MAY use the Chop menu. A Chop trim clear MAY use knobs 5 and 6 turned to the ends. An A1 pass undo MAY use the undo cell. The setup line values MAY use the Pattern knobs. A row clear MAY use `erase` and a hit on the pad of that row. SMC-PAD binding changes SHALL have a route in the fixed editor.

#### Scenario: Trim clear and A1 pass undo have controller routes
- **WHEN** the reach test checks `chop.region_clear` and `pattern.undo` without their panel cells
- **THEN** knobs 5 and 6 turned to the ends clear the trim, and the undo cell undoes the A1 pass

#### Scenario: Setup values and a row clear have controller routes
- **WHEN** the reach test checks `pattern.controls` and `pattern.row_delete` without a panel cell for either
- **THEN** knobs 3 to 7 change the setup values as the setup focus keys do
- **AND** `erase` with a hit on the pad of the selected row removes the hits of that row as one Undo step

### Requirement: A1 encoder bindings survive profile seeding

The pattern roles SHALL have a separate learned group. The owner's pattern bindings SHALL take priority over the shipped roles. A new SMC-PAD profile SHALL seed the group. For an already seeded profile, the program SHALL add the shipped group only if the group is absent. It SHALL leave an existing group unchanged, including an empty group after owner removals.
The layout review SHALL offer the earlier shipped pattern roles as changes to the new roles.

#### Scenario: A1 encoder bindings survive profile seeding and owner changes
- **WHEN** a new or already seeded SMC-PAD profile loads, and the owner replaces or removes a pattern-group binding
- **THEN** the program adds the shipped pattern group only if no saved pattern group exists
- **AND** the owner's binding or removal wins on the Pattern screen
- **AND** the underlying screen bindings, other devices and saved owner bindings stay unchanged

#### Scenario: A1 encoder context preserves input owners and held pads
- **WHEN** a question, picker, text line or learning mode opens over the Pattern screen, or a held Gate pad crosses the end of the setup focus
- **THEN** the active input owner keeps priority, no pattern setting changes behind it, and the Gate release stops its original pad

#### Scenario: Saved pattern roles change only after a review
- **WHEN** a saved SMC-PAD map holds the earlier shipped pattern roles and the owner cancels the layout review once, then accepts it
- **THEN** the cancel keeps the earlier roles
- **AND** the accept gives knobs 3 to 7 the roles of the Pattern screen
- **AND** an owner binding on a pattern knob stays

### Requirement: Pads have a silent keyboard selection route

On Pads and Pads edit, `Alt+Left` and `Alt+Right` SHALL select the adjacent pad in the same row. Selection at a row edge SHALL stay in place. These keys SHALL not hit a pad, change its value, stop a held Gate pad or end the splash. A key repeat SHALL not select another pad. Other screens SHALL keep their current Alt-arrow routes. Owner keymap entries and an active text line, question, picker, Help or learning mode SHALL keep priority.

#### Scenario: Keyboard selects a neighboring pad without sound
- **WHEN** the owner presses `Alt+Left` or `Alt+Right` on Pads or Pads edit
- **THEN** the adjacent pad in the same row becomes the selected pad
- **AND** no pad plays, a held Gate keeps its release target and a repeat does not move again
- **AND** selection stops at the row edge without changing a value or ending the splash

#### Scenario: Silent selection respects owner bindings and overlays
- **WHEN** an owner keymap replaces an Alt-arrow key or sets it to `none`, or an input overlay owns the key
- **THEN** the owner entry or overlay acts first and the pad selection stays unchanged
- **AND** Chop keeps its existing Alt-arrow slice-bound route

### Requirement: Input exceptions stay explicit

The controller-only steps SHALL be PAD BANK selection, its status mark, panel page navigation and the fixed SMC-PAD recovery entry. The keyboard-only operations SHALL be pad naming, file filtering, a typed new-project name, keymap edits and binding changes outside the fixed editor. A date-named project SHALL have a controller route. MIDI Learn SHALL NOT offer `app.quit`.

#### Scenario: Text entry keeps its exceptions
- **WHEN** the reach inventory examines pad naming, file filtering, a typed new-project name, keymap edits and quit
- **THEN** it marks only the four text operations as keyboard-only
- **AND** MIDI learn does not offer `app.quit`

### Requirement: Binding changes are keyboard-only exceptions

F10 Learn and binding changes in normal F12 MIDI SHALL start and save from the keyboard. The controller SHALL select the control to bind or cancel with P1 on those routes. The fixed editor SHALL give SMC-PAD owners a controller route for binding edits. The recovery question MAY also restore the profile.

#### Scenario: Binding changes are keyboard only
- **WHEN** the reach inventory examines F10 Learn and normal F12 MIDI outside the fixed editor
- **THEN** it marks them as keyboard-only binding changes
- **AND** no panel view shows learn, learn control or forget control

### Requirement: Controller routes keep short press paths

The route table SHALL record keyboard and SMC-PAD controls and counts for each user story. Count each button, target hit, layer switch and answer once. A knob turn counts as zero presses. A visible cell takes one press. A page move adds one. A hidden panel adds its entry presses. The table SHALL distinguish the verified lamp-following preset, Hold panel and the fallback reveal.

#### Scenario: First entry and repeated commands have separate counts
- **WHEN** the owner reaches a screens-view command from a hidden panel and then repeats it from a visible panel
- **THEN** the first count includes PAD BANK, LEFT and a reveal hit when the shortcut is off or misses the tap
- **AND** the later count excludes PAD BANK and the reveal hit
- **AND** each LEFT or RIGHT press adds one to the path
- **AND** neither count treats a knob turn as a button press

#### Scenario: Every story has a recorded controller path
- **WHEN** the reach test reads every action story in `docs/USER-STORIES.md`
- **THEN** each story has an SMC-PAD route and a press count in `docs/CONTROLLER-PATHS.md`
- **AND** observation-only, text-only and other-device stories name their exception

### Requirement: PAD BANK status keeps its Master connection

The program SHALL route a valid press to the matching Master connection. It SHALL wait for a valid released status after enable or reconnect. Disconnect SHALL clear panel ownership. A reply from an old connection SHALL NOT open the panel after reconnect.

#### Scenario: PAD BANK ignores invalid or disconnected sources
- **WHEN** a status reply is invalid, belongs to another connection or arrives after the SMC-PAD disconnects
- **THEN** the reply opens no panel and another device keeps its current route
- **AND** reconnect starts hidden and a pressed status cannot open the panel before a valid released status

### Requirement: Pickers accept SMC-PAD selection without typed text

In the project picker, SMC-PAD knob 1 SHALL move the selection. Device pad 4 SHALL confirm the selected project, and device pad 1 SHALL cancel. These modal routes SHALL take priority over the screen behind the picker. A visible question SHALL keep its pad 1 and pad 4 priority. A failed project transition SHALL keep the current project, picker and selection.

#### Scenario: Controller opens a selected project
- **WHEN** the owner opens the project picker, turns knob 1 and presses device pad 4
- **THEN** the selected project opens after its required save succeeds
- **AND** a refused save keeps the old project and the picker selection

### Requirement: The project picker names its controls and makes a first project

With no project in the list, device pad 4 SHALL read `new project` and SHALL make and open a project with a date name. The picker hint SHALL name `knob 1` and SHALL name pads 1 and 4 with PAD BANK.

#### Scenario: The picker hint names PAD BANK
- **WHEN** the project picker shows after SMC-PAD input
- **THEN** the hint says «PAD BANK + 4 open» and «PAD BANK + 1 close»

### Requirement: Paths folder picker accepts SMC-PAD selection

In the Paths folder picker, SMC-PAD knob 1 SHALL move the folder selection. LEFT and RIGHT SHALL move to parent and child folders. Device pad 4 SHALL select the current folder, and device pad 1 SHALL cancel. These routes SHALL not change the Settings value behind the picker.

#### Scenario: Controller selects a Paths folder
- **WHEN** the owner opens the Paths folder picker, turns knob 1, moves into a folder with RIGHT and presses device pad 4
- **THEN** only the selected folder becomes the path
- **AND** device pad 1 in a separate run cancels without changing the path

### Requirement: Settings values have a controller route

On Audio and MIDI, SMC-PAD encoder 2 SHALL change the selected value with the
same bounds and result as the keyboard value keys. While a picker is open, its
controls SHALL preserve all Settings values.

#### Scenario: Settings knob changes only the selected value
- **WHEN** separate keyboard and raw SMC-PAD runs select the same Settings row and change its value once
- **THEN** both runs reach the same value and bounds
- **AND** a knob turn during a Paths folder picker changes only its selection

### Requirement: Help has a controller route

The help cell of the screens view SHALL open Controller Help on each view. While Help
shows, LEFT and RIGHT SHALL select its tabs. Cells 9 and 10 SHALL scroll or move the
selected control. Device pad 1 SHALL close Help. While Help shows, only knob 1 (recipe selection) and knob 8 (master volume) SHALL act. A Help cell or a knob turn SHALL leave the screen behind Help in place. F1 and the keyboard Help paths SHALL retain their results.

#### Scenario: Help cells navigate without acting behind Help
- **WHEN** the owner opens Help from the panel, uses LEFT, RIGHT, cells 9 and 10 and then device pad 1
- **THEN** only the Help tab, scroll position or selected controller control changes before Help closes
- **AND** the screen and its selected value remain unchanged

#### Scenario: Knobs change nothing behind Help
- **WHEN** the owner opens Help on each screen and turns bank 1 knobs 2–7 and bank 2 knobs 1–7
- **THEN** no value, selection, page or position behind Help changes
- **AND** knob 8 still changes master volume

### Requirement: Controller can finish learning

With an F10 or MIDI-tab learning choice pending, Enter SHALL save that choice and Esc or device pad 1 SHALL cancel it. With no choice pending, device pad 1 SHALL leave learning. Device pad 4 SHALL always remain available as a control to learn. The answer SHALL not replace the chosen control or run a panel action. The learning prompt SHALL name Enter as the save control.

#### Scenario: Learning answer keeps its chosen control
- **WHEN** the owner selects an action, presses device pad 4 as the control to learn and then presses pad 4 again
- **THEN** the first press becomes the pending control, the second press does not save it, and Enter saves it once
- **AND** a separate pending choice followed by pad 1 cancels without a new choice or screen action
- **AND** pad 1 with no choice pending leaves learning

### Requirement: SMC-PAD Exit asks before quit

An explicit Exit context cell SHALL open a visible question without starting quit. Device pad 4 SHALL confirm and enter the existing exit-save path once. Device pad 1 SHALL cancel and keep the session open. Other panel cells SHALL NOT act behind the question. Ctrl+Q SHALL keep its current direct exit behavior. MIDI learn SHALL NOT offer Exit.

#### Scenario: Exit needs a second SMC-PAD press
- **WHEN** the owner hits Exit on the panel and presses device pad 1
- **THEN** the question closes and the session remains open
- **AND** a later Exit followed by device pad 4 enters the existing exit-save path once

### Requirement: Reach tests preserve modal safety and visible modes

The reach test SHALL use the production question, picker and learning routes. It SHALL test that each current mode shows its badge and that a held first-bank Gate keeps its original release target across a mode change. A modal answer SHALL act once without a reveal hit or an underlying panel action. A second controller SHALL keep its own routes. A silent input SHALL not end the splash before accepted sound.

#### Scenario: Modal answer wins over panel entry
- **WHEN** a question or picker is visible and the SMC-PAD sends P8 while its panel is hidden
- **THEN** only the visible modal target receives one confirmation
- **AND** no panel cell runs, no hidden panel appears and a held Gate keeps its release

#### Scenario: Every reachable mode shows its badge
- **WHEN** keyboard and raw SMC-PAD runs enter each current input mode in separate runs
- **THEN** each run shows the mode badge and the same active target
- **AND** leaving the mode restores the previous input route
- **AND** Panel Back leaves marking and its marks before it hides the panel, as keyboard Esc does

### Requirement: SMC-PAD Chop zoom uses smaller relative steps

On Chop and Chop edit, bank 1 knob 2 SHALL change zoom in quarter steps on the log scale.
The turn SHALL keep the cursor anchor and current limits.
The knob SHALL apply each step immediately at any turn speed.
Keyboard and other device zoom routes SHALL keep their step sizes.
Assign and modal input rules SHALL keep their priority.

#### Scenario: Slow Chop zoom uses smaller input steps
- **WHEN** the owner sends four isolated movement steps on bank 1 knob 2
- **THEN** each step changes the zoom by a quarter of a keyboard step on the log scale
- **AND** the four steps give one keyboard step within frame rounding
- **AND** reverse turns act at once and fast turns use the same step

#### Scenario: SMC-PAD Chop zoom preserves Assign and question priority
- **WHEN** the owner turns bank 1 knob 2 during Assign or a question
- **THEN** the current view stays in place and the mode keeps control

### Requirement: Chop knobs provide separate slice and region pairs

On Chop and Chop edit, bank 1 knobs 3 and 4 SHALL change the slice start and end.
Knobs 5 and 6 SHALL change the Chop region start and end.
The pairs SHALL keep the current limits, links and Undo rules.
Assign and visible questions SHALL block bound turns.

#### Scenario: Chop knobs move two separate bound pairs
- **WHEN** the owner turns bank 1 knobs 3–6 on Chop or Chop edit
- **THEN** each turn moves only the named edge
- **AND** Undo restores the change with its affected pad links

#### Scenario: Chop bounds wait during Assign and questions
- **WHEN** the owner turns a bound knob during Assign or a visible question
- **THEN** the bounds, plan and question stay in place

#### Scenario: A Chop bound turn keeps the current panel page
- **WHEN** the owner turns knob 6 with the Chop context page visible
- **THEN** the turn changes the region end and keeps the panel page
- **AND** the Next cell moves to a later context page

### Requirement: The list buttons follow the current SMC-PAD mode

With the panel hidden, LEFT and RIGHT SHALL keep their screen and mode lists. With action cells visible, they SHALL browse adjacent panel pages without wrap. A work mode SHALL limit them to action pages. With target pads visible, they SHALL change the target bank. Questions and higher input states SHALL retain priority.

#### Scenario: SMC-PAD list buttons name and move the same list
- **WHEN** LEFT and RIGHT act on Pads, pad edit, Pattern, Chop, FX or Settings with the panel hidden
- **THEN** each button moves the list for that mode
- **AND** the current selection remains within the list bounds

#### Scenario: File list buttons navigate folders
- **WHEN** the owner uses RIGHT with a selected file or folder and the panel hidden
- **THEN** a file remains selected and a folder opens
- **AND** LEFT returns to the parent folder

#### Scenario: A visible panel takes LEFT and RIGHT
- **WHEN** the action page shows on Chop and the owner presses RIGHT
- **THEN** the panel stays on Chop and the selected slice stays the same

### Requirement: Both SMC-PAD banks pin master to knob 8

Both bank 1 and bank 2 knob 8 SHALL change master volume through the same action.
The shipped knob SHALL keep its role through screen and panel changes.

#### Scenario: Both banks pin master to the top right knob
- **WHEN** the owner turns physical knob 8 in bank 1 and then in bank 2
- **THEN** both turns change master volume
- **AND** neither turn changes a bank, pad parameter or tempo

### Requirement: Pattern transport supplies the shipped tempo knob

Outside Roll mode, the following knob roles SHALL apply.
The Pattern screen SHALL provide tempo, bars, quantize and strength on its knobs.
Each tempo step SHALL change 1 BPM, or 0.1 BPM while the owner holds fine mode.
The shipped SMC-PAD map SHALL have no tempo knob or step cell outside the Pattern screen.
The keyboard and learned tempo actions SHALL retain their routes.

#### Scenario: Tempo turns act only on the Pattern transport page
- **WHEN** the owner turns the tempo knob on the Pattern screen and on another screen
- **THEN** the turn changes tempo only on the Pattern screen
- **AND** each step uses the same value as the 1 BPM keyboard step

### Requirement: SMC-PAD knob pairs share a physical row

The device layout SHALL mark its symmetric knob pairs.
Each pair SHALL use adjacent knobs in one physical row.
The lower, earlier or first role SHALL be on the left.
Pad edit values and FX rows SHALL follow the screen column, not pairs.

#### Scenario: Layout rejects a split or reversed knob pair
- **WHEN** a shipped pair moves apart or reverses its roles
- **THEN** the layout check reports the pair and its positions

### Requirement: Pad edit knobs follow the screen rows

Outside Roll mode, on Pads and in pad edit, bank 1 knob 1 SHALL select a pad of the open bank without sound. It SHALL stop at the ends.
A pad edit page SHALL have at most four values. Bank 1 knobs 7, 5, 3 and 6 SHALL change the first to fourth value of the current page.
Knob 2 SHALL select the page that the page line names. Knob 4 SHALL select the shown bank. A knob without a value on the page SHALL have no role. LEFT and RIGHT SHALL select the page in pad edit.

#### Scenario: Pad knobs act only in pad edit
- **WHEN** the owner turns bank 1 knobs 7, 5, 3 and 6 on Pads without pad edit
- **THEN** the knobs change the values of the current page of the selected pad
- **AND** knob 2 selects the next page and knob 4 selects the next bank

#### Scenario: Pad edit knobs follow the screen rows
- **WHEN** the owner opens pad edit, selects each page with LEFT or RIGHT and turns knobs 7, 5, 3 and 6
- **THEN** the knobs change the page values in screen order from top to bottom
- **AND** a knob without a value on the page changes nothing

#### Scenario: Knob 1 selects a pad without sound
- **WHEN** the owner turns bank 1 knob 1 on Pads and in pad edit
- **THEN** the next or previous pad of the open bank becomes the selected pad and no pad plays
- **AND** the selection stops at pad 1 and pad 16

### Requirement: Chop threshold steps match the keyboard

On Chop and Chop edit, Ctrl+Alt+Up SHALL increase the hit threshold by 1 dB.
Ctrl+Alt+Down SHALL decrease it by 1 dB.
The keys SHALL keep their existing threshold actions.
Each bank 1 knob 7 step SHALL use the same 1 dB interval at any turn speed.
The threshold SHALL stay within -40 to 0 dB.

#### Scenario: Keyboard and encoder set the same Chop threshold
- **WHEN** keyboard and raw MIDI runs step the threshold in both directions at least 100 ms apart
- **THEN** each run reaches the same threshold, cuts, linked pads and Undo state
- **AND** an attempt to pass a bound creates no Undo entry

#### Scenario: Fast encoder turns use single threshold steps
- **WHEN** bank 1 knob 7 sends two movement steps within 40 ms on Chop
- **THEN** the threshold changes by exactly 2 dB
- **AND** two separate keyboard presses give the same threshold

#### Scenario: Threshold keys respect owner bindings and input owners
- **WHEN** an owner replaces or removes a threshold key, or an input overlay owns input
- **THEN** the owner entry or active mode keeps priority

### Requirement: Holding PAD BANK shows the current panel

With the hold shortcut on a verified USB SMC-PAD, the panel SHALL show while the status reads pressed and hide on the first released status.
Each hold SHALL show the actions of the current screen or mode.
During a hold, LEFT and RIGHT SHALL move the panel views, even with saved owner roles.
A hold SHALL leave playback and modal controls in place. It SHALL have no MIDI learn action.

#### Scenario: The panel shows only while PAD BANK is held
- **WHEN** the owner holds PAD BANK, hits one cell and releases PAD BANK during playback
- **THEN** the panel shows during the hold and the cell acts once
- **AND** the panel hides on release and playback continues

#### Scenario: A hold takes LEFT and RIGHT over saved roles
- **WHEN** a saved owner map gives LEFT and RIGHT a Chop role and the owner holds PAD BANK on Chop
- **THEN** LEFT and RIGHT move the panel views and the Chop selection stays
- **AND** without a hold they keep the saved role

#### Scenario: PAD BANK respects input overlays
- **WHEN** the owner holds PAD BANK during a picker, Help, text entry or learning
- **THEN** the overlay keeps priority and the panel shows only the cells of that overlay
- **AND** the hold changes no overlay state and has no MIDI learn action

### Requirement: The PAD BANK hold routes pad hits

With Hold panel on, a hit SHALL follow the hold and physical pad position, independent of the note bank. While held, a hit SHALL run its visible cell. During target choice, physical pads 5 to 16 SHALL instead select targets without sound. Without a hold, a hit SHALL keep its playing-layer role. A release SHALL keep the target of its press.

#### Scenario: A pad hit follows the hold, not the device layer
- **WHEN** the device sends second-bank notes without a hold and first-bank notes during a hold
- **THEN** the hits without a hold play their pads at the same physical positions
- **AND** the hits during the hold run the cells at those positions

#### Scenario: A pad release keeps the target of its press
- **WHEN** the owner releases PAD BANK while a cell pad is down, then releases that pad
- **THEN** the panel hides and the pad release runs no cell and plays no sound

### Requirement: Status delays keep pad play

With the hold shortcut on, a hit before the first pressed reply of a hold SHALL play the pad.
A failed status read or a preset change SHALL act as a release.
If the shortcut is off or unavailable, the first second-bank hit SHALL reveal a hidden panel without running a cell.

#### Scenario: A hit before the hold reply plays the pad
- **WHEN** a pad hit arrives after the PAD BANK press but before its pressed reply
- **THEN** the pad plays once and the next hit during the hold runs a cell

#### Scenario: A failed status read hides the panel
- **WHEN** a status read fails or the preset changes during a hold
- **THEN** the panel hides and the next pad hit plays

#### Scenario: First-hit reveal works without the hold shortcut
- **WHEN** the shortcut is off or the unit is not verified
- **THEN** the first second-bank hit reveals the panel
- **AND** the next hit runs the visible cell once

### Requirement: Verified USB SMC-PAD saves the PAD BANK hold preference

F12 MIDI SHALL offer `SMC-PAD PAD BANK` for a connected USB SMC-PAD after the
preset and encoder checks pass. It SHALL save `Off` or `Hold panel`.
An absent setting SHALL use `Hold panel`. A saved Off choice SHALL stay off.
Only `Hold panel` on a verified unit SHALL start extra read-only status requests.

#### Scenario: PAD BANK starts on hold and preserves a saved Off choice
- **WHEN** the owner opens MIDI settings on a verified USB unit and sets Off
- **THEN** the setting and disabled shortcut survive restart
- **AND** a config without a saved choice uses Hold panel
- **AND** an unverified unit or other device does not show the setting

### Requirement: A refused panel action says why

A panel cell that cannot act in the current state SHALL show a notice with the reason and the place where it works. It SHALL NOT change state.

#### Scenario: Learn on Settings explains the refusal
- **WHEN** the owner presses F10 while Settings shows
- **THEN** a notice says where Learn works and the Settings screen stays unchanged

#### Scenario: Choose on a binding row explains the refusal
- **WHEN** the owner selects an action row in F12 MIDI and presses `choose` from the SMC-PAD
- **THEN** a notice says «Bindings: keyboard only (F10, Enter)» and no learning starts

### Requirement: Placement results name their pads

A placement of files, recordings, copies, swaps or Assign slices SHALL show a result notice. The notice SHALL name the source and the target pads by the numbers on the grid.

#### Scenario: Assign apply names the pads
- **WHEN** the owner places slices 1 to 3 by hand on device pads 5, 6 and 9
- **THEN** each hit shows a notice that names its slice and its pad

### Requirement: Learn warns before it replaces a panel cell

A pending Learn binding can fall on an SMC-PAD panel cell. Then the prompt SHALL name the cell by its printed number and its current label before the save.

#### Scenario: Learn names the replaced panel cell
- **WHEN** the PAD BANK hold is off, and the owner learns pad mode on Pads and touches device pad 6 on the PAD BANK layer
- **THEN** the prompt says that the binding replaces panel cell P6 copy pad

### Requirement: Sound and Rhythm strip controls

On Pads, Alt+9 and P6 on Edit SHALL switch Sound and Rhythm. Alt+0 and P7 on Edit SHALL toggle the sample pin. The pin SHALL require a loaded selection or an active pin. The panel SHALL show each state and its control. Both keyboard routes SHALL stay unchanged.

#### Scenario: Keyboard and SMC-PAD switch and pin the Pads strip

- **WHEN** the owner uses the keyboard or raw SMC-PAD messages to switch the strip and pin a sample
- **THEN** each route gives the same view and pin state, and the hints fit at 80x26 and 120x40

### Requirement: SMC-PAD runs Panic with two STOP presses

With the SMC-PAD panel open, two distinct STOP presses from its owner connection within 500 ms SHALL run Panic. The first press SHALL leave playback active. If a Chop preview plays and can stop, STOP SHALL stop it and clear the Panic arm. An accepted Chop preview start SHALL also clear the arm. The panel SHALL stay open. Panic SHALL require two new presses. Panel close, port disconnect or expiry SHALL cancel the gesture. STOP outside the panel SHALL keep its context action.

#### Scenario: Two STOP presses cut sound from the panel

- **WHEN** the owner opens the SMC-PAD panel with no active Chop preview and presses STOP twice within 500 ms
- **THEN** the first press arms Panic, and the second stops the sound without a question

#### Scenario: Panic needs two presses on one open panel

- **WHEN** the first press repeats, expires, comes from another connection, or the owner closes the panel before the next press
- **THEN** no Panic action completes
- **AND** ordinary STOP outside the panel keeps its context action

#### Scenario: Chop preview stops before two fresh Panic presses

- **WHEN** a Chop preview plays and the owner presses STOP with the panel open
- **THEN** the preview stops and Panic stays clear
- **AND** two new presses can run Panic, even before the audio thread reports the preview stop
- **AND** a repeat of the same held press cannot run Panic

### Requirement: Both inputs reach the pad sound shape

The keyboard SHALL reach TONE and HIT through the current page cycle and use the normal parameter controls. SMC-PAD SHALL show a `hit` page action on P14 of the pad edit panel. TONE and HIT SHALL show the row encoders, the current values and the way back after release of PAD BANK.

#### Scenario: Keyboard and raw controller events change the same sound shape

- **WHEN** the owner opens TONE or HIT and changes their values by either input
- **THEN** both routes change the same pad settings
- **AND** the screen shows the settings and how to return to the pad grid

### Requirement: Both inputs have a one-cent tuning step

A coarse Fine tune step SHALL change five cents. The keyboard SHALL use Shift for one cent. SMC-PAD SHALL use E6 on TONE with a verified PAD BANK hold for one cent. E6 SHALL use one-cent steps when PAD BANK hold is off or unavailable. A learned fine control SHALL select one-cent steps for its device.

#### Scenario: The controller can tune one cent with or without a hold shortcut

- **WHEN** the owner turns E6 on TONE during a verified PAD BANK hold or with the hold shortcut off
- **THEN** each detent changes Fine tune by one cent
- **AND** the hint shows the available route and the value remains visible after release

### Requirement: MIDI learn can assign the sound shape controls

Pan, Fine tune, Velocity, Curve and Hold SHALL be available for MIDI learn.

#### Scenario: A learned controller changes pad sound settings

- **WHEN** the owner learns a compatible control for a new sound shape parameter and then moves it
- **THEN** the assigned parameter changes for the selected pad

### Requirement: Settings row and value controls follow the tab

Input SHALL ignore the row controls and value controls of Settings.
Paths SHALL ignore the value controls until the owner opens its folder picker.
When the owner opens Paths, the selection SHALL stay on its row if it is valid.
If the row exceeds the last root row, the selection SHALL move to the last root row.
These rules SHALL apply to tab selection with Tab and with SMC-PAD LEFT and RIGHT.

#### Scenario: Input ignores row and value controls
- **WHEN** the owner selects Click level on Audio, opens Input and uses the row and value controls
- **THEN** the app keeps the earlier Audio row and its settings
- **AND** the config file stays the same

#### Scenario: Paths bounds its row and opens the selected root
- **WHEN** the owner opens Paths from a row past its last root and uses a value control
- **THEN** the app selects the last root row and preserves the audio settings and paths
- **AND** the choose action opens the picker of the visible root
- **AND** row controls can select the other root

### Requirement: Settings encoder hints show usable controls

The SMC-PAD strip and Controller Help SHALL show which encoders can act.
An unavailable encoder SHALL stay dim after a turn.
The Paths folder picker SHALL show the folder role for E1.

#### Scenario: Settings encoder hints follow the tab and picker
- **WHEN** the owner uses E1 or E2 on Audio, Input, MIDI, Paths or its folder picker
- **THEN** the strip shows which encoder can act in the current view
- **AND** a turn leaves an unavailable encoder dim

### Requirement: The folder picker keeps the current selection visible

At 80x26 and 120x40, the Paths picker SHALL show its title, the selected folder and the pick and cancel controls.
The command panel SHALL give the work area to the folder picker while it is open.

#### Scenario: The folder picker keeps the selection and controls visible
- **WHEN** the owner opens the Paths picker from the command panel and moves to a folder beyond the first page
- **THEN** the screen shows the selected folder and the controls for navigation, pick and cancel
- **AND** closing the picker restores the previous panel view

### Requirement: SMC-PAD pads follow the Step Edit pads mode

In Step Edit, all 16 playing pads SHALL follow the visible pads mode and pad numbers. Hit velocity SHALL become step velocity. Knob 1 SHALL select the step. The panel SHALL keep Undo, Redo and P1 place off. Turning place hits off SHALL keep all applied changes.

#### Scenario: SMC-PAD pads write steps in Step Edit
- **WHEN** the owner enters Step Edit from the panel and hits SMC-PAD pads softly and hard, then turns knob 1
- **THEN** the hit pads add soft and loud steps in the selected row, and knob 1 moves the step
- **AND** panel Undo restores the last step and P1 place off ends Step Edit and keeps the steps

### Requirement: Pattern knobs sit in pairs on one row

Outside Roll mode, the following knob roles SHALL apply.
Bank 1 SHALL have four pairs on the Pattern screen.
Knobs 1 and 2 are step and row. Knobs 3 and 4 are bars and tempo.
Knobs 5 and 6 are view grid and record quantize. Knobs 7 and 8 are strength and master.
Each pair SHALL be neighbors on one physical row, the lower role on the left. The layout check SHALL reject a split or reversed pair.

#### Scenario: Pattern knob pairs share one row
- **WHEN** the layout check reads the shipped SMC-PAD profile
- **THEN** the four pairs of bank 1 are neighbors on one physical row each, in the order 1–2, 3–4, 5–6 and 7–8 from the bottom
- **AND** the check rejects a pair that is split or reversed

#### Scenario: Pattern knobs change their own values
- **WHEN** raw MIDI turns knobs 3 to 8 of bank 1 on the Pattern screen
- **THEN** bars, tempo, the view grid, record quantize, strength and master volume change, each with its own knob
- **AND** a turn of one knob changes no other value

### Requirement: Pattern view grid knob

Knob 5 SHALL change the view grid on the Pattern screen. One step to the right SHALL make the grid one division finer and one step to the left one division coarser, as Y and H do.
The view SHALL stop at 1/64 and 1/4. The turn SHALL change no saved hit, no record quantize and no history entry.

#### Scenario: View grid knob stops at the ends
- **WHEN** the owner turns knob 5 to the right and to the left on the Pattern screen, then past both ends
- **THEN** each step changes the view by one division as Y and H do
- **AND** the view stops at 1/64 and 1/4
- **AND** saved hits, record quantize and history stay unchanged

### Requirement: LEFT and RIGHT move bar pages on the Pattern screen

On the Pattern screen with the panel hidden, LEFT and RIGHT SHALL move to the previous and next bar page, outside and inside Step Edit.
The header SHALL name the new page. The move SHALL stop at the first and the last page. It SHALL change no hit and make no sound.
With the panel visible, LEFT and RIGHT SHALL move the panel views.

#### Scenario: LEFT and RIGHT move bar pages on the Pattern screen
- **WHEN** the owner presses RIGHT and LEFT on a two-bar pattern with the panel hidden, then with the panel visible
- **THEN** each press with the panel hidden moves one bar page and the header names it
- **AND** the page stops at the first and the last page, no hit changes and no pad sounds
- **AND** with the panel visible the presses move the panel views and the bar page stays

### Requirement: Pattern routes have counted presses

`docs/CONTROLLER-PATHS.md` SHALL list six routes: record a beat, write four kicks, add a ghost snare, delete a hit, change the length and set the tempo. A test SHALL walk each route with keyboard events and raw MIDI. Pad hits SHALL have separate counts. Keyboard tempo taps SHALL stay available. SMC-PAD knob 4 SHALL set the tempo without a button press.

#### Scenario: Six pattern routes take the counted presses
- **WHEN** Pattern has a kick on pad 1 and a snare on pad 2
- **AND** transport is stopped and the SMC-PAD panel is hidden
- **THEN** the keyboard presses are 2, 2, 2, 2, 3 and 2 for the six routes in the order of the requirement
- **AND** the SMC-PAD presses with PAD BANK held are 2, 4, 4, 4, 0 and 0
- **AND** the pad hits are separate: 4 for the four kicks, 2 for the ghost snare and 1 for the deleted hit
- **AND** `docs/CONTROLLER-PATHS.md` lists each route with these counts

### Requirement: A knob without a role shows no name

The SMC-PAD knob strip and Controller Help SHALL show `-` for a knob without a role on the current screen or mode. They SHALL NOT name a role that the program does not have.

#### Scenario: A knob without a role shows no name
- **WHEN** the owner opens the pattern setup and each screen with an SMC-PAD connected
- **THEN** every knob without a role shows `-`
- **AND** no knob shows `swing`

### Requirement: SMC-PAD can restore its map from an idle screen

An idle work screen SHALL show the fixed recovery entry on P4 of the second pad layer. This entry SHALL work before the app reads the owner's bindings or uses the USB hold status. It SHALL open a question without playing a pad, changing the map or leaving the screen. It SHALL NOT override P4 in another mode.

#### Scenario: A saved map cannot remove the recovery entry
- **WHEN** the owner replaces the command cells and arrows, then presses second-layer P4 on an idle work screen
- **THEN** the recovery question opens without a pad hit or map change
- **AND** the entry works when Hold panel is off, on or unavailable

#### Scenario: Other modes keep the meaning of P4
- **WHEN** the owner presses P4 in a question, picker or Assign
- **THEN** that mode keeps its existing P4 action and recovery does not open

### Requirement: Recovery requires a separate pad press

The recovery question SHALL accept P1 and P4 from either pad layer of the originating Master. After a release, P4 SHALL restore its profile. P1 SHALL keep the current map. Other devices SHALL NOT answer. The keyboard SHALL still answer. Disconnect SHALL close the question. A failed save SHALL keep the map and question.

#### Scenario: Recovery keeps the map until a new press
- **WHEN** an owner opens recovery, repeats a press without releasing P4 and sends a second device's answer
- **THEN** the map and question stay unchanged
- **AND** a press of P4 after release saves only the SMC-PAD defaults
- **AND** a separate run with P1 keeps the map and the screen

### Requirement: Recovery opens a map editor without a reset

The recovery question SHALL show P5 Edit in addition to Keep and Reset. P5 from either layer of the originating Master SHALL open Settings MIDI without a map change. P1 or Esc SHALL return to the prior work screen, bank, pad and Pattern position. Back SHALL close Help or a question first. Disconnect of the owner SHALL end the editor and return to the prior screen.

#### Scenario: Recovery opens the editor without resetting bindings
- **WHEN** an SMC-PAD owner opens recovery from Pattern and presses P5 from the playing layer
- **THEN** MIDI editor replaces the question and the stored map stays unchanged
- **AND** P1 returns to the same Pattern position without a map change

### Requirement: Editor navigation does not use the saved map

The editor SHALL show LEFT and RIGHT for rows, P5 for groups and P1 for Back at both supported sizes. These controls SHALL work without USB hold detection or encoders. P5 SHALL open or close a group or the layout review. A held press SHALL NOT repeat. A second Master SHALL NOT operate these controls in the editor. The usual routes outside the editor SHALL stay.

#### Scenario: Fixed editor controls work with remapped arrows and pads
- **WHEN** the owner opens the editor with reassigned arrows and command pads and turns Hold panel off
- **THEN** LEFT and RIGHT move one row per press and P5 opens or closes a group
- **AND** another Master and a held repeat do not move the row
- **AND** the controls stay visible after PAD BANK release at 80×26 and 120×40

### Requirement: The first project has a complete controller route

With a ready SMC-PAD and an empty projects root, the owner SHALL be able to create a dated project and load a sound. The controller SHALL be able to cut and place a slice, edit a pad and FX, record A1, save, and exit. On the next start, the owner SHALL be able to open the saved project with the second pad layer when Hold panel is off.

#### Scenario: The first project survives a controller-only cycle
- **WHEN** the owner creates the dated project and loads a file from the controller
- **AND** the owner assigns a slice, edits a pad and FX, and records A1
- **THEN** Save and Exit keep the project on disk
- **AND** a fresh run opens it through the SMC-PAD with the saved values, slice and A1 hits

### Requirement: Pattern settings share one knob layout in both views

Outside Roll mode, the following knob roles SHALL apply.
With or without setup focus, bank 1 SHALL use the Pattern roles in both views. E1 moves time. E2 selects the row. E3 to E7 change bars, tempo, view grid, record quantize and strength. The keyboard and knobs SHALL use the same recording limits. Leaving Patterns SHALL restore the screen roles. Master volume, held releases, panel cells and overlays SHALL keep priority.

#### Scenario: A1 encoders follow the open controls on every screen
- **WHEN** separate keyboard and raw MIDI runs change bars, quantize or strength on the Pattern screen
- **THEN** both runs reach the same values and bounds, and the MIDI run needs no setup cell
- **AND** leaving the Pattern screen restores the screen roles

#### Scenario: Knob 1 moves the step in both views
- **WHEN** raw MIDI turns knob 1 on the Pattern screen with hits on pads of two banks, then in Step Edit
- **THEN** each turn moves the selected time cell and keeps the selected pad
- **AND** the knob strip names `step` in both views and navigation makes no sound

### Requirement: Pattern time and row have separate knobs

Knob 2 SHALL select the next or previous shown pad row without sound on the Pattern screen.
Knob 1 SHALL move time and keep the selected row in both views.
The shown rows SHALL be the pads with visible hits and the selected pad, in bank order.
A row change SHALL change no hit and make no sound.

#### Scenario: Knob 2 selects the row in Step Edit
- **WHEN** the owner is in Step Edit with pads = steps on a pattern with hits on two pads and turns knob 2
- **THEN** the selected row moves to the other pad without sound and the badge names the new row
- **AND** a pad hit writes into the new row

#### Scenario: Step and row have separate knobs in the overview
- **WHEN** the owner turns knob 1 and then knob 2 outside Step Edit
- **THEN** knob 1 moves the time cell and keeps the selected row
- **AND** knob 2 moves the row and keeps the selected time cell

### Requirement: Preset 3 follows the latched pad bank

On verified USB preset 3, the enabled PAD BANK shortcut SHALL show the panel in bank B and return to play in bank A. The first valid report SHALL apply even at startup. A pad note SHALL use its own bank if it arrives before a status reply. An old reply SHALL NOT undo a later hit. Questions, Help and existing releases SHALL keep their input priority. Off SHALL keep the existing reveal route.

#### Scenario: Preset three keeps the panel open until the second tap
- **WHEN** the owner selects bank B, releases PAD BANK and hits a command pad
- **THEN** the panel stays visible and the command runs once
- **AND** the next tap returns to play with the original pad velocity

#### Scenario: Preset three opens on connection in bank B
- **WHEN** the controller connects with bank B active
- **THEN** the panel opens before a pad hit and disconnect closes it

#### Scenario: Preset three routes a hit before the bank reply
- **WHEN** the first hit of a new bank arrives before a bank reply
- **THEN** a command hit runs the selected cell and a playing hit keeps its velocity
- **AND** an earlier bank reply cannot reverse the route of that hit

### Requirement: Browse screen action groups

With action cells visible, bare keyboard arrows and SMC-PAD LEFT and RIGHT SHALL browse the same pages. Chop SHALL have one action page with both joins. Pads SHALL have Pad and Edit. Pattern SHALL have one action page. Browsing SHALL preserve transport and work modes. With a work mode on, navigation SHALL exclude Screens.

#### Scenario: Browse screen action groups with arrows

- **WHEN** the owner opens the command panel on Pads and presses RIGHT on either device
- **THEN** Edit shows and LEFT returns to Pad
- **AND** the fixed controls keep their positions

### Requirement: Roll has one temporary knob role

On Pads and Pattern in Roll, bank 1 knob 7 SHALL select the rate.
Roll SHALL use its own Learn group and override the ordinary knob 7 role only while active.
The other knobs SHALL keep their ordinary roles. Bank 2 SHALL retain its roles.
Exit SHALL restore the saved map without a configuration write.
Questions, text, pickers and Learn SHALL block turns without losing held releases.

#### Scenario: Roll knob restores the owner map
- **WHEN** keyboard and raw MIDI runs enter Roll, change its rate and leave it
- **THEN** the control affects only the rate of the roll
- **AND** ordinary roles and saved assignments return unchanged
- **AND** a step moves one rate, an absolute control covers all rates, and the rates stop at 1/8 and 1/32T

#### Scenario: Roll controls retain their source ownership
- **WHEN** raw MIDI holds two pads, changes bank and releases one source beneath Help
- **THEN** the original absolute pad ends while the other held source continues
- **AND** Help remains open and no newly shown pad starts

### Requirement: Preset 3 modes have a checked way back

On preset 3, each mode SHALL have a way back that a test walks with recorded raw MIDI through the shipped profile. The walk SHALL tap PAD BANK, read the label of P1, press P1 and tap PAD BANK again. A mode that ends by another control SHALL name that control in its mode line.

#### Scenario: Every mode on preset 3 has a way back on the latched panel

- **WHEN** the owner enters each mode in separate runs on preset 3 and taps PAD BANK
- **THEN** the panel shows P1 with a label
- **AND** P1 leaves the mode or closes its question or Help
- **AND** the next tap of PAD BANK returns to play

#### Scenario: A recorded pass has a way back on the latched panel

- **WHEN** the owner starts an A1 pass on preset 3
- **THEN** P1 cancels the count-in
- **AND** P1 closes erase and the pass goes on
- **AND** RECORD stops the pass that the mode line names

#### Scenario: A microphone take has a way back on the latched panel

- **WHEN** the owner records the microphone on preset 3 and taps PAD BANK
- **THEN** P1 shows `screens` and the take goes on
- **AND** the `rec mic` cell stops the take

### Requirement: PLAY and RECORD holds follow the shipped profile

A hold of PLAY SHALL toggle the metronome and a hold of RECORD SHALL record the microphone. A tap of PLAY SHALL run the play action only. A press of RECORD SHALL record nothing until the hold time passes. A test SHALL send these buttons as raw MIDI through the shipped SMC-PAD profile.

#### Scenario: PLAY hold toggles the metronome through the shipped profile

- **WHEN** the owner holds PLAY for the hold time and lets go
- **THEN** the metronome turns on and the transport does not start
- **AND** a tap of PLAY starts the transport and leaves the metronome alone

#### Scenario: RECORD hold records the microphone through the shipped profile

- **WHEN** the owner holds RECORD for the hold time
- **THEN** a microphone take starts
- **AND** the release of RECORD ends the take

### Requirement: Controller frames show the controller input

The screen catalogue SHALL hold frames that follow raw SMC-PAD input, with the preset-3 panel shown and released. In each frame the status line SHALL show the controller as the active input and the keyboard as inactive.

#### Scenario: Controller frames show the controller input

- **WHEN** the catalogue draws a mode after raw SMC-PAD input
- **THEN** the controller is the active input and the keyboard is inactive

### Requirement: The second knob bank repeats the first

On each screen and in each mode, SMC-PAD bank 2 knobs 1 to 7 SHALL do the same as bank 1 knobs 1 to 7. Bank 2 knob 8 SHALL keep the master volume. The knob strip SHALL show the same names for both banks.

#### Scenario: A knob does the same with the panel open
- **WHEN** the owner turns knob 1 with the PAD BANK lamp off and then on
- **AND** does this on Pads, Chop, Pattern, FX, Settings and Files
- **THEN** both turns do the same on each screen, and the strip shows the same name

#### Scenario: Knob 1 selects the slice in hand with the panel open
- **WHEN** a placement by hand is on, the panel is open and the owner turns bank 2 knob 1
- **THEN** the selection moves to the next slice and it plays, as with bank 1 knob 1

### Requirement: Every bound knob changes a visible item

On each screen and in each mode, each knob with a role SHALL change an item that the screen shows. The strip name SHALL name that item. A turn SHALL change the value or the selection that the screen shows. A knob SHALL have no role only when the screen has no other item for a knob.

#### Scenario: Every bound knob changes a visible item
- **WHEN** the owner turns each knob with a role on each screen and mode at 80x26 and 120x40
- **THEN** the strip names an item that the screen shows, and the shown value or selection changes

### Requirement: FX knobs follow the screen rows

On FX, knobs 7, 5, 3 and 6 SHALL change rows 1 to 4 of the selected slot from top to bottom. This is the same order as in pad edit. Knob 2 SHALL select the slot. Knob 1 SHALL keep its role.

#### Scenario: FX knobs follow the screen rows
- **WHEN** the owner turns knobs 7, 5, 3 and 6 on FX and then turns knob 2
- **THEN** the knobs change rows 1 to 4 from top to bottom, and knob 2 selects the other slot

### Requirement: Settings knob 3 selects the tab

On Settings, knob 3 SHALL select the next or the previous tab, as LEFT and RIGHT do.

#### Scenario: Settings knob 3 selects the tab
- **WHEN** the owner turns knob 3 on Settings
- **THEN** the next tab opens, and the strip names `tab`

### Requirement: A knob name matches its turn

The knob strip SHALL name a knob only when a turn acts on the current screen, list, overlay or mode. Other knobs SHALL show a grey `-`, or a grey name while Assign locks them. Knob 8 SHALL change master in the lists and under a question. Under Help, bank 2 knob 1 SHALL select the recipe as knob 1 does.

#### Scenario: A knob name matches its turn over lists, questions and modes
- **WHEN** the owner turns each knob of both banks on each screen, in each list and mode, under Help and under a question
- **THEN** each knob that the strip names changes a shown value or selection
- **AND** each grey knob changes nothing
