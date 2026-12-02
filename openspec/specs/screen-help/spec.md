# screen-help Specification

## Purpose
Help at the bottom of every screen with current toggle states and a next-step hint; full help on F1.

## Requirements

### Requirement: On-screen help
The system SHALL show at the bottom of every screen help grouped by actions, with the current state of a toggle only when the screen does not show that state elsewhere, and a hint for the next step; keys are drawn as key caps, distinct from their text; full help opens on F1.

#### Scenario: Toggle in the help
- **WHEN** the files screen is open and the preview is switched off
- **THEN** the help shows "preview: off", not only the key

#### Scenario: State shown once
- **WHEN** the pads screen is open and the selected pad is in gate mode at −3 dB
- **THEN** the pad panel shows "mode gate" and "volume -3 dB", and the help line says only "mode" and "volume" next to their keys

#### Scenario: Keys look like keys
- **WHEN** any screen is open
- **THEN** every key of the help line is drawn as a cap with its own background, the text next to it is plain

### Requirement: Help line fits the terminal

Every screen SHALL reserve a fixed 3-row bottom help band. The content above it SHALL keep its position when help changes. Screen groups SHALL come first with the main step, then BANK, REC and screens. Groups SHALL drop whole from the end when space is short. At 80x26 and 120x40, keep one complete effective Help key if its group drops. Full Help SHALL show all groups.

#### Scenario: Narrow terminal
- **WHEN** the terminal supports the kitty protocol, it is 140 columns wide and the Chop screen is open
- **THEN** every group of the screen and BANK are visible, with the P cap for `to pads` among the first items
- **AND** the screens group drops, and full Help shows it

#### Scenario: One row on the pads screen
- **WHEN** the terminal supports the kitty protocol, it is 140 columns wide and the Pads screen is open
- **THEN** the default help has no key with a modifier
- **AND** the columns use as many rows as their longest group needs

#### Scenario: The Help entry survives a dropped group
- **WHEN** normal keyboard help shows at 80x26 or 120x40 and the group for Help does not fit
- **THEN** the footer shows one complete effective Help key
- **AND** a replacement key appears in place of the old key, and no shortcut appears when Help has no key
- **AND** the keyboard cue fits the rows beside the connected SMC-PAD strip

### Requirement: Help group columns

Each help group SHALL use a column of up to 3 `key text` rows, with its coloured name left of the first row.
Shorter groups SHALL put the name on the free first row above their items.
Columns SHALL be separated by `│`.
Groups over 3 items SHALL continue in a second column under the same name, without another group's columns between.

#### Scenario: Columns on the pads screen
- **WHEN** the terminal is 140 columns wide and the pads screen is open
- **THEN** the help shows the columns PAD, CHANGE, BANK, REC and the screens in this order, every item of a group under the one before

#### Scenario: The same order on every screen
- **WHEN** the owner opens the pads, the chop and the files screens in turn
- **THEN** BANK stands right after the screen's own groups on each of them

#### Scenario: Too narrow for all
- **WHEN** the terminal is 100 columns wide and the files screen is open
- **THEN** the screen's groups and BANK are whole, the screens group is gone, and nothing is cut in the middle of a group

#### Scenario: Nothing jumps
- **WHEN** the owner opens the edit mode of a pad, holds Ctrl, lets it go and presses `Esc`
- **THEN** the grid, the panel and the strip stay on the same rows all the time; only the
  help band changes

### Requirement: First steps hint
The system SHALL, while no pad holds a sample, say on the pads screen how to put one there; short-lived messages (a controller connects, audio is unavailable) do not remove the hint — it is back as soon as the message is gone.

#### Scenario: Empty session
- **WHEN** the program starts with no samples on pads and there is no other message
- **THEN** the hint line says "F6 files · Enter take · pad place"

#### Scenario: A message passes
- **WHEN** no pad holds a sample, the program shows "MIDI connected" and the message fades out
- **THEN** the first-steps hint is on the pads screen again

#### Scenario: Done with the hint
- **WHEN** the first pad gets a sample
- **THEN** the hint is not shown anymore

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

### Requirement: Help line per settings tab
The system SHALL list on the settings screen only the keys that work on the open tab.

#### Scenario: Audio tab
- **WHEN** the Audio tab is open
- **THEN** the help line has no "learn" and no "clear"

### Requirement: Screens group in key order
The system SHALL list the screen keys of the help line in ascending key order: help, chop, files, settings.

#### Scenario: The last group of the help line
- **WHEN** any screen shows its help line
- **THEN** the screens group reads F1, F3, F6, F12 in that order

### Requirement: Help for a held modifier

Held-modifier help SHALL show only working Ctrl/Alt chords or Shift commands and full-velocity pads, naming J/L roles where applicable.
Without Shift commands, Shift SHALL show only the pad hint.
Release SHALL restore usual help.
With modifier events, usual help SHALL show only plain keys.
Without them, Ctrl/Alt combinations and Chop Shift+H SHALL remain.
Text input SHALL keep typing priority without modifier help.

#### Scenario: Hold Ctrl
- **WHEN** Pads is open with default bindings and the owner holds Ctrl
- **THEN** help shows only Ctrl chords, including T for output, C for copy and 1…8 for banks
- **AND** it shows no R microphone action or unmodified keys; release restores usual help

#### Scenario: Hold Alt
- **WHEN** Chop is open and the owner holds Alt
- **THEN** help shows only Alt chords, including J/L for the right bound and R for microphone
- **AND** release restores usual help

#### Scenario: Hold Shift
- **WHEN** Pads is open and the owner holds Shift
- **THEN** help shows only full-velocity pads and a pad hit has full velocity as before

#### Scenario: A lost release
- **WHEN** Ctrl is held, focus is lost and the next event is a pad key without Ctrl
- **THEN** usual help returns

#### Scenario: Typing a filter
- **WHEN** the filter input is open and the owner holds Shift to type a capital
- **THEN** the help line does not change

#### Scenario: No kitty protocol
- **WHEN** the terminal does not report modifiers
- **THEN** the usual help shows the working Ctrl/Alt combinations without waiting for a held modifier

#### Scenario: Shift help names reverse hit chopping
- **WHEN** Chop is in listen mode and the owner holds Shift
- **THEN** help names H for fewer hit cuts and full-velocity pads
- **AND** it does not list the unshifted H command as the action of Shift+H

### Requirement: Help in plain words
The system SHALL make the help line say what the hands can do now, in plain words: at
most four groups named by the job (MOVE, CUT, BOUNDS, PADS, EDIT…), the most used first,
and after them the screens (F-keys) and the help (F1);
every item is a key cap and a verb ("J L cursor", "M cut"); the direction letters are
shown, the arrows are named once in F1; in an edit mode the line shows only the edit keys
and the way out.

#### Scenario: The chop line reads as jobs
- **WHEN** the chop screen is open in the listen mode
- **THEN** the help line has the groups MOVE (J L cursor, I K zoom), CUT (M cut, Y equal
  parts), BOUNDS (Ctrl J L left, Alt J L right) and PADS (P to pads, Enter edit), and no
  item is longer than a key and two words

#### Scenario: The edit line
- **WHEN** the pad edit mode is open on the ENV page
- **THEN** the help line shows only EDIT: I K the page and the parameter, J L the value,
  a pad hit to listen, Enter or Esc to close

### Requirement: Manual save feedback

Each manual save request SHALL show `Session saved` for five seconds after success, or an Error notice with the current refusal reason after failure.
Ctrl+S and a learned `session.save` button SHALL use the same action and feedback.
Successful autosave SHALL stay silent.
Notice lifetime or acknowledgement SHALL NOT clear pending work, read protection or persistent save failure.

#### Scenario: The manual save speaks
- **WHEN** the owner presses Ctrl+S and the save succeeds
- **THEN** the notice line shows `Session saved` for five seconds before returning to the hint unless another notice takes priority

#### Scenario: The autosave is silent
- **WHEN** the session autosaves successfully after an idle period
- **THEN** no message shows and the hints and screen stay as they were

#### Scenario: Repeated manual refusals each explain the reason
- **WHEN** the owner requests manual saves twice while the write problem or read protection remains
- **THEN** each request shows its current refusal as an Error and adds its own history entry
- **AND** pending changes remain and no `Session saved` result appears

#### Scenario: Keyboard and controller save feedback agree
- **WHEN** keyboard and raw MIDI request the same save through Ctrl+S and a learned `session.save` button
- **THEN** both report the same success, write refusal or read-protection result and notice level
- **AND** both retain the same pending work and saved bytes after failure

### Requirement: The pads switch in the help
The system SHALL show in the help line of the pads, files and chop screens the pads switch with its state: `O pads: shown` or `O pads: hidden` among the Ctrl keys, which show while Ctrl is held; without the kitty protocol, where a held Ctrl is not seen, the full help (F1) lists the switch: the usual line of the chop screen has no room left for it within the three help rows.

