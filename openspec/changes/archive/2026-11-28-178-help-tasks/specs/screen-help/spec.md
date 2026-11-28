## ADDED Requirements

### Requirement: F1 opens on the tasks of the current screen

F1 SHALL open on the `THIS SCREEN` tab. The tab SHALL list the tasks of the current screen and mode as short recipes of one to three lines. Each recipe SHALL name its controls in the order of use. The recipes SHALL use the effective bindings. A recipe SHALL NOT name a removed or rebound key. The Pattern screen SHALL have the recipes "Record a beat", "Write steps", "Change one hit", "Erase a pad", "Length, tempo and grid" and "Undo".

#### Scenario: F1 opens on the tasks of the current screen
- **WHEN** the owner presses F1 on Pads, Chop, Files, FX, Settings and the Pattern screen
- **THEN** each F1 opens on `THIS SCREEN` with the recipes of that screen and mode
- **AND** the Pattern screen shows the six Pattern recipes in their order

#### Scenario: Recipes follow the effective bindings
- **WHEN** the owner keymap removes the record key and binds it to another key
- **THEN** the "Record a beat" recipe names the new key
- **AND** no recipe names the removed key

### Requirement: Recipes name the controls of the last input

After an SMC-PAD input, the recipes SHALL name the SMC-PAD controls of each step: pads, buttons, knobs and panel cells with their printed numbers. After a key input, the recipes SHALL name the keys. A step without a controller path SHALL name the key and say that it needs the keyboard.

#### Scenario: Recipes name SMC-PAD controls after a controller input
- **WHEN** the owner turns an SMC-PAD knob and then opens F1 on the Pattern screen
- **THEN** "Record a beat" names RECORD and the pads, and "Length, tempo and grid" names the knobs
- **AND** after a key press the same recipes name the keys

### Requirement: Recipe details open on request

A recipe MAY have a `more` line with a long explanation. The `more` line SHALL be closed when F1 opens. Up and Down SHALL select a recipe on `THIS SCREEN`. Enter SHALL open or close the `more` line of the selected recipe. On the SMC-PAD, knob 1 SHALL select a recipe and P4 SHALL open or close its `more` line. Opening details SHALL NOT change work behind F1.

#### Scenario: Pitch Gate details open under its recipe
- **WHEN** the owner opens F1 on Pads, selects the Pitch Gate recipe and presses Enter, then repeats with knob 1 and P4
- **THEN** the linked-slice, positive-pitch and next-grid explanation shows under that recipe and closes on the next press
- **AND** the explanation is not shown when F1 opens

### Requirement: Keys tab groups keys by task

The `KEYS` tab SHALL list the keys of the current screen first, then the global keys. Both parts SHALL use the task groups PLAY, RECORD, EDIT, NAVIGATE and PROJECT. Undo and redo SHALL be global EDIT keys. Tap tempo SHALL be a Pattern key. At 120 columns the tab SHALL use two columns. It SHALL NOT show paragraphs.

#### Scenario: Undo and tap tempo sit in their task groups
- **WHEN** the owner opens the `KEYS` tab on Pads and on the Pattern screen
- **THEN** undo and redo are under the global EDIT group on both screens
- **AND** tap tempo shows with the Pattern screen keys and not under another screen

#### Scenario: Keys tab uses two columns at 120 columns
- **WHEN** the owner opens the `KEYS` tab at 120x40 and at 80x26
- **THEN** the tab uses two columns at 120x40 and one column at 80x26 without cut words
- **AND** the current screen keys come before the global keys

### Requirement: Help lists each current action once

Each action that the current screen and mode accept SHALL appear in `THIS SCREEN` or in `KEYS`. An action of another screen SHALL NOT appear in the current screen part of `KEYS`. A text-only or controller-only action MAY be absent when it has no key.

