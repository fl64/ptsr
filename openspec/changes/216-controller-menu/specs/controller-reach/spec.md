## MODIFIED Requirements

### Requirement: The PAD BANK hold routes pad hits

With Hold panel on, a hit SHALL follow the hold and physical pad position, independent of the note bank. While held, a hit SHALL run its visible cell. During target choice, physical pads 5 to 16 SHALL instead select targets without sound. Without a hold, a hit SHALL keep its playing-layer role. A release SHALL keep the target of its press.

#### Scenario: A pad hit follows the hold, not the device layer
- **WHEN** the device sends second-bank notes without a hold and first-bank notes during a hold
- **THEN** the hits without a hold play their pads at the same physical positions
- **AND** the hits during the hold run the cells at those positions

#### Scenario: A pad release keeps the target of its press
- **WHEN** the owner releases PAD BANK while a cell pad is down, then releases that pad
- **THEN** the panel hides and the pad release runs no cell and plays no sound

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

### Requirement: Pattern routes have counted presses

`docs/CONTROLLER-PATHS.md` SHALL list six routes: record a beat, write four kicks, add a ghost snare, delete a hit, change the length and set the tempo. A test SHALL walk each route with keyboard events and raw MIDI. Pad hits SHALL have separate counts. Keyboard tempo taps SHALL stay available. SMC-PAD knob 4 SHALL set the tempo without a button press.

#### Scenario: Six pattern routes take the counted presses
- **WHEN** Pattern has a kick on pad 1 and a snare on pad 2
- **AND** transport is stopped and the SMC-PAD panel is hidden
- **THEN** the keyboard presses are 2, 2, 2, 2, 3 and 2 for the six routes in the order of the requirement
- **AND** the SMC-PAD presses with PAD BANK held are 2, 4, 4, 4, 0 and 0
- **AND** the pad hits are separate: 4 for the four kicks, 2 for the ghost snare and 1 for the deleted hit
- **AND** `docs/CONTROLLER-PATHS.md` lists each route with these counts

### Requirement: Browse screen action groups

With action cells visible, bare keyboard arrows and SMC-PAD LEFT and RIGHT SHALL browse the same pages. Chop SHALL have one action page with both joins. Pads SHALL have Pad and Edit. Pattern SHALL have one action page. Browsing SHALL preserve transport and work modes. With a work mode on, navigation SHALL exclude Screens.

#### Scenario: Browse screen action groups with arrows

- **WHEN** the owner opens the command panel on Pads and presses RIGHT on either device
- **THEN** Edit shows and LEFT returns to Pad
- **AND** the fixed controls keep their positions

### Requirement: Sound and Rhythm strip controls

On Pads, Alt+9 and P6 on Edit SHALL switch Sound and Rhythm. Alt+0 and P7 on Edit SHALL toggle the sample pin. The pin SHALL require a loaded selection or an active pin. The panel SHALL show each state and its control. Both keyboard routes SHALL stay unchanged.

#### Scenario: Keyboard and SMC-PAD switch and pin the Pads strip

- **WHEN** the owner uses the keyboard or raw SMC-PAD messages to switch the strip and pin a sample
- **THEN** each route gives the same view and pin state, and the hints fit at 80x26 and 120x40

### Requirement: SMC-PAD pads follow the Step Edit pads mode

In Step Edit, all 16 playing pads SHALL follow the visible pads mode and pad numbers. Hit velocity SHALL become step velocity. Knob 1 SHALL select the step. The panel SHALL keep Undo, Redo and P1 place off. Turning place hits off SHALL keep all applied changes.

#### Scenario: SMC-PAD pads write steps in Step Edit
- **WHEN** the owner enters Step Edit from the panel and hits SMC-PAD pads softly and hard, then turns knob 1
- **THEN** the hit pads add soft and loud steps in the selected row, and knob 1 moves the step
- **AND** panel Undo restores the last step and P1 place off ends Step Edit and keeps the steps