#### Scenario: The help names the state
- **WHEN** the pads are hidden and the owner holds Ctrl on F6
- **THEN** the help line says `pads: hidden` next to `O`

### Requirement: The chop hint follows the work
The system SHALL say in the hint line of the chop screen the next step for the state of the chop: no cuts yet — `Y` or `Space` and `M`; cuts and no slice on a pad — `P` lays them on pads; slices on pads — the bounds move with `Ctrl`/`Alt` and `J` `L` and the pads follow; no hint in the edit.

#### Scenario: The hint after a layout
- **WHEN** the slices of a chop lie on pads
- **THEN** the hint says how to move a bound, not how to start a chop

### Requirement: Combos read as combos without kitty

Without the extended keyboard protocol, the system SHALL write modifier keys as full
combinations, consistently: Ctrl+Z, Alt+R, Shift+H, Ctrl+J/L and Alt+J/L. With modifier
events, held-modifier help SHALL keep the modifier in its group and show the key caps.

#### Scenario: One way to write Ctrl
- **WHEN** Chop is open without the extended keyboard protocol
- **THEN** undo reads Ctrl+Z like Ctrl+T, bounds read Ctrl+J/L and Alt+J/L, microphone
  reads Alt+R, and the reverse hit command reads Shift+H

### Requirement: The cut removal reads as such
The system SHALL name `Backspace` on the chop screen "remove cut" in the help line and in
F1, not "join".

#### Scenario: The owner looks for a way to remove a cut
- **WHEN** the chop screen is open in the listen mode
- **THEN** the help line has `Bksp remove cut` in the CUT group

### Requirement: The change scope in the help line

The system SHALL show the next edit scope in the Pads help line with the mark toggle. It SHALL say `edit: this pad`, `edit: marked (N)`, or `edit: bank` for the applicable scope. It SHALL name `Ctrl+A` as `mark bank` in F1. The scope SHALL remain visible when a terminal hides Ctrl combinations until the owner holds Ctrl.

#### Scenario: Scope in the help line
- **WHEN** Pads selects one pad, marks three pads, then marks the bank and clears marks
- **THEN** the help line shows `edit: this pad`, `edit: marked (3)`, `edit: bank`, and `edit: this pad` in that order
- **AND** the mark state stays visible and the same pad operations affect the same pads

#### Scenario: The mark keys in the full help
- **WHEN** the owner opens F1 on Pads
- **THEN** it names `Ctrl+A mark bank`, and no key named `scope`

### Requirement: Plain words for no key releases
The system SHALL, in a terminal that gives no key releases, mark the status for the
session with `no key releases: gate pads play one-shot` and add to the full help (F1) a
row that says Ghostty, kitty, WezTerm and foot give key releases. With key releases there
is neither the marker nor the row.

#### Scenario: Plain words for no key releases
- **WHEN** the terminal gives no key releases
- **THEN** the status says `no key releases: gate pads play one-shot`

#### Scenario: F1 says where releases come from
- **WHEN** the terminal gives no key releases and the owner opens F1
- **THEN** F1 has a row that names Ghostty, kitty, WezTerm and foot; in a terminal with
  key releases the row is absent

### Requirement: Help follows the cleaned keymap

Help and recording hints SHALL use effective keys, including owner overrides.
Default Pads help SHALL name J/L values, U/O banks and Ctrl+C copy.
Default Chop help SHALL name H hits, Shift+H fewer hits, Ctrl+G normalize and Tab assign order while assigning.
F1 SHALL show controls omitted from bottom help.
Help SHALL NOT advertise unbound old chords as former actions.

#### Scenario: Pads help names values and new bank keys
- **WHEN** the owner opens F1 on Pads using default bindings
- **THEN** J/L change values, U/O change banks and Ctrl+C takes a copy

#### Scenario: Chop help names the moved commands
- **WHEN** the owner opens F1 on Chop using default bindings
- **THEN** it names H hits, Shift+H fewer hits and Ctrl+G normalize
- **AND** while assigning it names Tab for order, without advertising the ignored hit commands

### Requirement: Recording help follows effective keys

Default recording help SHALL name Ctrl+R pattern recording, Alt+R microphone hold and Ctrl+T output. Without releases, microphone help SHALL name toggle. Owner recording keys SHALL override defaults in help. Pattern recording SHALL remain distinct from audio capture. No help SHALL advertise an unimplemented SMC-PAD hold or factory role.

#### Scenario: Microphone help follows release support
- **WHEN** the owner views microphone help or records with the default key
- **THEN** the key is Alt+R, with hold/release instructions when supported and toggle instructions otherwise

#### Scenario: Help respects an owner recording key
- **WHEN** the owner explicitly maps Ctrl+R to microphone recording
- **THEN** help names that effective key and does not claim it only shows a move notice or records A1

#### Scenario: Full help distinguishes the three recording targets
- **WHEN** F1 opens with default keys on each current screen
- **THEN** Ctrl+R names A1 recording, Alt+R names microphone and Ctrl+T names output
- **AND** owner overrides and `none` change those labels without an obsolete move notice

### Requirement: Copy help stays distinct from swap

A pending copy SHALL show `COPY · hit a pad` and cancellation instructions, distinct from swap, without moving the three-row help band.
The shared mode badge SHALL identify copy even when compact help omits its detail.
Existing copy placement, confirmation and cancellation actions SHALL remain unchanged.

#### Scenario: Copy in hand is visible without a mode redesign
- **WHEN** a copy is taken in hand on Pads in a small or large terminal
- **THEN** `COPY · hit a pad` or its compact COPY badge and cancel instructions are visible without implying swap
- **AND** grid, panel and strip rows stay fixed when the help changes

### Requirement: Screen help keeps its current controls and learning groups

Pads, Settings, Files, Chop and FX SHALL keep their bottom/full help, action groups, effective keys, toggle states and modifier help.
The registry SHALL preserve group order, the three-row band and width rules.
Settings SHALL keep tab-specific help.

#### Scenario: Each registered screen keeps its effective help
- **WHEN** the owner opens each current screen with keys or equivalent MIDI actions and then opens full help
- **THEN** bottom help and full help keep that screen's existing action groups, effective keys and modifier rules
- **AND** owner overrides, the three-row band, group order and narrow-terminal behavior remain unchanged
- **AND** Settings help still follows its current tab and FX still names its block and parameter controls

### Requirement: Screen learning group compatibility

Screen learn SHALL keep the current Pads, Files, Chop and FX groups.
Pads edit SHALL retain PADS · EDIT.
Chop edit SHALL retain CHOP · EDIT with one bounds page.
FX SHALL keep its FX group without another edit group.
F10 SHALL NOT open screen learn on Settings.

#### Scenario: Screen learning keeps its existing entry points
- **WHEN** the owner opens screen learn through keyboard or raw MIDI actions on Pads, Files, Chop and FX in separate runs
- **THEN** each screen uses its existing screen group, Pads edit uses PADS · EDIT and Chop edit uses CHOP · EDIT
- **AND** FX has no separate edit group, Chop retains one bounds page and cancellation saves no pending binding
- **AND** the same learn action on Settings does not open screen learn or add a new learning path

### Requirement: MIDI list screen group compatibility

Settings SHALL keep its existing MIDI learning list, group names and order.
Opening Settings from Pads, Files, Chop or FX SHALL keep the corresponding screen group open.

#### Scenario: MIDI list keeps screen groups and their order
- **WHEN** the owner opens Settings from Pads, Files, Chop or FX through keyboard or raw MIDI actions in separate runs
- **THEN** the MIDI tab opens the corresponding screen group and keeps all existing group titles and ordering
- **AND** global, screen and edit assignments keep their existing learning scopes without renaming saved groups

### Requirement: Learn the save action from F12

The F12 MIDI tab SHALL list `session.save` as `save session` under GLOBAL.
The existing learning steps SHALL accept note and CC buttons, require Enter to save, and support Esc to cancel.
After restart, the confirmed assignment SHALL use the same save action and feedback as Ctrl+S on every input screen.
Learning SHALL NOT require a configuration edit or a new factory assignment.

#### Scenario: The save action appears in GLOBAL
- **WHEN** the owner opens the MIDI tab on F12 and opens GLOBAL
- **THEN** the action list contains one `save session` row for a button

#### Scenario: Save learning waits for confirmation
- **WHEN** the owner starts learning `save session` and presses an unused note or CC button
- **THEN** the row shows the pending assignment without changing the saved configuration
- **AND** Esc cancels the pending assignment without saving the session

#### Scenario: The learned save button survives restart
- **WHEN** the owner confirms a pending `save session` button and restarts the program
- **THEN** the saved GLOBAL assignment remains available without a configuration edit
- **AND** the button saves the current session on Pads, Files, Chop, FX and Settings with `Session saved` feedback