#### Scenario: Every current action appears in F1
- **WHEN** the test walks each current screen and mode and lists its accepted actions
- **THEN** each action with a key appears in a recipe or in `KEYS`

#### Scenario: No action appears under another screen
- **WHEN** the test reads the current screen part of `KEYS` on each screen
- **THEN** no listed action belongs only to another screen

### Requirement: Catalogue includes the F1 tabs

The offline screen catalogue SHALL include `THIS SCREEN` and `KEYS` for Pads and the Pattern screen at 80x26 and 120x40. Generation SHALL NOT open devices or change projects.

#### Scenario: Catalogue covers help tasks and keys
- **WHEN** the offline catalogue runs
- **THEN** both sizes include `THIS SCREEN` and `KEYS` for Pads and the Pattern screen
- **AND** a missing entry fails coverage

## MODIFIED Requirements

### Requirement: Grouped full help
The `KEYS` tab SHALL group keys under task headings, with keys of one kind on one row, fitting the screen; no line is cut and a text does not repeat its own key.

#### Scenario: Banks in one row
- **WHEN** the owner opens the `KEYS` tab on the pads screen
- **THEN** banks 1–8 are one row "Ctrl+1…8" under the NAVIGATE heading

#### Scenario: Pairs in one row
- **WHEN** the owner opens the `KEYS` tab on the settings screen
- **THEN** "← →" is one row, "↑ ↓" is one row, "PgUp PgDn" is one row

#### Scenario: Nothing is cut
- **WHEN** the owner opens the `KEYS` tab on any screen of a 140×34 terminal
- **THEN** every row is whole, and the microphone row reads "record the microphone: hold" next to its key

### Requirement: F1 message history

F1 SHALL open `THIS SCREEN` first and provide a `MESSAGES` tab with the latest 50 notices, newest first, including level and origin.
History SHALL be in memory only and empty after restart.
Messages SHALL remain readable and scrollable at both supported catalogue sizes.
Leaving help SHALL reveal the underlying screen without editing work, dirtying the session or issuing sound commands.

#### Scenario: F1 retains recent results in order
- **WHEN** more than 50 notices arrive and the owner opens F1 Messages
- **THEN** exactly the latest 50 appear newest first with their levels and origins
- **AND** expired and replaced notices remain eligible for that history

#### Scenario: F1 history does not persist or edit work
- **WHEN** the owner reads and closes Messages, then restarts
- **THEN** reading did not change pads, session dirtiness, project or audio commands
- **AND** the new process starts with no previous-process history

### Requirement: Stable F1 window

All F1 tabs SHALL use one frame across the available body between status, notice and bottom help rows.
At a fixed terminal size, frame position and size SHALL NOT depend on the tab, help rows or message count.
All tab labels and the shared page and close hints SHALL retain their positions. Only Messages SHALL advertise its scroll controls.
Terminal resizing SHALL adapt all tabs to the same body without changing message scroll rules or input behavior.

#### Scenario: F1 pages keep stable geometry
- **WHEN** the owner switches between Help and empty or populated Messages at 80×26 or 120×40
- **THEN** both pages keep the same frame corners and dimensions, including after help content or history changes
- **AND** status, notice and bottom help rows remain outside that frame

#### Scenario: F1 controls keep their positions
- **WHEN** the owner switches F1 pages or new messages arrive
- **THEN** both page labels and the Tab/Shift+Tab and F1/Esc hints stay at the same positions
- **AND** the selected page remains distinct while only Messages shows its existing scroll hints

#### Scenario: F1 frame follows terminal size
- **WHEN** the owner enlarges and reduces the terminal with either F1 page open
- **THEN** both pages use the same current body and keep their frame within the terminal
- **AND** Messages retains its existing wrapping, page height and bounded scrolling

#### Scenario: Controller page keeps the F1 frame
- **WHEN** the owner switches to and from the Controller page at 80×26 or 120×40
- **THEN** the frame corners, the page labels and the Tab/Shift+Tab hint stay at the same positions as on Help and Messages
- **AND** the F1/Esc hint stays at its position on Help