#### Scenario: The learned save button retries after write refusal
- **WHEN** a save fails through the button learned from F12 and the owner removes the write problem
- **THEN** pressing that button again saves the pending work and clears `Save failed`
- **AND** the next edit can autosave silently

### Requirement: Project transition refusal feedback

A refused project transition SHALL show the current save or target-read reason without a success notice or a new question.
The picker SHALL remain available for retry or cancellation.
Shared edits and picker entry SHALL use the existing keyboard and MIDI actions.
Picker selection, confirmation and text input SHALL keep their existing keyboard paths.

#### Scenario: A refused transition explains its reason
- **WHEN** an open or create request fails because source saving or target access fails
- **THEN** each request shows the current reason without `Session saved` or a project-open success notice
- **AND** no new mode or question replaces the picker

#### Scenario: Keyboard and MIDI project entry share transition safety
- **WHEN** keyboard and raw MIDI runs make the same edits and open the picker through their existing actions
- **AND** the owner selects or types the same target and confirms with the keyboard
- **THEN** both runs retain the same source work on refusal and save the same source work before success

### Requirement: Notice levels and origins

Transient notices SHALL use Done, Info, Warn or Error and record Keyboard, the actual Device, or System as origin.
They SHALL use `✓` cyan, `·` muted, `!` magenta and `✗` bold magenta respectively.
Existing transient and startup messages SHALL enter the same model without inventing device identity.
Text-input prompts, ongoing recording/loading state and persistent save status SHALL retain their separate precedence and meaning.

#### Scenario: Notice appearance identifies its level
- **WHEN** a notice of each level appears in a separate fixture
- **THEN** its glyph, text and style identify the level without relying on color alone
- **AND** the stored origin identifies the keyboard, actual device or system

#### Scenario: Each produced result keeps its meaning
- **WHEN** an existing operation succeeds, refuses the request or completes after a delay
- **THEN** its notice level comes from that result, not from matching words in its text
- **AND** loading completion removes only its own ongoing loading state, not an unrelated Error

#### Scenario: Device notices retain the actual event source
- **WHEN** two controllers alternate commands, deferred pad actions and parameter changes through their production profiles
- **THEN** each resulting notice retains that event's actual device origin, without borrowing the other controller's identity
- **AND** a keyboard result records Keyboard while startup, loader and connection events record System
- **AND** source metadata does not change velocity, command order, epochs, releases or audio routing

#### Scenario: Input prompts retain typing priority
- **WHEN** a filter, name or picker text line is open while background notices arrive
- **THEN** its prompt and cursor stay usable and pad keys still type without playing
- **AND** the notices enter history without replacing the text input

#### Scenario: Startup warnings enter history once
- **WHEN** startup produces warnings or errors and frames redraw repeatedly
- **THEN** each produced notice enters history once with System origin
- **AND** rendering recording time or loading progress does not flood history

### Requirement: Notice lifetimes and owner acknowledgement

Done and Info SHALL last three seconds of visible time, Warn six seconds and manual save success five seconds.
Error SHALL wait for the next new owner press or control movement, without consuming that action.
Releases, MIDI clock, background events and redraws SHALL NOT acknowledge Error.
Startup notices, including the no-key-releases warning, SHALL retain their existing keyboard acknowledgement rules.

#### Scenario: Startup acknowledgement retains its exceptions
- **WHEN** startup warnings or errors appear and keyboard or controller events arrive
- **THEN** general startup notices retain their existing first-key-event acknowledgement
- **AND** keymap warnings keep their separate queue and require a new keyboard press after the warning appeared
- **AND** repeats, releases, modifiers and hidden warnings retain the existing keymap warning behavior
- **AND** each startup result enters history once without changing the effective bindings or read protection

#### Scenario: Timed notices use their visible lifetime
- **WHEN** controlled time reaches a Done, Info, Warn or manual save-success deadline
- **THEN** the notice ends at three, three, six or five seconds respectively and the next notice or normal hint appears

#### Scenario: Hidden notices retain their visible time
- **WHEN** an editor prompt or a higher-priority state hides a timed notice
- **THEN** its visible lifetime pauses until the notice line can show it again
- **AND** new notices still enter history while that line is unavailable

#### Scenario: A delayed update preserves the next notice lifetime
- **WHEN** an update finds an expired notice with another notice pending
- **THEN** the next notice starts its remaining visible lifetime at that update
- **AND** time before that update does not expire a notice that never appeared

#### Scenario: Owner acknowledgement keeps the original action
- **WHEN** an Error is visible and the owner presses a keyboard key, pad or control
- **THEN** that action acknowledges the Error and still follows its normal production route exactly once
- **AND** persistent save state and existing pad-release behavior remain unchanged

#### Scenario: Background and release events cannot dismiss errors
- **WHEN** an Error is visible and note-off, CC release, MIDI clock, loader completion or timer events arrive
- **THEN** the Error stays until a new owner press or control movement
- **AND** required releases and background work still complete normally

### Requirement: Notice priority and bounded queue

Notice priority SHALL be Error, Warn, Done, Info.
A lower level SHALL wait behind a live higher level. An equal level SHALL replace it. A higher level SHALL interrupt it.
Interrupted notices SHALL retain remaining visible time.
Pending storage SHALL hold at most 50 notices and discard the oldest at its lowest level on overflow, never the active Error.
Queue removal SHALL NOT remove an entry from the separate history.

#### Scenario: An informational result cannot hide an error
- **WHEN** an Error is visible and an Info or Done notice arrives without a new owner action
- **THEN** the Error stays visible and the lower-level notice waits
- **AND** both results remain in message history

#### Scenario: Interrupted notices retain remaining time
- **WHEN** a higher-level notice interrupts a timed notice and later ends
- **THEN** the interrupted notice resumes with only its remaining visible time
- **AND** an equal-level replacement does not replay the replaced notice

#### Scenario: Queued notices retain priority and production order
- **WHEN** a notice ends with several notices pending
- **THEN** the highest pending level appears first, with older notices first within that level
- **AND** interruption does not change a notice's original production order

#### Scenario: Expired notices do not resume after interruption
- **WHEN** a higher-level notice arrives exactly at or after the current timed notice's deadline
- **THEN** the expired notice does not enter the pending queue or appear again
- **AND** its history entry remains eligible for the latest 50 entries

#### Scenario: Pending notice overflow remains bounded
- **WHEN** more than 50 pending notices accumulate behind an active Error
- **THEN** the active Error remains and pending storage stays within 50
- **AND** overflow removes the oldest lowest-level pending notice while history retains its own latest 50 entries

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

### Requirement: F1 navigation boundaries

Up/Down SHALL move one screen row. PageUp/PageDown SHALL move one visible page.
Page selection SHALL retain the Messages position until help closes. Scrolling SHALL stop at the content boundaries.
Repeated F1, Esc and page-selection presses SHALL NOT act again. Repeated scrolling MAY continue. Releases SHALL NOT navigate.
Existing input priority and unrelated keyboard and MIDI actions SHALL retain their routes.

#### Scenario: F1 controls retain input priority and bindings
- **WHEN** the owner uses local help keys with text entry, a picker, a question or learning active
- **THEN** the existing higher-priority input state retains those keys and its existing result
- **AND** outside those states a learned help action or an effective keyboard help binding still opens and closes help

#### Scenario: Pad releases survive F1 navigation
- **WHEN** keyboard or raw MIDI holds a pad across opening help, changing its page and closing help
- **THEN** the original release reaches its existing pad and no extra hit or release occurs
- **AND** new pad presses under help retain their existing production route

### Requirement: Truthful question controls

An existing question SHALL show ASK, its current target and effective keyboard answers. The help SHALL name only connected controller inputs that can answer through normal dispatch. This includes a learned `ui.confirm` when it can answer. Binding questions SHALL show keyboard confirmation and any working cancel path. Other questions SHALL keep their safety rules and answers.

#### Scenario: Questions show effective working answers
- **WHEN** an existing question opens with default keys, owner key overrides or a working connected controller binding
- **THEN** its answer line names only controls that actually confirm or cancel that question
- **AND** recorded keyboard/raw-MIDI runs through advertised paths retain the existing result and refusal behavior

#### Scenario: Missing controller confirmation stays honest
- **WHEN** a controller has no binding that answers the current question
- **THEN** the question shows its keyboard answers without claiming STOP, Apply or another unavailable controller path
- **AND** no new action or binding is created by drawing the answer line

#### Scenario: Learned shared confirmation appears only when it works
- **WHEN** the owner saves `ui.confirm` on a button and opens each current question with that controller connected
- **THEN** the question names the button only if its press can answer the current question within the current target limits
- **AND** disconnecting the controller removes its answer label without changing keyboard answers

### Requirement: Question answer layout

At both supported terminal sizes, an existing question SHALL retain its target summary, safety warnings and keyboard answer row.
Long target lists SHALL use a visible omitted-row count instead of pushing answers outside the question.
Controller rows SHALL follow the keyboard row. Excess controller rows SHALL use an omitted-row count.
This view SHALL NOT change the stored target or the comparison that asks again when the target changes.

#### Scenario: Question answer rows keep safety visible
- **WHEN** a question has more target or controller rows than fit at 80 by 26 or 120 by 40
- **THEN** its target summary, safety warnings and keyboard answers stay inside the question
- **AND** omitted rows have a visible count
- **AND** the stored confirmation target and its refusal checks stay unchanged

### Requirement: Full help remains readable across pages

F1 SHALL wrap long keys and descriptions without lost text at 80x26 and 120x40 on every current screen.
The current position and effective page keys SHALL remain visible.
Tabs SHALL retain independent offsets. Reopening SHALL start at the first key-table row.
Resize and content changes SHALL clamp to the last full viewport.
The frame's accepted recording caption SHALL remain visible on either tab.
Fixed safety rows, compact-help rows and audio behavior SHALL remain unchanged.

#### Scenario: Every full help row is reachable
- **WHEN** the owner pages through F1 on each current screen at either supported size
- **THEN** long keys, descriptions, recording instructions and cross-bank erasure identities remain readable without lost text
- **AND** the visible page controls follow effective bindings rather than disabled defaults
- **AND** ordinary modifier help does not advertise commands that require the F1 key table

#### Scenario: Full help retains accepted recording feedback
- **WHEN** accepted CountIn, Recording, erasure, Finishing or Idle changes while either F1 tab is open
- **THEN** the visible caption follows that accepted phase and position without a premature queued state
- **AND** the complete target list remains reachable without hiding fixed safety rows

#### Scenario: Help page offsets follow local lifecycle
- **WHEN** the owner changes help tabs, resizes, changes the key-table content or reopens F1
- **THEN** tab offsets remain independent, content changes clamp to a valid viewport and reopening starts at the first key-table row
- **AND** the underlying screen, bank, selection and recording state remain unchanged by page navigation

### Requirement: Bound modifier help includes zoom

Chop Ctrl and Alt help SHALL name effective I/K zoom controls beside their existing J/L bound controls.
F1 SHALL include the effective modified zoom bindings.
Removed or rebound keys SHALL NOT appear as zoom controls.

#### Scenario: Held bound modifiers show working zoom keys
- **WHEN** Chop shows Ctrl, Alt or full help with default or overridden zoom bindings
- **THEN** the help identifies working zoom and bound keys without changing their actions
- **AND** an explicit owner removal or different action changes the shown zoom controls

### Requirement: Pitch Gate help separates settings from sound

Pads help SHALL state that Pitch Gate acts only on pattern notes, not manual hits or previews. On but inapplicable feedback SHALL explain the source or pitch restriction in text. The `more` line of the Pitch Gate recipe SHALL explain linked slices, positive pitch and the next-grid cut. F1 SHALL NOT open with that explanation. Toggle popups SHALL keep pad identity, saved state and applicability.

#### Scenario: Pitch Gate help explains an inaudible manual toggle
- **WHEN** keyboard or raw MIDI toggles Pitch Gate while the owner plays manual pads with edit open or closed
- **THEN** visible help explains unchanged manual sound and the popup identifies the pad, saved setting and applicability
- **AND** the Pitch Gate `more` line explains pattern-only linked-slice positive-pitch cuts with effective controls

### Requirement: Pattern help names the current next step

Count-in help SHALL name cancellation and state that pad hits are not recorded yet. With A1 and no active pass, help SHALL name recording and pass Undo. Recording help SHALL name end, erasure and pass Undo. Erasure help SHALL name silent pad targets and the return to playing. The setup focus SHALL name field selection, value changes and the end of the focus. F1 SHALL include actions omitted from compact help. Existing effective-key, modifier and fixed three-row rules SHALL remain.

#### Scenario: Recording help changes with the accepted phase
- **WHEN** count-in, recording, erasure and the setup focus appear in separate fixtures
- **THEN** help names the working next step and effective keys for that phase
- **AND** the end of the setup focus or erasure returns to the applicable previous help without moving screen rows

#### Scenario: Count-in and idle help name hidden rules
- **WHEN** count-in runs, then the pass ends and A1 stays without an active pass
- **THEN** count-in help says that pad hits are not recorded yet, and idle help names recording and pass Undo with effective keys
- **AND** a `none` binding for pass Undo removes that item without a fallback

### Requirement: A completed pass reports its result

When a pass ends, App SHALL post a Done notice with the count of new hits and of replaced older hits. A pass without new hits SHALL say that it added nothing. The notice SHALL NOT replace save or audio warnings.

#### Scenario: A completed pass reports new and replaced hits
- **WHEN** a pass adds three hits, one of them replaces an older hit, and a later pass adds no hits
- **THEN** the first notice reports three new hits and one replaced hit, and the second reports that the pass added nothing
- **AND** save and audio warnings keep their priority over the notice

### Requirement: Pattern refusals explain recovery

Refused recording, length edits, erasure and pattern Undo SHALL name the actual blocking state and a working next step. Manual-save help SHALL state that saving completes the pass while playback continues. Capture overflow and the raw-hit limit SHALL use Warn notices without replacing persistent save or audio status. No-release erasure help SHALL state one loop per pad press.

#### Scenario: Pattern warnings explain limits without claiming success
- **WHEN** a phase, newer Undo step, full pattern or capture overflow prevents an operation
- **THEN** the notice identifies the actual limit and keeps applicable recovery controls visible
- **AND** it does not show a success result or hide save and audio warnings

#### Scenario: Save and erase fallbacks are stated before use
- **WHEN** F1 shows pattern recording help with or without key-release support
- **THEN** it explains pass completion on manual save and the applicable erase hold or one-loop fallback
- **AND** microphone hold or toggle remains a separate instruction

### Requirement: Pattern view help names its keys and marks

When A1 exists, ordinary Pads help SHALL show the effective view keys. F1 SHALL explain the onset, between-line and multiple-hit marks, the playback plate, the all-pads row and the underlined banks. Owner overrides and `none` SHALL stay effective in help.

#### Scenario: Pattern view help names view keys and marks
- **WHEN** Pads shows A1 with default or owner-moved view keys, and the owner opens F1
- **THEN** the help line shows the effective view keys, and F1 explains each mark of the strip and the bank row
- **AND** a `none` binding removes the key from help without an invented fallback

### Requirement: Pattern tidy help and results

Pattern controls SHALL show a Clear A1 row with the count of A1 hits and the key that runs it. An empty A1 SHALL show the row dim. A result SHALL post a Done notice with its count, for example `A1: pad Q kick erased, 5 hits. Ctrl+Z restores.` or `A1 cleared: 12 hits.`. A command that changes nothing SHALL post an Info notice.

#### Scenario: Pattern tidy results name their counts
- **WHEN** the owner erases a pad with hits, clears A1, and then erases a pad without hits
- **THEN** each change posts a Done notice with its count, and the empty erase posts an Info notice
- **AND** pattern controls name the effective Clear A1 key

### Requirement: Erasure help names both forms

In whole-pad erasure, the help line SHALL say that a pad erases all its A1 hits. It SHALL name Undo and the exit keys. F1 SHALL explain both erasure forms: under the playhead in a pass, whole pads outside a pass.

#### Scenario: Erasure help names both forms
- **WHEN** the owner turns on erasure on Pads outside a pass and opens F1
- **THEN** the help line names the whole-pad erasure, Ctrl+Z and Esc
- **AND** F1 explains held erasure in a pass and whole-pad erasure outside a pass

#### Scenario: Erasure outside Pads names Pads
- **WHEN** no pass is active, the owner is on Chop and presses Alt+E
- **THEN** erasure stays off and an Info notice says to erase pads on Pads (F2)

### Requirement: Quantize help names the next hits

When the owner selects Quantize or Strength in pattern controls, the row hint SHALL start with `next hits`. Strength SHALL keep its step after it: `next hits, step 10`. F1 SHALL say that Quantize and Strength set the next recorded hits and do not move saved hits.

#### Scenario: Quantize help names the next hits
- **WHEN** the owner selects Quantize, then Strength in pattern controls, then opens F1
- **THEN** each selected row shows `next hits`
- **AND** F1 says that a change does not move saved hits

### Requirement: Counts and undo name what they mean

A count of one hit SHALL say `1 hit`. Other counts SHALL say `N hits`. This SHALL apply to pad counts, notices and questions. The undo notice of a pattern step SHALL say what came back: `undo: pad <key> hits back on A1`, `undo: A1 hits back` or `undo: A1 before the pass`. A notice after a pattern step SHALL name the undo control of the last input device.