### Requirement: F1 history view lifecycle

Each opening SHALL select `THIS SCREEN`, close all `more` lines and reset the Messages position. Closing help SHALL retain history.
Redraws SHALL NOT add entries. Long text and origins SHALL remain readable through wrapping and scrolling.
New results SHALL appear newest first while Messages is open.
The view SHALL retain its screen-row offset and clamp it after content or terminal size changes.

#### Scenario: F1 history handles empty and changing content
- **WHEN** the owner opens an empty Messages page, receives new results while scrolled, or resizes the terminal
- **THEN** the page shows an empty-state label or the current history without an invalid scroll position
- **AND** closing and reopening help selects `THIS SCREEN` and resets the Messages position without removing entries

#### Scenario: Long message text remains readable
- **WHEN** a result or its origin contains long Unicode text at 80×26 or 120×40
- **THEN** the message frame wraps its full text and origin inside its width
- **AND** local scrolling permits reading every screen row without changing the underlying work

### Requirement: Local F1 page controls

Within F1, Tab SHALL select the next tab and Shift+Tab the previous tab. The order SHALL be `THIS SCREEN`, `KEYS`, `CONTROLLER` and `MESSAGES`.
On Messages, Up/Down and PageUp/PageDown SHALL scroll entries. On Controller, the arrows SHALL select controls. F1/Esc SHALL close help.
These local controls SHALL NOT change global bindings or values behind the overlay.
Pad press and release under help SHALL keep their behavior.

#### Scenario: F1 navigation stays inside the overlay
- **WHEN** the owner changes F1 pages or scrolls Messages at either supported size
- **THEN** the visible page and history position change without moving parameters or banks behind help
- **AND** F1/Esc closes help while ordinary controls outside help retain their roles

### Requirement: F1 controller tab

F1 SHALL have a `CONTROLLER` tab after `KEYS`. It SHALL draw the `[layout]` of one connected device inside the F1 frame.
Each control SHALL show a label of not more than 6 cells. The label SHALL be the action that the control does now on the screen under F1, with the open edit layer and the learned bindings.
A free control SHALL show `-`. A binding to an action that the program does not have SHALL show `-` too. Each control kind SHALL have its own brackets.

#### Scenario: Controller tab draws the device top
- **WHEN** the X-Session Pro is connected and the owner opens the F1 `Controller` tab at 80x26 or 120x40
- **THEN** the tab draws each control of its layout at its place with its kind
- **AND** each label is the short label of the action that the same control does through the MIDI dispatch

#### Scenario: Controller labels follow the screen and the edit
- **WHEN** the owner opens the `Controller` tab on F2, on F3, and on F2 with the pad edit open
- **THEN** each label shows the action of that screen and layer
- **AND** a learned binding shows over the profile action, and a free control shows `-`

#### Scenario: Every action has a short label
- **WHEN** the program lists all its actions
- **THEN** each action has an ASCII short label of 1 to 6 cells

### Requirement: Pitch Gate help separates settings from sound

Pads help SHALL state that Pitch Gate acts only on pattern notes, not manual hits or previews. On but inapplicable feedback SHALL explain the source or pitch restriction in text. The `more` line of the Pitch Gate recipe SHALL explain linked slices, positive pitch and the next-grid cut. F1 SHALL NOT open with that explanation. Toggle popups SHALL keep pad identity, saved state and applicability.

#### Scenario: Pitch Gate help explains an inaudible manual toggle
- **WHEN** keyboard or raw MIDI toggles Pitch Gate while the owner plays manual pads with edit open or closed
- **THEN** visible help explains unchanged manual sound and the popup identifies the pad, saved setting and applicability
- **AND** the Pitch Gate `more` line explains pattern-only linked-slice positive-pitch cuts with effective controls