#### Scenario: Counts and undo name what they mean
- **WHEN** the owner erases a pad with one hit, presses Ctrl+Z, clears A1 and presses Ctrl+Z
- **THEN** the pad count and notice say `1 hit`, and the undo notices say `undo: pad W hits back on A1` and `undo: A1 hits back`

#### Scenario: The erase notice names the SMC-PAD undo
- **WHEN** the owner erases a pad with the SMC-PAD in erase mode
- **THEN** the notice names «PAD BANK + 2 undo», not Ctrl+Z

### Requirement: The pad edit help comes first

While the pad edit is open, the help row SHALL show the edit group before the A1 group.
If the A1 group does not fit, it SHALL drop whole, as other groups do. F1 SHALL show it.

#### Scenario: The pad edit help comes first
- **WHEN** the owner opens the pad edit at 80x26
- **THEN** the help row shows the edit keys before the A1 keys
- **AND** the A1 group drops whole when it does not fit, and F1 shows it

### Requirement: F1 wraps whole words

F1 SHALL wrap descriptions and keys at spaces. A word wider than its column SHALL wrap inside the word.

#### Scenario: F1 wraps whole words
- **WHEN** the owner opens F1 at 80x26
- **THEN** no line ends inside a word that fits its column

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

### Requirement: Controller tab selection

On the `Controller` tab, the arrows SHALL select the nearest control in their direction. Empty places SHALL be skipped.
A line under the drawing SHALL give the control name, its kind, its action and the action's full label.
The selection SHALL NOT send an action or change a value. Pad presses and releases under F1 SHALL keep their route.

#### Scenario: Arrows select controls on the drawing
- **WHEN** the owner moves the selection with the arrows across the X-Session layout
- **THEN** the selection skips empty places and stops at the edges
- **AND** the line under the drawing names the selected control and its action

#### Scenario: Selection does not act
- **WHEN** the owner moves the selection while a controller pad is held
- **THEN** no action, value change or sound command comes from the selection
- **AND** the pad release reaches its pad

### Requirement: Controller device pages

The `Controller` tab SHALL show one device. A top line SHALL name each connected device and mark the current one.
The ports of one ALSA client with one profile SHALL be one device. Two devices of one profile SHALL show as `<name> 1` and `<name> 2` in the order of connection.
On `Controller`, the help page actions SHALL change the device. The tab SHALL start on the device of the last MIDI event, or on the first connected device.

#### Scenario: Help page keys change the device
- **WHEN** two devices are connected and the owner presses Alt+PgDn on the `Controller` tab
- **THEN** the tab shows the other device and the top line marks it
- **AND** Alt+PgDn on the `Help` tab still pages the key table

#### Scenario: Tab starts on the last used device
- **WHEN** the owner turns a knob on the second device and then opens the `Controller` tab
- **THEN** the tab shows the second device

#### Scenario: Two devices of one profile have numbers
- **WHEN** two devices with the same profile are connected
- **THEN** the top line names them with the numbers 1 and 2 in the order of connection

#### Scenario: Ports of one device share a page
- **WHEN** the X-Session Pro connects with its ports `MIDI 1` and `MIDI 2`
- **THEN** the top line names one X-Session Pro without a number

#### Scenario: Device disconnects while its page is open
- **WHEN** the shown device disconnects while the `Controller` tab is open
- **THEN** the tab shows the next connected device, or the empty state when no device is left
- **AND** a device that connects later gets a place on the top line without a change of the current page

### Requirement: Controller tab without a drawing

A device without a valid layout that fits the frame SHALL show a list of its controls and their actions. Up and Down SHALL move the selection, and the list SHALL scroll with it.
Without a connected device, the tab SHALL show `No MIDI device is connected.` and the names of the loaded profiles.

#### Scenario: Profile without a layout shows a list
- **WHEN** a device without `[layout]` is connected and the owner opens the `Controller` tab
- **THEN** the tab lists each control with its action, and the selection scrolls the list

#### Scenario: Layout too wide for the frame shows a list
- **WHEN** a layout row has more places than the frame width allows
- **THEN** the tab shows the list for that device

#### Scenario: No device shows the known profiles
- **WHEN** no MIDI device is connected and the owner opens the `Controller` tab
- **THEN** the tab shows `No MIDI device is connected.` and the names of the loaded profiles

### Requirement: A1 overview help explains its live controls and marks

The Pattern screen help band SHALL show the effective F2, bank, view, all-rows and setup controls.
F1 SHALL explain the three velocity glyphs, `~`, the count digits and the velocity lane.
F1 SHALL also explain the detail line, the setup line, the playback plate and the row list.
An absent pattern SHALL give the effective recording action. Owner overrides and `none` SHALL change the shown keys.
Existing notice priority SHALL keep save and audio warnings visible.

#### Scenario: Overview help follows effective bindings
- **WHEN** the owner opens the Pattern screen with default keys, moved keys, or explicit `none`, then opens F1
- **THEN** the help band and F1 name only effective actions and explain event marks, velocity, the lines and row scope
- **AND** the help returns to the same Pattern screen without changing the pattern or hiding a safety warning

### Requirement: F5 names the pattern destination

Short help on other screens SHALL name the F5 destination `pattern`. The Pattern screen title SHALL be `F5 PATTERN`. The title and short labels SHALL NOT use `A1` for this screen.

#### Scenario: Pattern key names its destination
- **WHEN** the owner reads short help on Files and opens the Pattern screen with F5
- **THEN** short help names `pattern` and the title shows `F5 PATTERN` without `A1`

### Requirement: A1 correction help names its active controls

The overview help SHALL show the effective F7 entry key. In correction it SHALL state that J/L or learned MIDI step controls choose a time step. It SHALL state that a pad press adds or removes that pad's hit at this step. It SHALL name event choice, view, bank, Undo, and exit controls. F1 SHALL explain the time column, selected pad row, audio plate, multiple-event choice, and silent insertion. Owner overrides and `none` SHALL change the shown keys.

#### Scenario: Correction help follows the next action
- **WHEN** the owner opens the overview, enters correction, selects empty and multiple-event cells, then opens F1
- **THEN** help names the applicable addition, selection, removal, or exit action with effective keys
- **AND** it does not describe an edit pad press as live playing

#### Scenario: Correction help separates step from pad target
- **WHEN** the owner moves the time cursor and presses a different pad at that step
- **THEN** help and F1 identify keyboard or learned MIDI step controls as time selection and pad keys as row selection and hit toggle
- **AND** the header and result use the same step number

### Requirement: A1 correction feedback states one-hit scope

Only a successful addition, removal, or Undo SHALL report a changed event. The result SHALL name its bank, pad, step, and one-hit scope and direct the owner to Undo. The help band SHALL show the effective Undo key, including `none`. A refusal SHALL name absent A1, a conflicting owner, full capacity, or stale event as applicable and give a safe next action. Save and audio warnings SHALL keep their existing priority.

#### Scenario: Correction feedback separates focus from edits
- **WHEN** an empty-cell addition, multiple-event focus, removal, Undo, and stale selection occur in order
- **THEN** only addition, removal, and Undo claim a changed hit, and each names one-event scope
- **AND** a refusal or F1 preserves the edit target and existing safety warnings

#### Scenario: Correction feedback separates focus from removal
- **WHEN** a multiple-event focus, removal, Undo, and stale selection occur in order
- **THEN** only removal and Undo claim a changed hit, and each names one-event scope
- **AND** a refusal or F1 preserves the edit target and existing safety warnings

### Requirement: Pattern help names its action

The Pads help group for the pattern SHALL say `PATTERN`. The action that moves the setup focus SHALL use the visible text `pattern setup` with its effective binding. On the Pattern screen with the default bindings, it SHALL name `N`. A missing or disabled binding SHALL NOT show a false key. MIDI learn SHALL show `pattern` for the existing pattern screen action without changing its saved action ID or group.

#### Scenario: Pattern keys follow the effective binding
- **WHEN** the owner opens the Pattern screen and F1 with the default, moved, or disabled setup binding
- **THEN** the help group says `PATTERN` and names only the effective key for `pattern setup`
- **AND** MIDI learn shows `pattern` while old saved assignments still work

### Requirement: Help explains current SMC-PAD panel roles

With an SMC-PAD connected, F1 SHALL show the current view and physical cell labels. It SHALL explain the active PAD BANK preference, PLAY, STOP and Panic. It SHALL name grey cells as unavailable, and distinguish target hits from action cells. It SHALL show the current P1 result. Keyboard and X-Session help SHALL keep their routes. SHIFT SHALL have no unmeasured shortcut.

#### Scenario: Help names panel entry and current cells

- **WHEN** the owner opens F1 before and after the panel shows the screens view
- **THEN** F1 explains how PAD BANK shows the panel and lists the visible cells in physical order
- **AND** it names the current Redo state, gives the Panic gesture, and keeps keyboard commands visible

### Requirement: Panel answers show the active question

A visible question SHALL name the SMC-PAD P1 No and P4 Yes paths when the device is connected. The question SHALL retain its current target and keyboard answers. The panel SHALL not advertise PLAY or STOP as confirmation. A controller answer SHALL close the question with its normal success or cancellation notice.

#### Scenario: Question shows both controller answers
- **WHEN** a replacement question opens while the SMC-PAD is connected and the panel is hidden or visible
- **THEN** the question shows P1 No and P4 Yes beside its keyboard answers
- **AND** a PLAY or STOP tap leaves the question visible with the same target

### Requirement: Hints follow the last input device

The hint lines, the mode line, notices, question answer rows and mode texts SHALL use the words of the last input device. After an SMC-PAD press, hit or knob turn, they SHALL name device pads, buttons and knobs that work now. A device pad SHALL be spelled `P<n>`. After a key, they SHALL name keys as now. A release SHALL NOT change the device. A change of device SHALL redraw these texts at once. F1 SHALL keep both inputs. A question SHALL keep its target and safety text.

#### Scenario: SMC-PAD input switches hints to controller words
- **WHEN** the owner takes a file with the SMC-PAD
- **THEN** the hints and the in-hand text name pad hits and P1 cancel, and name no arrow keys or Enter

#### Scenario: A key switches hints back
- **WHEN** after an SMC-PAD input the owner presses a keyboard key on Pads
- **THEN** the hints name keys again

#### Scenario: A question changes answer words with the device
- **WHEN** a question shows after a keyboard input and the owner then turns an SMC-PAD knob
- **THEN** the answer row names P1 and P4, and the question and its target stay

### Requirement: The SMC-PAD Private port does not change the input device

The SMC-PAD Private port repeats the Master port and runs no action. A message on the Private port SHALL NOT change the last input device.

#### Scenario: A mirrored hit keeps controller words
- **WHEN** the owner hits a pad and the Private port repeats the hit before or after the Master port
- **THEN** the hints keep SMC-PAD words

#### Scenario: A mirrored message after a key keeps keyboard words
- **WHEN** the owner presses a key and then only the Private port sends a message
- **THEN** the hints keep keyboard words

### Requirement: Controller Help draws the device as printed

Controller Help SHALL draw the SMC-PAD pads with the printed numbers, 1 bottom left and 16 top right. It SHALL show that a PAD BANK hold shows the actions of the current screen, and that the screens view is one LEFT press away.

#### Scenario: Help shows pad 1 bottom left
- **WHEN** the owner opens Controller Help with an SMC-PAD connection
- **THEN** the bottom-left pad reads 1, the top-right pad reads 16, and Help names the second layer as the actions of the current screen

### Requirement: The marking hint follows the last input device

After an SMC-PAD input, the marking hint SHALL name the SMC-PAD control that drops the marks. After a key, it SHALL name the key.

#### Scenario: Marking after SMC-PAD input names PAD BANK and pad 1
- **WHEN** the owner turns marking on from the SMC-PAD panel
- **THEN** the hint names PAD BANK and pad 1 to drop the marks, and names no Esc

### Requirement: A1 shows the next live recording step

The Pattern screen SHALL use the detail line for one short instruction until the owner selects a cell, and during a pass. An empty pattern SHALL name the effective live record control. A count-in SHALL name the effective Back key or SMC-PAD command P1. With Hold panel on, the cue SHALL include PAD BANK. Without a Back key, the cue SHALL name the record control. During a pass, the instruction SHALL tell the owner to hit pads and name the finish control.

#### Scenario: A1 guides a first recording from keyboard and SMC-PAD

- **WHEN** the owner opens an empty pattern, starts a live pass, hits a pad, and finishes through either input
- **THEN** the Pattern screen names the effective controls to start, cancel the count-in, and finish the pass
- **AND** the instruction tells the owner to hit pads during recording

### Requirement: A1 playback cue follows accepted state

The A1 instruction SHALL ask the owner to wait during a pending start or finish. With hits present, it SHALL name the effective play or stop control for the accepted playback state. It SHALL name an audio wait or failure when audio cannot accept a pass.

#### Scenario: A1 offers playback only for the accepted state

- **WHEN** the owner finishes a pass, waits for acceptance, pauses or stops the loop, and starts it again
- **THEN** the instruction says to wait during publication, then follows the actual playback state

#### Scenario: A1 omits unavailable actions

- **WHEN** audio is unavailable, a keyboard binding is absent, or another mode takes priority
- **THEN** the instruction shows the reason, names only effective controls, or gives the space to the current mode

### Requirement: A1 first step fits both terminal sizes

The instruction SHALL fit at 80x26 and 120x40. It SHALL keep the header line, the beat numbers, help, and safety messages readable.

#### Scenario: A1 next step preserves the screen frame

- **WHEN** the Pattern screen draws at each supported size with an empty pattern, a pass in progress, or a recorded loop
- **THEN** the instruction fits in its line without changing the pad rows or covering warnings

### Requirement: Panic gives an instruction and result

The effective keyboard Panic key SHALL appear in Help. The SMC-PAD help SHALL name its two STOP presses. After the first press the screen SHALL show how to complete or cancel the gesture. After Panic the screen SHALL report the stop. Safety messages SHALL keep their space. With the panel open, the A1 pause cue SHALL name how to reach ordinary STOP, and output recording SHALL name the two-press finish.

#### Scenario: Panic instructions fit both terminal sizes

- **WHEN** the owner opens the panel and arms Panic at 80x26 or 120x40
- **THEN** the next STOP and the cancel route are visible with the safety messages
- **AND** the A1 and output recording cues follow the active STOP role

### Requirement: Audio settings show the click control

The Audio tab SHALL show Click level and its value from 0 to 100 percent. The help SHALL explain how to change it with the available input devices at both supported terminal sizes.

#### Scenario: Audio help names the click level controls

- **WHEN** the owner selects Click level in Audio settings with keyboard or controller input
- **THEN** the view shows the same value and the available control
- **AND** the setting and its hint fit at 80 by 26 and 120 by 40

### Requirement: The FX frame shows return and mute controls

The FX frame SHALL show the level and mute state of the current return. The keyboard SHALL select Return in the existing parameter list and use the normal value controls. M SHALL toggle its mute. The SMC-PAD SHALL use E6 for the current return, the knob of row 4. The panel SHALL show the mute action on P13. The state and hints SHALL fit both supported terminal sizes.

#### Scenario: Both inputs show the same FX return feedback

- **WHEN** the owner changes a return or mutes it with the keyboard or SMC-PAD
- **THEN** the selected slot shows its changed level or mute state
- **AND** the owner can see how to select the other slot and return to the pad screen

### Requirement: The pad edit shows sound shape controls

The pad edit SHALL show Pan and Fine tune on TONE, and Velocity and Curve on HIT. ENV SHALL show Hold after its current rows. The pitch readout SHALL show semitones and cents. The visible controls and values SHALL fit at 80 by 26 and 120 by 40.

#### Scenario: Sound shape values fit on both terminal sizes

- **WHEN** the owner selects TONE, HIT or the Hold row on ENV
- **THEN** the current values and available controls are visible at both supported sizes

### Requirement: A1 tap tempo keeps the bank row visible

On the Pattern screen, the notice row SHALL show the first keyboard tap and the BPM after an accepted second tap. The first cue SHALL expire after two seconds or on the second accepted tap. It SHALL take the place of an earlier tempo result. The header line and the pad rows SHALL remain visible. Warnings and errors SHALL keep priority.

#### Scenario: A1 tap tempo uses the notice row
- **WHEN** the owner taps tempo twice on the Pattern screen at 80x26 or 120x40
- **THEN** a notice names the new tempo and the header line and pad rows remain complete
- **AND** a higher-priority warning keeps the notice row

#### Scenario: A1 shows the first keyboard tempo tap without a controller
- **WHEN** the owner presses Alt+B once on the Pattern screen without an SMC-PAD at 80x26 or 120x40
- **THEN** the notice row says «TAP · 1 hit · tap again» and the tempo stays the same
- **AND** the header line and pad rows remain complete
- **AND** the cue disappears after its tap window or on an accepted second tap

### Requirement: A1 names the accepted transport and recording state

The Pattern screen header line SHALL show Paused with its accepted position or Stopped at the start. With hits present, its cue SHALL name resume for a control that continues, or restart for a control that returns to the start. During recording, the header line SHALL show First pass if the pattern began with no hits or Overdub if it began with hits. That label SHALL stay for the pass. The step position, grid, and recording quantize SHALL remain visible in the detail and setup lines.

#### Scenario: A1 distinguishes pause and reset
- **WHEN** the owner pauses the pattern and then presses STOP again through keyboard or raw MIDI
- **THEN** the Pattern screen first shows the paused position and the resume cue, then shows Stopped and the play cue

#### Scenario: A1 labels the pass from its initial hits
- **WHEN** the owner starts a pass with an empty pattern or a pattern with hits
- **THEN** the Pattern screen shows First pass or Overdub for the duration of that pass

### Requirement: Narrow A1 keeps its navigation help with MIDI

At 80x26 with an SMC-PAD, the Pattern screen footer SHALL use one status row and two full-width short help rows. The header line SHALL keep the bar page, and the detail line SHALL keep the step position. Short help SHALL name the bank, view and full Help controls. In Step Edit it SHALL name the pad action and the exit control.

#### Scenario: Compact A1 keeps navigation help with MIDI
- **WHEN** the owner opens the Pattern screen or enters Step Edit at 80x26 with the SMC-PAD connected
- **THEN** short help shows the navigation or edit actions for that mode

### Requirement: A1 Setup shows the controls that apply

The Pattern screen SHALL show the setup route when the pattern is absent and Step Edit when the pattern exists with no hits. While the setup focus is on, the footer SHALL show the select, change and close controls, also with Help open. On the Pattern screen and with the setup focus, Full Help SHALL cover the command panel at both sizes. Full Help SHALL show the setup keys first and omit blocked edit actions. When Enter is bound, the selected field SHALL determine its action.

#### Scenario: Absent A1 offers Setup
- **WHEN** the owner opens the Pattern screen before the pattern exists
- **THEN** the screen says how to record and names the setup route
- **AND** if the pattern exists with no hits, Step Edit remains available

#### Scenario: A1 Setup shows only applicable edit actions
- **WHEN** the owner moves the setup focus and reads the footer or F1
- **THEN** the instructions show the setup controls and omit blocked pad editing actions
- **AND** the setup controls appear at the start of Full Help and stay in the footer
- **AND** the command panel leaves Full Help readable when the panel is active

### Requirement: The A1 clear question shows its own controls

While the A1 clear question is open, its confirm and cancel controls SHALL take priority over the regular footer. The footer SHALL omit the underlying edit actions.

#### Scenario: A1 clear question hides underlying edit help
- **WHEN** the owner asks to clear A1
- **THEN** the question shows its answer controls and the footer omits the underlying edit actions

### Requirement: A1 mode help follows the active SMC panel

Pattern mode help SHALL name the active exit. Step Edit SHALL use place off. Erasure SHALL use erase off. Other modes SHALL retain their close or cancel action. The cue SHALL follow the Hold panel preference, panel visibility and verified lamp state. At 80x26 it SHALL use the full status line and leave the pad role visible. Idle help SHALL name E1 navigation.

#### Scenario: A1 tells the owner how to close the current mode
- **WHEN** the owner uses an SMC-PAD in A1 Setup or Step Edit
- **THEN** the close cue follows the hold and panel state
- **AND** at 80x26 it leaves space for the pad action in Step Edit

### Requirement: Full Help remains clear with the command panel open

At 80x26 and 120x40, the command grid SHALL stay behind all Full Help tabs. The Full Help border SHALL name the available close, tab and navigation controls. The SMC-PAD hint SHALL follow the hold or second bank route. A question SHALL keep priority and show its own answers. When Help closes, the previous screen and panel SHALL reappear.

#### Scenario: Panel and Full Help stay readable together
- **WHEN** the owner opens Full Help with the command panel open and visits Help, Messages and Controller
- **THEN** each tab shows its full text area and the border shows close and navigation
- **AND** after close, the previous panel and work screen reappear

#### Scenario: The Help border names the route for the current pad bank setting
- **WHEN** the owner uses SMC-PAD in Full Help with the hold on or off
- **THEN** the help border names the available hold or second bank route

### Requirement: Help pagination follows the visible area

Help and Messages SHALL use the rows inside the current frame for a page press and for the scroll limit. The Controller list SHALL use the same frame height. The size SHALL account for the MIDI footer, a recording caption, and a terminal resize.

#### Scenario: Help pages follow the visible rows with MIDI
- **WHEN** the owner pages through Help with the MIDI footer visible
- **THEN** the next page starts after the last visible row unless it reaches the end of the list
- **AND** a page back uses the same visible page height

### Requirement: The MIDI footer names the available panel route

The idle MIDI footer SHALL name pad bank 2 if the PAD BANK hold shortcut is off or unavailable. In Pad Edit and Slice Edit, the MIDI mode line SHALL name two P1 presses in pad bank 2 when the panel is hidden. It SHALL name one P1 press when the panel is visible. A verified hold shortcut SHALL keep its hold hint. The keyboard mode line SHALL keep its close key.

#### Scenario: Panel entry and editor close follow the available route
- **WHEN** the owner uses a connected SMC-PAD without a working hold shortcut
- **THEN** the idle footer names pad bank 2
- **AND** in Pad Edit or Slice Edit, the first P1 shows the panel and changes the close hint to one P1
- **AND** the next P1 closes the editor on the same work screen

### Requirement: An item in hand names the available way back

Copy, Swap and a file in hand SHALL show the applicable cancel control. When the hold shortcut is unavailable, P1 SHALL show the panel first and cancel on the next press. An open target menu SHALL name P1 as Back to targets. The keyboard hint SHALL name Esc. A short mode line SHALL keep the full `IN HAND` label.

#### Scenario: Placement hints follow reveal and target menu state
- **WHEN** an item is in hand and the owner uses SMC-PAD without a working hold shortcut
- **THEN** the hidden panel hint names two P1 presses in pad bank 2
- **AND** the target panel names pad bank 1 for placement and one P1 for cancel
- **AND** P1 in the target menu returns to the targets and keeps the item in hand

### Requirement: Key help names all Settings tabs

The Settings help row for Tab SHALL name Audio, Input, MIDI and Paths.

#### Scenario: Settings help names Paths

- **WHEN** the owner opens the key help on Settings
- **THEN** the Tab action names Paths with the other Settings tabs

### Requirement: Settings help follows its active tab

The live hint and F1 SHALL describe the active Settings tab. Input SHALL describe viewing MIDI input. Paths SHALL name row selection and Enter to open the folder picker. The folder picker SHALL name browse, select and cancel controls. The Audio and MIDI tabs SHALL describe their own controls.

#### Scenario: Settings help follows the current controls

- **WHEN** the owner visits Audio, Input, MIDI and Paths and opens the folder picker
- **THEN** the live hint and F1 name only controls that apply to the current tab or picker

### Requirement: Step Edit help names the pads mode keys

In Step Edit, the short help SHALL name the pad action of the current pads mode, the Tab switch and the exit key.
After an SMC-PAD input, it SHALL name the SMC-PAD controls. Full Help SHALL list the Pattern screen keys of change 176 in the PATTERN group.

#### Scenario: Step Edit help follows the pads mode
- **WHEN** the owner opens Step Edit, reads the short help, presses Tab and reads it again after a key and after an SMC-PAD hit
- **THEN** the help says `pads = steps` or `pads = sounds`, names Tab and Enter, and names the SMC-PAD controls after an SMC-PAD hit
- **AND** F1 lists J/L, I/K, U/O, Y/H, Backspace and Ctrl+Backspace in the PATTERN group

### Requirement: No pattern cue names the SMC-PAD record control

Without a pattern on the Pattern screen, the mode line and the second line of the absent state SHALL name the way to make the first pattern.
After a key, they SHALL name the setup key. After SMC-PAD input, they SHALL name RECORD and no panel cell, because no cell opens the setup focus.
The texts SHALL fit at 80x26 and 120x40.

#### Scenario: No pattern cue names RECORD after SMC-PAD input
- **WHEN** the owner opens the Pattern screen without a pattern after SMC-PAD input, then after a key, at 80x26 and 120x40
- **THEN** after the SMC-PAD input the mode line says «No pattern · RECORD record» and the second line says «RECORD makes the first pattern»
- **AND** no text names a setup cell
- **AND** after the key the lines name the record key and the setup key

### Requirement: Pattern help names the controls of the last input

After SMC-PAD input, the short help and mode line SHALL show only controller actions. Use cell labels and knob numbers with their roles.
After a key, they SHALL name keys only. The setup route SHALL show its effective key. With Setup open, the screen SHALL show field selection, value change and Back. A turn of a setting knob SHALL show its number, role and accepted value.
The lines SHALL fit at 80x26 and 120x40.

#### Scenario: Pattern help follows the last input device
- **WHEN** the player uses the `step` cell, E2, Enter and Tab on the Pattern screen at both supported sizes
- **THEN** after the SMC-PAD input the help names the `steps / sounds` cell and knob 2 as `row`, and names no Enter, Tab or letter key
- **AND** after the keys the help names Enter and Tab, and names no pad number or knob

### Requirement: F1 opens on the tasks of the current screen

F1 SHALL open on the `THIS SCREEN` tab. The tab SHALL list the tasks of the screen and mode as recipes of one to three lines. Only the selected recipe SHALL show its steps. The others SHALL show only titles. Each recipe SHALL name its controls in order of use. The recipes SHALL use the effective bindings and SHALL NOT name a removed or rebound key. The Pattern screen SHALL have the recipes "Record a beat", "Write steps", "Change one hit", "Erase a pad", "Bars, tempo, grid" and "Undo".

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
- **THEN** "Record a beat" names RECORD and the pads, and "Bars, tempo, grid" names the knobs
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

### Requirement: Assign names the available controls

The Assign line SHALL show Apply and Cancel at both terminal sizes for a placement in order. A placement by hand has nothing to apply, so its line SHALL show only `place off`. Keyboard hints SHALL name Enter and Esc. SMC-PAD hints SHALL name P4 and P1, with the applicable hold or reveal route. In the placement menu, hints SHALL name the current return control. A saved binding SHALL keep its actual action. Help SHALL name LEFT for Screens and P3 for Redo.

#### Scenario: Assign hints name the active panel route
- **WHEN** the owner opens Assign and uses the keyboard or SMC-PAD with the panel hidden
- **THEN** in order, the line shows the Apply and Cancel route for that input at both screen sizes
- **AND** by hand, the line shows the `place off` route
- **AND** the SMC-PAD line shows the hold or the two presses in pad bank 2 as applicable

#### Scenario: Assign menu names the way back to targets
- **WHEN** the owner presses LEFT to open Screens over Assign with the command panel visible
- **THEN** the line names the available return route for the last input device
- **AND** that control restores To pads and its Apply and Cancel controls without changing the plan
- **AND** factory hints name P1 or Esc, while a saved P1 with another action names reopening PAD BANK when available, or Esc otherwise

### Requirement: The save recovery line names direct answers

The exit save recovery line SHALL show the same answers as the question. For SMC-PAD input, it SHALL show P4 Retry Save and P1 Back without a PAD BANK hold. For keyboard input, it SHALL show Enter and Esc.

#### Scenario: Exit save recovery line names its direct answers
- **WHEN** exit save recovery is visible after keyboard or SMC-PAD input
- **THEN** the line names the applicable controls at 80×26 and 120×40
- **AND** the SMC-PAD line does not ask for a PAD BANK hold

### Requirement: Settings show the available value controls

The Audio tab SHALL show the value role as inactive for the device rows when JACK routing is unavailable. Its hint SHALL explain why. Other available rows SHALL still show the value control. Ordinary MIDI value rows SHALL name E2 after SMC-PAD input and the keys after keyboard input. The screen SHALL NOT name an unavailable encoder as an active control.

#### Scenario: Settings hints follow the input and row
- **WHEN** the owner selects an Audio device or value row and a MIDI value row at 80×26 and 120×40
- **THEN** the screen explains the unavailable Audio device rows and names the current control on the editable rows
- **AND** MIDI value rows name E2 after a turn and J/L after a key

### Requirement: The output take names the next STOP action

The output take SHALL name only the current STOP action without the panel: stop preview, pause A1, or end recording. The screen SHALL show when the requested save waits for the pause. With the panel open, it SHALL name the two-press stop of all sound and save of the take. After the first press, it SHALL show how to complete or cancel it. Keyboard recording controls SHALL stay.

#### Scenario: The output take distinguishes ordinary STOP and Panic
- **WHEN** an output take runs with an active preview and A1 at both supported terminal sizes
- **THEN** the hint names only the next STOP action with the panel closed
- **AND** with the panel open the hint describes the two STOP presses and the cancel path after the first press

### Requirement: Files shows its current task first

The Files keyboard help SHALL put the current file task before idle Pattern controls. With the default keymap, the Files group SHALL show selection, preview and filter at 80x26 and 120x40. When a file is in hand, the `IN HAND` group SHALL show the target and return controls first. An active Pattern pass or erase mode SHALL keep its controls first. With no file in hand, a visible warning about a newer Undo step SHALL put Pattern controls first.

#### Scenario: Files keeps its controls in a narrow terminal
- **WHEN** the owner opens Files at 80x26 or 120x40 with or without kitty keys while no Pattern pass, erase mode or Undo warning is active
- **THEN** the Files controls come first and show how to select, preview and filter
- **AND** the Help shortcut stays visible

#### Scenario: Files in hand puts the placement controls first
- **WHEN** the owner takes a file with no active Pattern pass or erase mode
- **THEN** the first help group names the target and the route to put the file back

#### Scenario: The Pattern pass keeps its controls first on Files
- **WHEN** the owner opens Files during count-in, recording or finish
- **THEN** the first help group names the current recording control or wait step

#### Scenario: Files keeps Pattern recovery controls while the warning shows
- **WHEN** the owner tries to undo a Pattern pass from Files and a newer edit blocks Undo
- **THEN** Pattern controls come first while the warning shows
- **AND** Files controls come first when the warning no longer shows
- **AND** if a file is in hand, the placement and return controls stay first

### Requirement: Roll instructions follow the input device

Roll SHALL show the rate, held pads and its exit on Pads and Pattern.
Instructions SHALL follow the last input device and the current command or playing layer.
Full Help SHALL explain that release ends the roll and preserves the original sound.
The instructions SHALL fit at 80x26 and 120x40 without moving the fixed help band.

#### Scenario: Roll hints follow keyboard and controller input
- **WHEN** separate keyboard and raw MIDI runs enter Roll and change its rate at both supported sizes
- **THEN** each view shows the effective control, current group state and exit for that input
- **AND** a missing keyboard release shows its limit without limiting a MIDI hold
- **AND** keyboard input shows Shift+N and Left/Right
- **AND** SMC-PAD input shows bank 1 knob 7 rate
- **AND** the command layer shows PAD BANK to play and P7 roll off
- **AND** the playing layer shows how to open the panel and leave Roll

### Requirement: Hints are a control and two words

The hint line under the help groups SHALL have at most 5 items. Each item SHALL be a control and at most 2 words. Items SHALL be separated by `·`. Names and numbers SHALL NOT count as words.

#### Scenario: Hints are a control and two words
- **WHEN** the owner opens each screen and each mode with the keyboard at 80x26 and at 120x40
- **THEN** each hint item is a control and at most 2 words, and the line has at most 5 items

### Requirement: Notices are short

A notice SHALL have at most 8 words. Names in quotes, file names, pad names and numbers SHALL NOT count. A notice about more than 4 items SHALL give their count and the first and last item, not a list. A notice SHALL fit one row at 80 columns.

#### Scenario: A notice has at most eight words
- **WHEN** any action makes a notice
- **THEN** the notice has at most 8 words

#### Scenario: A long result gives a count
- **WHEN** the owner places 16 slices on pads in order
- **THEN** the notice gives the count of placed slices, the first and the last pad and the undo control, and does not list each slice

### Requirement: SMC-PAD texts name no keyboard keys

After an SMC-PAD input, the hint line, the mode line, notices, question answers and mode texts SHALL NOT name a keyboard key. F1 SHALL keep both devices.

#### Scenario: The SMC-PAD walk shows no keyboard names
- **WHEN** the owner enters each screen and mode with the SMC-PAD at 80x26 and at 120x40
- **THEN** no text outside F1 names `Ctrl`, `Alt`, `Shift+`, `Esc`, `Enter`, `Tab`, `Backspace`, `PgUp`, `PgDn` or an F key

### Requirement: One undo word source

Each text that names the undo control SHALL take it from one source in the words of the last input device. After an SMC-PAD input it SHALL be `P2 undo`. After a key it SHALL be the key of the undo action.

#### Scenario: Undo after an SMC-PAD cut names P2
- **WHEN** the owner cuts a slice with the SMC-PAD
- **THEN** the notice names `P2 undo` and no keyboard key

### Requirement: Chop names the real cells

The SMC-PAD words for a Chop panel action SHALL come from the cell that does the action on the open panel. A text SHALL NOT name a fixed pad number for a panel action.

#### Scenario: Chop names the real cells
- **WHEN** the owner opens Chop with slices after an SMC-PAD input
- **THEN** the words for `to pads` and `by hand` name the cells that do these actions on the Chop panel

### Requirement: F1 THIS SCREEN is short

F1 THIS SCREEN SHALL show at most 12 rows for each screen with its details closed. A step SHALL have at most 5 words. A recipe title SHALL have at most 3 words. A missing key SHALL show as empty, not as `none`.

#### Scenario: THIS SCREEN fits
- **WHEN** the owner opens F1 THIS SCREEN on each screen at 120x40
- **THEN** the page has at most 12 rows, each step has at most 5 words and no row says `none`
