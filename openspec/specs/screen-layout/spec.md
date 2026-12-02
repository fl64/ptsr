# screen-layout Specification

## Purpose
Use a shared frame for Pads, Files and Chop. Keep pad visibility, waveform space and startup loading information consistent as the terminal size changes.

## Requirements

### Requirement: One layout for the screens with pads
Pads (F2), Files (F6) and Chop (F3) SHALL share strip and grid size and position: wave above, pads left, mode column right.
The full-width strip SHALL show live output on F2, the selected file on F6, and the sample with cuts on F3.
The bank row SHALL stand directly above the grid on each screen.

#### Scenario: The same frame on every screen
- **WHEN** the owner switches F2 → F6 → F3 in the same terminal
- **THEN** the strip and the pad grid stay at the same rows and columns, and the pads look the same, waves included; only the right column and the content of the strip change

### Requirement: Screen columns and titles

The right column SHALL start at the bank row. F2 SHALL show meters and the pad panel. F6 SHALL show its path and filter above the file list. F3 SHALL show slice information. The title SHALL stand above the strip. It SHALL name the held file or error on F6 and the file and slices on F3. Other mode indicators SHALL use shared title badges.

#### Scenario: The folder above its list
- **WHEN** the Files screen is open
- **THEN** the folder path stands above its first list row in the right column
- **AND** mode badges do not move the strip, grid, bank row, or right column

### Requirement: Playback slots keep their positions

The existing playback slots SHALL retain their widths and playback rules. The idle PLAY slot SHALL be blank inside its ten cells. Active PLAY and LISTEN SHALL keep their text and position.

#### Scenario: Idle playback keeps its space without text
- **WHEN** Pads has no sounding pad at 80x26 or 120x40, then a pad starts and stops
- **THEN** the idle PLAY slot is blank and active PLAY appears in the same ten cells
- **AND** the screen title, mode badges, and shared rows do not move

### Requirement: Wave strip height

The strip SHALL take all height left by the grid and pad waves, at least 8 rows.
When space is short, pad waves SHALL shrink first, then the strip down to 3 rows, so a 26-row terminal still fits the whole grid.

#### Scenario: A tall terminal gives the strip the rest
- **WHEN** the terminal is 60 rows high
- **THEN** the pads draw their waves in three rows, the strip takes all the rows left above them, more than 8, and is the same height on F2, F6 and F3

#### Scenario: A low terminal
- **WHEN** the terminal gets lower step by step
- **THEN** the pad waves take fewer rows first, then the strip gets lower down to 3 rows, and the whole grid always fits

### Requirement: Hide the pads
`Ctrl+O` SHALL toggle the pad grid on F2, F6 and F3, with one persistent state shared across restarts.
When hidden, the strip SHALL replace the grid in the left column from the title line down, with one pad line below.
The right column SHALL retain its full height from the title line without truncation.
Chop assign SHALL show the grid while open.

#### Scenario: Hide the pads
- **WHEN** the owner presses `Ctrl+O` on the pads screen
- **THEN** the grid is gone, the strip is taller by the rows of the grid, and the pad line shows the bank row with bank 1 in brackets and then `pad W kick` for the selected pad W

### Requirement: Hidden-grid pad line

The pad line SHALL show every bank with the same fill as above the grid, the open bank in brackets, then the selected pad's name.
It SHALL flash on a hit.
While open-bank pads are held or flash, that bank's glyphs SHALL show only those pads, in white, then return to the fill.
A narrow window SHALL truncate the pad part first.

#### Scenario: Every bank in the pad line
- **WHEN** the pads are hidden, bank 1 is open and bank 3 holds sounds
- **THEN** the pad line shows every bank with its number, bank 3 with its fill and bank 1
  in brackets, each in its color, the same as the bank row above the grid

#### Scenario: A hit lights in the bank row
- **WHEN** the pads are hidden and the owner holds pad Q of bank 3
- **THEN** while pad Q is held or flashes, the glyphs of bank 3 in the bank row show only
  pad Q, in white, no other pad of the bank; after that they show the fill again

#### Scenario: The right column keeps its rows
- **WHEN** the pads are hidden
- **THEN** the right column shows all of it as with the pads shown: the L and R meters and the overload light with the pad panel on F2, the path and the list on F6, the slice line and the side list on F3

#### Scenario: The same on every screen
- **WHEN** the pads are hidden and the owner switches to F6 and F3
- **THEN** both screens draw without the grid, with the same pad line and the same strip height

#### Scenario: The pad line flashes
- **WHEN** the pads are hidden and the owner hits pad Q
- **THEN** the pad line names pad Q and flashes like a hit pad

#### Scenario: The plan shows the grid
- **WHEN** the pads are hidden and the owner opens the assign mode on the chop screen
- **THEN** the grid is drawn with the plan while the assign mode is open, and is hidden again when it closes

#### Scenario: The choice survives a restart
- **WHEN** the owner hides the pads and restarts the program
- **THEN** the pads are hidden; `Ctrl+O` shows them, and a restart keeps them shown

### Requirement: The splash in the wave strip
At start, the master wave strip above the pad grid SHALL show a splash instead of the silent wave until the first sound.
It SHALL show `ptsr - PT's SampleR`, build version, loading line and this exact logo:

```
           
  _ _/_ __
 /_// _\/ 
/         
```

With fewer than four strip rows, the splash SHALL show `ptsr` and the loading line instead of full logo, name and version.

#### Scenario: The splash at start
- **WHEN** the owner starts ptsr
- **THEN** the wave strip shows the logo, `ptsr - PT's SampleR`, the version and the
  loading line, and the pads, the help line and the status line show as always

### Requirement: First sound ends the splash

The first sounding keyboard/controller pad note, sequenced pad note, sample preview or started recording SHALL end the splash permanently and show the wave. A manual request SHALL end it only when the audio queue accepts it while the project is ready. Rejected requests, absent audio, unready projects and silent events SHALL NOT end it. Keys or elapsed time alone SHALL NOT close it.

#### Scenario: A pad hit during the splash
- **WHEN** the splash shows and the owner hits pad `Q`
- **THEN** pad `Q` plays at once and the strip shows the wave from then on

#### Scenario: Sounding pattern notes end the splash without selecting a pad
- **WHEN** an accepted current-project pattern note starts while the splash shows
- **THEN** the strip changes to live output without changing the selected pad or input-source identity
- **AND** an empty pattern, silent event or unready project does not close the splash

### Requirement: Splash screen and edit scope

The splash SHALL appear only on Pads, with other screens showing their own content.
Returning to Pads before the first sound SHALL show it again.
Pad edit SHALL replace it with its envelope or filter curve.
Closing edit before the first sound SHALL restore the splash.

#### Scenario: A command key during the splash
- **WHEN** the splash shows and the owner presses F3
- **THEN** the chop screen shows its own content; when the owner returns to the pads screen
  before the first sound, the splash shows again

#### Scenario: The pad edit takes the strip from the splash
- **WHEN** the owner opens the pad edit before the first sound
- **THEN** the strip shows the envelope or filter curve instead of the splash
- **AND WHEN** the owner closes the edit before the first sound
- **THEN** the splash shows again

### Requirement: Splash loading status

The session SHALL load before the first screen.
The loading line SHALL count pads with samples loading, say `ready` after loading, or name a file that failed to load.
Sample loading SHALL continue under the splash, and the rest of the screen SHALL remain as usual.

#### Scenario: A missing sample on the splash
- **WHEN** the session names a sample file that does not exist and the owner starts ptsr
- **THEN** the loading line names that file

### Requirement: Persistent save status

Every screen SHALL keep one `*` instead of `Unsaved`: dim when saved, yellow when pending. Only its color SHALL change.
It SHALL follow the project name or stay separate if that name is absent or omitted.
Write refusal SHALL add `Save failed` with existing warning style and width priority until saving succeeds.
Notices SHALL NOT hide either indicator. Saving SHALL dim `*` and remove `Save failed` only after success.
Save timing, retries and stored data SHALL stay unchanged.

#### Scenario: Pending work has a visible save state
- **WHEN** a keyboard or controller action changes the session before autosave
- **THEN** the status shows a yellow `*` on Pads, Files, Chop, FX and Settings instead of `Unsaved`

#### Scenario: A save failure stays visible after its notice
- **WHEN** a save fails and its notice expires or another notice appears
- **THEN** `Save failed` remains visible in the shared status line on every screen, including small and large supported terminals
- **AND** no new mode opens, no row moves, and existing help, notices and controls remain available

#### Scenario: Successful retry clears the save warning
- **WHEN** a manual retry saves all pending work
- **THEN** `*` becomes dim and `Save failed` disappears from the status
- **AND** a later edit makes `*` yellow until its save succeeds

#### Scenario: Pending work uses a quiet project marker
- **WHEN** save state changes between saved and pending with a visible, absent or width-omitted project name at either supported size
- **THEN** one `*` changes between dim and yellow without moving status columns or showing `Unsaved`
- **AND** a save failure keeps the marker and adds the full warning until saving succeeds

### Requirement: Shared title mode badges

Every screen SHALL use shared title composition. Badge colors SHALL remain yellow for PadMode, cyan for On and magenta for Attention. Transport SHALL share the first mode badge, or occupy the first badge when no mode is active. ASK, recording and remaining modes SHALL follow in their existing order. At most three badges SHALL appear, separate from fixed playback slots. Color alone SHALL NOT identify a mode.

#### Scenario: Mode badges follow the active screen state
- **WHEN** keyboard or raw MIDI actions enter and leave existing modes on Pads, Files, Chop, FX and Settings
- **THEN** their title badges follow the actual current state on the next frame
- **AND** leaving a mode removes its badge without moving shared screen rows

#### Scenario: Badges retain identity without color
- **WHEN** title badges appear in a terminal with limited colors
- **THEN** their text still distinguishes mode, editing, learning, questions and recording

### Requirement: Badge width and compatibility

At supported widths, badges SHALL retain screen identity, transport feedback, questions and the active PadMode label. Compact labels SHALL precede removal of lower-priority badges. File details SHALL yield space first. Crowded Chop headers MAY use `#i/n` for variants and `Nsl` for slice counts without losing these numbers. PLAY and LISTEN SHALL retain their ten-cell slots, styles, actual-playback semantics and stable following columns. Badges SHALL NOT change sound, keys, data or input order.

#### Scenario: Narrow titles retain the pad mode
- **WHEN** several badges compete for title width at 80×26
- **THEN** the screen and current pad mode remain readable, with lower-priority badges omitted
- **AND** no text crosses the title boundary

#### Scenario: Playback slots remain stable beside modes
- **WHEN** PLAY or LISTEN changes between actual playback and silence with optional badges present
- **THEN** each playback slot retains its ten-cell width and existing active or idle style
- **AND** following title content stays in the same columns during that playback change

### Requirement: Shared value popup

An applied parameter change SHALL show its object, parameter and formatted value for one second, with a range bar for numeric values.
The popup SHALL use the strip's top right or the corresponding content area below the title on screens without a strip.
It SHALL NOT move rows or hide editor prompts or questions.
Local highlights and limited-pad counts SHALL remain. Pickup waiting or refusal SHALL NOT show an unapplied value.

#### Scenario: Values appear on every screen
- **WHEN** keyboard or raw MIDI changes an applicable value on each current screen
- **THEN** the shared popup names the actual object, parameter and applied value for one second
- **AND** its expiry restores the underlying content without another input

#### Scenario: Refused and limited values remain truthful
- **WHEN** pickup waits, the system refuses a change, or a scope contains pads at their limits
- **THEN** no refused value appears as applied
- **AND** applied scope changes retain the existing count of limited pads

### Requirement: Value popup deadlines

Only an actual value change SHALL start or restart the one-second deadline.
The deadline SHALL use elapsed time, including time behind a higher-priority overlay.

#### Scenario: Value deadlines follow actual changes
- **WHEN** repeated equal values or a limit prevent another change after an applied change
- **THEN** the original popup expires exactly one second after that applied change
- **AND** a later actual change starts a new one-second deadline

### Requirement: Value popup object identity

Object labels SHALL identify the original pad and bank, slice, shared FX slot, master or Settings choice.
A pad-scope popup SHALL name one actual pad value, not imply that all marked pads have that value.
Buffer choices SHALL identify the configured request. Wave choices SHALL state that they apply on the next start.
The popup SHALL disappear if its recorded value or object changes, or a project replaces the current session.

#### Scenario: Value snapshots retain their original object
- **WHEN** the owner selects another pad or screen while a popup remains active
- **THEN** the popup still names the original object and its applied value
- **AND** undo, object replacement or project replacement cannot leave an obsolete value visible

### Requirement: Value popup priority

Help, text entry, pickers, questions and learning SHALL hide the popup without changing their input routes.
Existing notices and local highlights SHALL retain their behavior.

#### Scenario: Editor prompts take priority over values
- **WHEN** Help, text entry, a picker, a question or learning covers an active value popup
- **THEN** the popup does not cover that interface
- **AND** closing that interface after the value deadline does not restore the expired popup

### Requirement: Shared status segments

The status SHALL show save failures, recording, input, audio and project in that order.
Recording SHALL show seconds when space permits.
Input SHALL keep `KB` and the last used connected controller number, such as `M8`.
Only the newest source SHALL have emphasis for one second after receipt. Expiry SHALL retain both labels.
Missing origin SHALL NOT become a guessed device. No transport or layer indicator SHALL appear before its feature exists.

#### Scenario: Status follows keyboard and connected inputs
- **WHEN** keyboard and two connected MIDI devices produce events in turn
- **THEN** the input segment keeps `KB` and the last used controller number, with emphasis on the newest input during its original one-second deadline
- **AND** source metadata does not change velocity, action results, audio routing or release ownership

#### Scenario: Disconnect cannot leave a false active device
- **WHEN** a device disconnects and a delayed event from its old connection arrives
- **THEN** the input list does not show that old connection as connected or active
- **AND** a reconnect gets a current connection identity without inheriting a stale highlight

### Requirement: Last controller identity

The number SHALL use existing connected-source numbering, without a new physical-device grouping inferred from port names.
Only actual controller input SHALL select it. Keyboard input, releases, equal values, derived notifications and stale deliveries SHALL NOT select another number.
The controller field SHALL NOT list full port names, other controllers or a count.
Full port names and input events SHALL remain available in F12 Input.

#### Scenario: Only the last used controller number stays visible
- **WHEN** M8 produces new input among ten connected controllers, its highlight expires and the owner uses the keyboard
- **THEN** KB and M8 remain in the input segment without a controller list or count
- **AND** later input from M10 replaces it with M10, while releases and stale events do not select another number

### Requirement: Last controller connection lifetime

Before the first controller input or after that controller disconnects, the segment SHALL show no controller number.
Reconnection SHALL NOT inherit a disconnected connection's last-used state.
Missing metadata SHALL NOT select or invent a number.

#### Scenario: Last controller number requires current connection input
- **WHEN** controllers connect before any input, then one produces input, disconnects and reconnects
- **THEN** the number appears only after current-connection input and disappears on its disconnection
- **AND** reconnection and late input from the old connection do not restore the old last-used state

### Requirement: Stable controller segment width

Input SHALL reserve `KB`, one marker per source and a field for the widest current controller number.
With an unchanged connected set and terminal width, keyboard activity, number changes and expiry SHALL NOT move following status columns.
Connection changes and terminal resizing MAY recompute that width. Safety indicators SHALL retain their existing priority.

#### Scenario: Controller activity keeps status columns fixed
- **WHEN** input alternates between M1, M8 and M10 among ten connected controllers and their highlights expire
- **THEN** the reserved controller segment width and following audio and project columns stay unchanged at both supported terminal sizes
- **AND** marker changes and number changes do not expand the segment or remove safety indicators

### Requirement: Permanent keyboard identity

`KB` SHALL remain visible before any input, without connected controllers and after its highlight expires, subject to existing safety width priorities.
Keyboard repeats and releases SHALL NOT extend its highlight.
Keyboard activity SHALL NOT restart the retained controller's deadline.

#### Scenario: Keyboard stays visible without controllers
- **WHEN** no controller is connected and a keyboard press, repeat and release occur
- **THEN** `KB` remains visible before, during and after its one-second highlight
- **AND** repeats and releases do not extend the original deadline or move following status columns

### Requirement: Input source identity

Source metadata SHALL retain the actual port, connection identity and original receipt time through direct and deferred MIDI routes.
A new connection SHALL have a new identity. Missing metadata SHALL NOT establish a connection or guess a source.
These rules SHALL NOT change action dispatch, notice acknowledgement, project epochs, velocities or release ownership.

#### Scenario: First input can precede the connection notice
- **WHEN** a connection produces input before its connected notification reaches the source model
- **THEN** that input stays pending until the matching connection notification arrives
- **AND** only its original, unexpired deadline can highlight the newly listed connection

#### Scenario: Missing source metadata stays unknown
- **WHEN** a routed event has no connection or origin metadata
- **THEN** it cannot establish a connected-device entry or highlight an inferred device
- **AND** its existing action, sound and release behavior stays unchanged

### Requirement: Input source highlight lifetime

Only a new keyboard press or MIDI owner input SHALL start the one-second highlight.
Releases, keyboard repeats, equal knob values and derived notifications SHALL NOT restart it.
Queued delivery SHALL NOT extend the deadline or replace a source with an older input.
Project replacement SHALL NOT rename input sources or restart their deadlines.

#### Scenario: Input highlights retain original receipt time
- **WHEN** direct or deferred MIDI notifications arrive after another source produced newer input
- **THEN** the source highlight still follows the newest original input and expires one second after receipt
- **AND** releases, repeats and derived notifications do not extend that deadline

### Requirement: Input source continuous values

Continuous values SHALL compare within their own connection, channel and control.
Old connections and older control values SHALL NOT replace the current comparison.
The first value in a new connection SHALL count as movement, even if an old connection sent the same value.

#### Scenario: Source knob comparison does not inherit an old connection
- **WHEN** a late old connection sends the same knob value before the current connection's first value
- **THEN** only the current connection's value starts its highlight
- **AND** the old event does not seed its comparison

#### Scenario: Source knob comparison rejects older values per channel and control
- **WHEN** an older control value arrives after a newer value and the owner repeats the newer value
- **THEN** neither delivery restarts the highlight
- **AND** equal values on different channels or controls remain independent

### Requirement: Compact audio status

The permanent status SHALL use actual backend, buffer size, sample rate, latency, master volume and project values.
It SHALL NOT show CPU percentage or zero xruns. CPU diagnostics SHALL remain available in Settings.
Nonzero xruns and audio loss SHALL retain their warnings and width priority.

#### Scenario: Compact status retains actual audio values
- **WHEN** the audio format, backend, master or project changes at either supported size
- **THEN** the status shows the current values without permanent CPU or zero-xrun fields
- **AND** nonzero xruns, audio loss and Settings CPU diagnostics remain available

### Requirement: Status width priorities

At supported widths, the status SHALL omit project first, then audio detail, then input detail.
It SHALL keep recording, persistent save warnings, audio-loss warnings, nonzero xruns and the no-key-releases marker visible.
Long device or project names SHALL NOT cover these indicators or escape the status row.
Omitted input details SHALL NOT remove message-history origin information.

#### Scenario: Narrow status retains safety indicators
- **WHEN** recording, a failed save, audio warnings and long input/project labels compete at 80×26
- **THEN** optional details shorten or disappear while recording and applicable safety indicators remain readable
- **AND** the help band and shared screen rows do not move

### Requirement: Overlay image safety

A text overlay SHALL remain visible with kitty graphics enabled or disabled.
An intersecting image SHALL be hidden or removed before the text draws and restored after the overlay ends.
Dismissal, expiry, resize and screen changes SHALL leave no stale overlay or missing wave.
Text prompts and questions SHALL retain precedence over value popups.

#### Scenario: A value overlay restores its wave
- **WHEN** a value popup covers a kitty wave and expires without further input
- **THEN** graphics commands hide the intersecting image before the text and restore it after expiry
- **AND** graphics-disabled rendering shows equivalent readable text without kitty commands

#### Scenario: Resize and questions keep overlays readable
- **WHEN** a question opens or the terminal resizes while a value popup is active
- **THEN** text remains inside its area, the question stays readable and the underlying wave restores when appropriate

### Requirement: Visual timer progress

Unchanged badge and status content SHALL avoid repeated reconstruction.
Caching SHALL NOT stop notice expiry, value expiry, input highlights, recording elapsed time, level meters or existing playback indicators.
The UI SHALL update those states when their inputs or deadlines change without requiring another owner action.
This optimization SHALL NOT change audio-thread work or input ordering.

#### Scenario: Unchanged views do not freeze timed feedback
- **WHEN** no new owner action arrives while recording, meters, values or notices remain active
- **THEN** elapsed time and levels advance, expired feedback ends and the UI reuses unchanged static content
- **AND** current playback indicators still follow real voices

### Requirement: Assignment target text bounds

At supported terminal sizes, the assignment sidebar SHALL wrap target names by terminal-cell width.
A wide grapheme SHALL move to the next row if the remaining row has too few cells. A long word SHALL split only between graphemes.
This formatting SHALL NOT change assignment targets, confirmations or input routing.

#### Scenario: Long assignment target names stay in the sidebar
- **WHEN** an assignment target name contains wide or combining graphemes near the sidebar's right edge
- **THEN** every visible grapheme fits inside its row at 80 by 26 and 120 by 40
- **AND** the target order, pad names and assignment actions stay unchanged

### Requirement: Offline screen catalogue

The system SHALL provide `task screens` for deterministic ANSI screen files under `renders/screens/` at 120×40 and 80×26.
Names SHALL use `<screen>-<mode>-<width>x<height>.ansi`.
A checked matrix SHALL cover every registered screen and applicable current mode. Missing entries SHALL fail a test.
Generation SHALL NOT open audio or MIDI devices, change projects or require new dependencies.

#### Scenario: Catalogue covers screens and existing modes
- **WHEN** the offline catalogue generator runs
- **THEN** both sizes contain every registered screen and its applicable normal, edit, marking, placement, learning, question, recording and message states
- **AND** the catalogue includes F1 Help and Messages without claiming a hardware graphics pass

#### Scenario: Missing catalogue entries fail coverage
- **WHEN** a required screen/mode entry or supported size is absent from the catalogue matrix
- **THEN** its coverage test fails and names the missing entry
- **AND** ordinary catalogue generation does not change configuration or session files

### Requirement: Accepted pattern clock feedback

Every screen SHALL identify accepted A1 playback and its loop-relative bar and beat beside the existing transport feedback. It SHALL use one coherent current-project audio snapshot for clock position, pattern presence and length. Transport position SHALL remain distinct when it exceeds the loop length. Pending replacement SHALL NOT show a false accepted length. Without a pattern, no A1 label SHALL appear.

#### Scenario: Pattern title follows the accepted loop across screens
- **WHEN** A1 repeats while the owner switches screens, tempo changes or a replacement waits for acceptance
- **THEN** the title follows accepted loop and transport positions without estimating time in the UI
- **AND** snapshots from an old project cannot show its pattern or loop length

### Requirement: Pattern feedback preserves layout and safety

Pattern feedback SHALL extend the existing transport segment. It SHALL NOT create a fourth badge or move rows. At 80x26 and 120x40, screen identity, clock, questions, active pad mode, and save or audio warnings SHALL keep their existing priority. Compact pattern identity SHALL use `A1`. The idle PLAY slot SHALL be blank inside its reserved ten cells. Active PLAY and LISTEN SHALL keep their slots. The offline catalogue SHALL cover active, stopped, empty, and pending pattern states.

#### Scenario: Pattern titles retain safety and actual playback slots
- **WHEN** pattern feedback competes with long names, ASK, EDIT, placement, recording, or save and audio warnings at either supported size
- **THEN** the existing priority rules keep required feedback readable inside its bounds
- **AND** PLAY and LISTEN retain ten-cell slots, with blank text in idle PLAY, and shared rows stay fixed

### Requirement: Visible Pitch Gate state

The pad panel, popup, and F1 SHALL show the saved Pitch Gate state and its A1-only scope. When Pitch Gate is On but cannot act, they SHALL give the source or pitch reason in text. The panel SHALL use a dedicated Pitch Gate detail row inside its current bounds. At 80 columns, this row MAY say `PG on: needs slice` for a source restriction. The popup and F1 SHALL keep the full `PG on: needs linked slice` text. The compact mode-row summary SHALL appear only when pad pitch differs from zero.

#### Scenario: Pitch Gate summary stays quiet at zero pitch
- **WHEN** the selected pad has zero pitch and the owner toggles Pitch Gate with keyboard or raw MIDI
- **THEN** the compact mode row has no Pitch Gate summary
- **AND** the panel, popup, and F1 still show the saved state and the pitch or source reason

#### Scenario: Pitch Gate reports source and pitch restrictions
- **WHEN** Pitch Gate is On for an empty pad, a whole file, a detached piece, or a linked slice at zero or negative pitch
- **THEN** feedback keeps the saved On value and identifies the source or pitch restriction in text
- **AND** a source or pitch change refreshes the explanation without automatically changing the saved switch

#### Scenario: Pitch Gate scope stays explicit during manual play
- **WHEN** an eligible pad has Pitch Gate On without A1, with stopped transport, or during mixed manual and A1 playback
- **THEN** the panel and F1 identify the A1-only setting and the visible help states that manual hits stay unchanged
- **AND** a manual hit or running transport cannot turn that setting into a claim that the current sound has a cut

### Requirement: Pitch Gate help follows its source

The Pads help row SHALL explain Pitch Gate only for a linked slice with Pitch Gate On. It SHALL state that manual hits stay unchanged.

#### Scenario: Pitch Gate help row appears only where it applies
- **WHEN** the owner selects a whole file or linked slice with Pitch Gate Off
- **AND** the owner selects a linked slice with Pitch Gate On at zero or positive pitch
- **THEN** the help row explains Pitch Gate only for the linked slice with Pitch Gate On
- **AND** the panel shows the Pitch Gate label and F1 gives the reason for every pad

### Requirement: Pitch Gate feedback keeps the screen frame

Pitch Gate feedback SHALL keep edit pages, controls, safety priority, and input routes. It SHALL NOT claim a cut from a saved switch, running transport, or manual hit. It SHALL NOT add a top badge, move a shared row, or add a pad mode.

#### Scenario: Pitch Gate feedback preserves parameter pages
- **WHEN** keyboard or raw MIDI toggles Pitch Gate with edit open or closed, hidden or shown pads, and eligible or ineligible sources
- **THEN** the panel, popup, and F1 show the saved state, A1-only scope, applicable controls, and any source or pitch restriction
- **AND** every existing page, knob target, safety indicator, and input route stays available

#### Scenario: Pitch Gate explanations fit the existing frame
- **WHEN** Pitch Gate states appear at 80x26 and 120x40 with hidden or shown pads, edit open or closed, and safety warnings
- **THEN** the panel and F1 explain the state within their existing bounds
- **AND** the view adds no top badge and preserves the fixed rows, safety priority, and access to existing controls

### Requirement: Sequenced pad feedback uses actual voices

Current-project sequenced voices SHALL count toward PLAY and pad hit feedback under existing actual-voice rules. Silent, dropped, queued and old-project events SHALL NOT count. Sequenced events SHALL NOT change selection, marks, held-input state, bank or keyboard/controller identity. Preview and effect tails alone SHALL retain their existing exclusions.

#### Scenario: Pattern voices light PLAY without pretending to be owner input
- **WHEN** real callbacks play and end A1 notes with grid hidden or shown and edit open or closed
- **THEN** PLAY follows current pad voices and applicable pad flashes follow actual starts
- **AND** selection, marks, bank, held inputs and KB/controller identity stay unchanged

### Requirement: Accepted pattern recording indicators

Every current screen SHALL show accepted count-in, `REC A1`, erasure or Finishing state without confusing it with microphone or output capture. Pending requests SHALL NOT claim an accepted phase. Phase, loop position and target SHALL come from one coherent current-project audio snapshot. Stale feedback SHALL NOT restore another project's recording label.

#### Scenario: Recording indicators follow accepted audio state
- **WHEN** a recording command waits, count-in advances, recording starts, erasure toggles and the pass finishes
- **THEN** each screen shows the matching accepted phase and A1 target without premature REC feedback
- **AND** stale or mixed-project feedback cannot change those shown indicators

### Requirement: Count in and loop position are visible

Count-in SHALL show `COUNT` and descending digits 4, 3, 2, 1 with each accepted beat. A1 recording SHALL show current bar, beat and loop length. Quantize grid and strength SHALL remain available without opening Settings. Feedback SHALL advance without owner input. On the Pattern screen, the header line SHALL show `COUNT n` during count-in and `● REC` with bar.beat during recording, and the setup line SHALL show the grid and strength.

#### Scenario: Count in becomes recording at tick zero
- **WHEN** stopped recording proceeds through four beats at either supported terminal size
- **THEN** visible count digits follow the audio beats and change to the recording mark at the accepted pattern start
- **AND** position, length, grid and strength remain readable

### Requirement: Pattern work keeps the shared frame

Pattern feedback SHALL keep the fixed title, status, strip, grid and three-row help positions. The setup line SHALL show bars, quantize and strength with the focused field and its edit restriction. Count digits SHALL use available content space without covering questions or text input. Safety indicators SHALL retain their existing width priority.

#### Scenario: Pattern controls fit without moving the pads
- **WHEN** the setup focus opens and closes from each current screen at 80×26 and 120×40
- **THEN** the Pattern screen shows the focused field, current values and the clear field
- **AND** the title, save failures and audio warnings retain their fixed frame

### Requirement: Erasure has a distinct visible pad role

Erasure SHALL show `ERASE` with the A1 recording state. Its held targets SHALL have a distinct erase marker, not PLAY or ordinary held-note styling. The view SHALL identify the target bank and pad even with a hidden grid. Leaving erasure SHALL clear its target markers without a sounding-pad flash. No-release fallback SHALL name its one-loop target duration.

#### Scenario: Erasure remains distinct from sounding pads
- **WHEN** erasure targets pads across a bank change with the grid shown or hidden
- **THEN** ERASE and actual target identities remain visible without implying a manual sounding hit
- **AND** leaving erasure clears those marks and shows the return to ordinary recording

### Requirement: Recording catalogue covers supported states

The offline screen catalogue SHALL cover CountIn, Recording, Erase, Finishing and PatternControls on every applicable registered screen at both supported sizes. It SHALL include busy, blocked and safety-warning combinations. Missing entries SHALL fail the existing coverage check. Generation SHALL NOT open devices or edit projects.

#### Scenario: Catalogue includes recording states and safety combinations
- **WHEN** the offline catalogue generates after 97 implementation
- **THEN** both supported sizes contain every applicable recording phase and controls state
- **AND** the matrix detects missing entries and keeps save or audio warnings visible in crowded fixtures

### Requirement: Pads pattern event strip

F2 Rhythm SHALL show a header, an all-pads row, and the selected pad's row. A strip of four or more rows SHALL keep an output wave row. Extra rows SHALL show other pads with hits in the open bank. The frame and safety status SHALL keep their positions. For an absent pattern the strip SHALL show the hint `F5 pattern`.

#### Scenario: Pattern strip fits the shared frame

- **WHEN** F2 shows Rhythm with absent, empty, or populated A1 at 80x26 and 120x40
- **THEN** its event rows fit, and the outer frame and warnings stay visible
- **AND** Chop and Files draw no event rows

#### Scenario: Rhythm shows other pad rows when space permits

- **WHEN** several pads in the open bank have A1 hits and the Rhythm view has spare rows
- **THEN** the extra rows name their pads and follow the same moving playback marker

### Requirement: Pattern strip identifies time and event density

A word header SHALL name A1, the bar and beat, the loop length, the open bank, the view division as `view`, and the next-hit quantize and strength as `quantize`. The pad row label SHALL be `pad` with the pad key, without the file name. The all row SHALL mark cells with an onset of any pad of the bank. Empty, aligned, off-grid and multiple-event cells SHALL look different, with dim empty cells. Same-tick rows SHALL stay visibly multiple. Drawing SHALL NOT change raw rows or settings.

#### Scenario: Pattern strip distinguishes subdivisions and event density
- **WHEN** straight and triplet pages contain aligned hits, between-line hits, collisions, empty cells and hits of other pads in the bank
- **THEN** their forms, beat backgrounds, bar lines, header words and the all-pads row identify the corresponding data
- **AND** drawing changes no raw row, velocity, duration or setting

#### Scenario: Strip header names view and quantize apart
- **WHEN** the view is 1/16, the quantize is 1/4 at 100 %, and the owner selects pad Q of bank 4 with a long file name
- **THEN** the header shows `view 1/16 · quantize 1/4 100 % · bank 4`, and the pad row label is `pad Q`
- **AND** the file name does not show in the strip

### Requirement: Pattern strip groups beats symmetrically

Each beat SHALL start with one space. Each cell SHALL take its glyph and one space, so every glyph has a space on both sides. Alternate beats SHALL have a darker background. A vertical line SHALL separate bars, and no line SHALL separate beats. Beat groups SHALL follow the straight or triplet division. The playback plate SHALL cover a glyph and its two neighbor spaces.

#### Scenario: Pattern strip centers glyphs in beat groups
- **WHEN** straight and triplet pages show one or more bars with the playback plate on an onset and on an empty cell
- **THEN** every glyph has one space on each side, alternate beats have a darker background and only bar lines separate groups
- **AND** the plate covers exactly three columns centered on the current glyph

### Requirement: Bank row shows where A1 plays

The bank row SHALL underline the number of each bank that has a visible A1 onset. During playback, each closed bank's pad map SHALL light, in white, the pads with an A1 onset in the current 1/16 playback step. The open bank SHALL keep its current flashes. The row SHALL NOT change the open bank. A missing or stale audio position SHALL light no pattern pad.

#### Scenario: Bank row shows pattern banks and their hits
- **WHEN** A1 has onsets on banks 1 and 3, bank 1 is open, and transport stops, then plays
- **THEN** the row underlines numbers 1 and 3, and during playback bank 3 lights the pads with an onset in the current step
- **AND** the open bank does not change, and a missing or stale position lights no pattern pad

### Requirement: Pattern playback plate follows the audio position

The playback plate SHALL use coherent current-project audio position, never a UI timer. It SHALL be a centered three-column light plate in both event rows, without an arrow, frame or extra row. The page SHALL follow the plate. A missing or stale snapshot, or one from an old project, SHALL show no plate and no motion.

#### Scenario: Pattern playback plate follows the audio position
- **WHEN** playback crosses cells and pages, and then the project epoch changes or the loop length no longer matches
- **THEN** the plate marks the cell of the audio position and its page
- **AND** a stale or mismatched position shows no plate

### Requirement: Pattern strip yields to overlays and keeps safety visible

Pad-parameter curves and audio recording SHALL keep their use of the strip, and the event rows SHALL NOT draw then. The splash SHALL use only the wave rows above the event rows. A strip without wave rows SHALL show the event rows and no splash. Save, audio and xrun warnings SHALL stay visible with the event rows at both supported sizes. F2 SHALL keep terminal-cell drawing. Only Chop collects kitty images.

#### Scenario: Pattern strip yields to overlays and keeps safety visible
- **WHEN** F2 shows A1 with a pad-parameter curve, audio recording, or save and audio warnings
- **THEN** curves and the recording wave take the strip without event rows
- **AND** warnings stay visible next to the event rows at 80x26 and 120x40

#### Scenario: The splash leaves the event rows visible
- **WHEN** the program starts with and without A1 at 80x26 and 120x40
- **THEN** the event rows or the recording instruction show at both sizes
- **AND** the splash shows in the wave rows at 120x40, and a three-row strip at 80x26 shows no splash

### Requirement: Pattern view catalogue states

The offline catalogue SHALL cover the pattern view at both supported sizes. It SHALL include straight and triplet views, off-grid and multiple events, the hidden-grid preference and safety warnings. Missing required entries SHALL fail coverage. Generation SHALL NOT open audio or MIDI devices or edit projects.

#### Scenario: Catalogue covers the pattern view
- **WHEN** the offline catalogue generates
- **THEN** both sizes contain the required pattern-view entries and a missing entry fails coverage
- **AND** generation leaves projects and device access untouched

### Requirement: Strip header explains multiple hits

When a visible cell of the selected pad holds two or more hits, the strip header SHALL end with `2-9 = hits in a cell, one plays`. Without such a cell, the header SHALL NOT show it. When the width is too small, the legend SHALL be cut before the bank.

#### Scenario: Strip header explains multiple hits
- **WHEN** the visible page of the selected pad has a cell with two hits, and then has none
- **THEN** the header ends with the legend only while such a cell is visible
- **AND** the bank stays visible at 80 columns

### Requirement: Whole-pad erasure shows hit counts

In whole-pad erasure, the Pads title SHALL show `ERASE`. Each pad of the open bank with A1 rows SHALL show `N hits` on its mode line. N SHALL count every raw row that a press erases, hidden rows included. A pad without rows SHALL show an empty mode line. After an erasure, the count SHALL go away at the next redraw. Leaving erasure SHALL restore the usual mode lines. The counts SHALL fit 80x26 and 120x40.

#### Scenario: Erasure shows what a press erases
- **WHEN** whole-pad erasure is on with 4 hits on pad Q, 2 hits on pad W and none on pad E, at 80x26 and 120x40
- **THEN** the title shows `ERASE`, pad Q shows `4 hits`, pad W shows `2 hits`, and pad E shows no count
- **AND** after a press on pad Q its count goes away, and leaving erasure restores the mode lines

### Requirement: Pattern controls show restrictions in place

The edit restriction of the selected setup field SHALL show dim on the detail line. A refused edit SHALL show the restriction in the warning color.

#### Scenario: Pattern controls show restrictions in place
- **WHEN** the owner selects strength on the setup line, then tries to change bars during Recording
- **THEN** `step 10` shows dim on the detail line, and the bars refusal shows in the warning color

### Requirement: The Chop slice line keeps each value whole

The Chop slice line SHALL wrap only between its ` · ` parts. A number SHALL stay on one row with its unit. A part wider than the column SHALL wrap by words. While the slice edit is open, the edit frame SHALL take the place of the slice line. "The slice edit uses the pad edit frame" sets that frame.

#### Scenario: The Chop slice line keeps each value whole
- **WHEN** Chop shows the slice line at 80x26 and 120x40 with the slice edit closed
- **THEN** each of `start`, `length` and `cursor` stays on one row with its number and unit
- **AND** no text of the line goes away

### Requirement: Pattern labels and hints stay whole

The pattern strip SHALL show the pad row label `pad` with its key whole at 80x26 and 120x40. With the setup focus on, the hint of the selected field SHALL show whole on the detail line. If Enter is bound, the short help SHALL name close on a value field and clear on the clear field.

#### Scenario: Pattern labels and hints stay whole
- **WHEN** the owner selects pad Q with hits, moves the focus to the setup line and selects quantize, strength and clear at 80x26 and 120x40
- **THEN** the strip shows `pad Q`, and `next hits`, `next hits, step 10` and `Enter` show whole
- **AND** the short help names close on value fields and clear on the clear field

### Requirement: A1 overview fits bank sections at supported sizes

F5 SHALL open the Pattern screen with the title `F5 PATTERN`. It SHALL take the place of the pad grid and the pad inspector. It SHALL show the loop map near the header, above the beat numbers and pad rows. Below them it SHALL show the velocity lane, the detail line and the setup line. At 80x26 and 120x40, the safety warning, status and help SHALL stay visible. When the rows do not fit, the list SHALL keep the selected pad row visible and show the count of hidden rows.

#### Scenario: Overview keeps 16 rows and safety text visible
- **WHEN** the Pattern screen shows long pad and project names, a safety warning and many used rows at both terminal sizes
- **THEN** the header, the selected pad row, the lane, the detail and setup lines, the warning, status and help stay within the screen
- **AND** names clip without breaking a wide grapheme or changing the pad order

#### Scenario: Overview uses wide terminal space for names and steps
- **WHEN** the Pattern screen opens on a 120x40 terminal with a one-bar pattern at 1/16
- **THEN** the step cells are wider than three terminal cells and extend across the width that the row labels leave
- **AND** the selected full pad name appears in the detail line when its row label clips

#### Scenario: Overview pages align to musical beats
- **WHEN** the owner selects each straight and triplet division on one, two and long loops at both terminal sizes
- **THEN** each page starts on a whole beat and shows one bar, half a bar or one beat as its width allows
- **AND** no page divides a beat or invents a cell beyond the loop

### Requirement: A1 overview uses current audio position

The Pattern screen SHALL use one coherent current-project audio snapshot for its playback position and accepted loop length. A plate SHALL mark the current time column across the shown pad rows. The plate SHALL differ from hit marks by shape and background, not color alone. A missing or old-project snapshot SHALL show no moving plate. A running pattern SHALL show the page with its playhead. A stopped pattern SHALL show the first page.

#### Scenario: Overview playhead follows audio without false motion
- **WHEN** playback crosses a page boundary, then audio feedback becomes missing or stale
- **THEN** the current page and plate follow only valid audio feedback and no UI timer advances them
- **AND** missing or old-project feedback removes the plate without showing an old position

### Requirement: A1 overview shows absent and empty states

An absent or empty pattern SHALL show two lines in the grid area. The first line SHALL name the effective record control, for example `Ctrl+R records what you play`. For an empty pattern, the second line SHALL name the effective step edit control. For an absent pattern, it SHALL name the effective setup control. Viewing either state SHALL NOT create a dirty mark or an Undo entry.

#### Scenario: Overview distinguishes absent and empty A1

- **WHEN** the owner opens the Pattern screen without a pattern and then with an existing empty pattern
- **THEN** both show the effective record control
- **AND** the empty pattern names the step edit control and the absent pattern names the setup control
- **AND** viewing either state does not create an edit, a dirty mark, or an Undo entry

### Requirement: Catalogue includes the A1 overview

The offline screen catalogue SHALL include the Pattern screen at 80x26 and 120x40. It SHALL cover absent, empty, straight, triplet, off-grid, multiple-event, velocity, hidden-hit and safety-warning states. It SHALL also cover the Step Edit states. Generation SHALL NOT open audio or MIDI devices or change projects.

#### Scenario: Catalogue covers the overview without devices
- **WHEN** the offline catalogue runs with the Pattern screen registered
- **THEN** both sizes include its required states and a missing entry fails coverage
- **AND** generation leaves projects and device access untouched

### Requirement: A1 correction shows independent edit and play positions

The Pattern screen SHALL show a `STEP EDIT` badge in its header line and a distinct edit cursor. The cursor SHALL not follow playback. The audio plate SHALL use a coherent current-project snapshot and never a UI timer. Both markers SHALL differ by shape and background, not only color. The selected pad row SHALL remain visible.

#### Scenario: Edit cursor does not follow playback
- **WHEN** playback crosses the selected cell, page and loop seam during correction
- **THEN** the edit cursor stays on its page and the play position stays separately identified
- **AND** missing or old-project audio feedback shows no false moving plate

### Requirement: A1 correction fits the selected bank and event detail

With the grid visible at 80x26 and 120x40, Step Edit SHALL keep the used rows and the selected pad row of the Pattern screen. The header, status, safety notice and help SHALL stay visible. The detail line SHALL show the selected event index and count, or an empty-cell message. A long sample name SHALL use the same width rule as the Pattern screen view.

#### Scenario: Edit screen keeps names, targets and safety visible
- **WHEN** the owner selects a long-name pad, an empty cell and a multiple-event cell while a safety warning is present
- **THEN** both terminal sizes show the selected pad, cell and event count without clipping the warning
- **AND** the edit cursor, playback plate and hit marks remain distinct without color

### Requirement: Catalogue includes A1 correction states

The offline screen catalogue SHALL cover correction on the Pattern screen at 80x26 and 120x40. It SHALL include empty, straight, triplet, off-grid, multiple-event, independent-cursor and safety states. Generation SHALL not open audio or MIDI devices or edit a project.

#### Scenario: Catalogue covers correction without devices
- **WHEN** the offline catalogue runs with correction states registered
- **THEN** both sizes contain the required states and a missing entry fails coverage
- **AND** generation leaves projects and device access unchanged

### Requirement: Clipping feedback names its event time

The master meter SHALL reserve its existing clip row. It SHALL show no clip text before a clipped output block. When the clip latch is on, it SHALL show `CLIP +HH:MM:SS` with the elapsed time of the latest clipped block since program start. Another clipped block SHALL update the time. The existing clean-hit rule SHALL clear the latch and hide the text. A restart SHALL reset the elapsed time. This UI feedback SHALL NOT add audio-callback work.

#### Scenario: Clip feedback appears only for a real clipped block
- **WHEN** the UI receives silence, a clean hit, and then a clipped output block
- **THEN** the clip row is blank until the clipped block and then shows its session-relative time
- **AND** a later clipped block updates the time without moving the meter rows

#### Scenario: A clean hit hides clip feedback
- **WHEN** a clipped block latches the light and a later pad hit produces clean output
- **THEN** the clip row becomes blank under the existing clean-hit rule
- **AND** a restart starts with a blank row and a new elapsed-time origin

### Requirement: Visible words use one glossary

Revised labels SHALL use the glossary terms `transport`, `pattern`, `pad`, `slice`, `sample`, `bank`, `send`, `FX 1`, and `FX 2`. The Pattern screen, the Pads strip and the screens view SHALL name the pattern `pattern`, not `A1`. Existing `CLOCK`, `PG` and `scope pad N` labels SHALL keep their text until later changes. Revised labels SHALL NOT rename action IDs, saved MIDI groups, source IDs, or project fields. Text SHALL keep its safety priority at both supported sizes.

#### Scenario: Screen words name the same concepts
- **WHEN** the owner opens Pads, Pattern, Chop, Files, FX, Settings, F1, and MIDI learn at both supported sizes
- **THEN** revised labels use the glossary terms for the same concepts
- **AND** required safety text stays readable
- **AND** learned actions and saved groups keep their existing IDs

### Requirement: Controller map names pattern

The six-cell controller map SHALL use `ptrn` for the pattern screen action. MIDI learn SHALL show the full `pattern` label for that action.

#### Scenario: Controller map names pattern in six cells
- **WHEN** the owner views a controller with the pattern screen action
- **THEN** the controller map says `ptrn` within six cells and MIDI learn says `pattern`
- **AND** the saved action ID remains `screen.pattern`

### Requirement: Long labels end at a word boundary

A label that does not fit its terminal-cell field SHALL remove complete trailing words before `…` when one complete word fits. If its first word is wider than the field, it SHALL clip between graphemes. It SHALL NOT split a wide grapheme, key cap, numeric value, unit, or required safety word. The field SHALL remain within its current bounds.

#### Scenario: Long names stay readable at both sizes
- **WHEN** pad, sample, project, and folder names contain spaces and wide graphemes at 80x26 and 120x40
- **THEN** each clipped label ends at a word boundary when possible and stays within its field
- **AND** an overwide first word clips between complete graphemes without hiding a safety message

### Requirement: SMC-PAD controller view follows the physical surface

The F1 controller view SHALL show the first hardware pad bank in the same top-to-bottom order as the screen pads. It SHALL show the second hardware pad bank as panel cells in the same physical rows. It SHALL show both sets of eight encoders and the five buttons in their physical groups. The view SHALL name each available current role and dim a control without a role. It SHALL not show SHIFT, PAD BANK or KNOB BANK as host commands.

#### Scenario: Controller view matches both pad banks
- **WHEN** the owner opens the SMC-PAD controller view and switches the local PAD BANK
- **THEN** the view identifies notes 48 through 51 as the top row and notes 36 through 39 as the bottom row of the first bank
- **AND** the second bank has the same physical row order and shows the current panel cell labels

#### Scenario: Encoder roles follow the current screen
- **WHEN** the owner views Pads, Files and Chop with the SMC-PAD selected
- **THEN** both encoder sets name the available roles for that screen
- **AND** unavailable roles are dim, while the controller status shows when encoder setup is incomplete

### Requirement: Panel replaces the pad grid without moving the frame

Outside narrow Pattern, the panel SHALL use the pad-grid area and keep the title, strip, bank row, side column, help and status in place. Target views SHALL show 12 target pads and the control row. Work modes SHALL show four compact bank rows and a PAD BANK caption above the cells. Both layouts SHALL fit at 80x26 and 120x40 with graphics on or off. Questions and text entry SHALL keep priority.

#### Scenario: Panel grid fits both supported sizes
- **WHEN** the panel shows its main and context pages at 80 by 26 and 120 by 40
- **THEN** all 16 cells, page title, fixed bottom row and safety indicators fit inside their existing areas
- **AND** pad-wave images cover no cell and leaving the panel restores the current wave

### Requirement: Panel state and unavailable cells stay visible

The header SHALL show all page names in order, with the current name in square brackets. At 80x26 and 120x40, it SHALL show the active state and available directions. A target header SHALL name the operation and the playing-layer route for pads 1 to 4. A work mode SHALL show its white On cell, grey unavailable cells and specific exit. Disconnect SHALL hide the panel. Reveal SHALL run no cell. Redo SHALL stay dim until available.

#### Scenario: Panel feedback follows the active connection and page
- **WHEN** the player reveals the panel, changes its page and disconnects the SMC-PAD
- **THEN** the header and labels follow the current connection and page, then disappear on disconnect
- **AND** Redo stays dim until available and the first reveal runs no cell

#### Scenario: The header names the view and its neighbors
- **WHEN** the panel shows a work page at either supported terminal size
- **THEN** the header shows the full page list, including pages beyond the immediate neighbors
- **AND** the current name has square brackets and the grid keeps all four action rows and any work-mode pad summary

### Requirement: Panel cells show what they can do

Ordinary actions and the control row SHALL use neutral colors. Screens SHALL keep its magenta accent. A destructive action SHALL use orange. An unavailable action SHALL be grey. An empty cell SHALL have no label. Values and words SHALL identify the current state without color. Read-only cells SHALL show their fixed values in dim.

#### Scenario: Grey, orange and empty cells look different
- **WHEN** the panel shows Pads with an empty selection and Chop with cuts at either supported size
- **THEN** unavailable actions are grey, destructive actions are orange and ordinary actions use neutral colors
- **AND** empty cells have no label

### Requirement: Panel catalogue includes its states

The offline catalogue SHALL cover normal pages, one-hit targets, manual plans, work modes, questions, grey cells and disconnect at both sizes. Where images meet the panel, it SHALL cover graphics enabled and disabled. Required coverage SHALL fail for a missing entry. Generation SHALL open no audio or MIDI device and change no project.

#### Scenario: Catalogue covers panel pages and safety
- **WHEN** `task screens` generates the catalogue
- **THEN** both sizes include the panel pages, question priority and safety states
- **AND** a missing required entry fails coverage without device access

### Requirement: The SMC-PAD knob strip shows both banks and the current list

At 80x26 and 120x40, the strip SHALL show bank 1 as 7–8, 5–6, 3–4 and 1–2, and bank 2 master. When Rhythm needs a third row, pairs 3–4 and 1–2 SHALL share a row. It SHALL name the page and dim unavailable roles. Help SHALL show the roles of LEFT, RIGHT, PAD BANK, PLAY and STOP. The mark SHALL show the last knob and its bank until disconnect. The value pop-up SHALL name the knob, value, target and amount. F1 Controller SHALL show the same roles.

#### Scenario: The strip identifies page, list and roles at both sizes
- **WHEN** the owner views each supported size with the SMC-PAD connected
- **THEN** bank 1 fits in physical order and the bank 2 master line shows
- **AND** the page, list, button roles and unavailable roles are visible

#### Scenario: Last knob input marks its bank
- **WHEN** valid knob movement arrives from bank 1 and then bank 2
- **THEN** the mark changes to the bank that sent the last turn
- **AND** a neutral value or an absent action changes no control value
- **AND** a disconnect clears the mark and stale input cannot set it again

#### Scenario: The strip shows the turned knob and its value
- **WHEN** the owner turns bank 1 knob 7 in pad edit on TONE at either supported size
- **THEN** the strip marks knob 7 of bank 1
- **AND** the help row shows knob 7, volume, the pad and the new value until the pop-up ends

### Requirement: SMC-PAD Help explains the current knob operations

Help from the SMC-PAD panel SHALL open F1 Controller for that device.
The diagram SHALL label the active roles. The selected knob SHALL show its bank,
physical number and full operation. On Chop, the footer SHALL distinguish the
slice pair from the region pair when both pairs use the shipped roles.

#### Scenario: Chop help identifies the slice and region knobs
- **WHEN** the owner opens controller Help on Chop and selects the two bound pairs
- **THEN** the detail names each physical knob and which bound it changes
- **AND** both supported sizes show the difference between slice and region

### Requirement: A panel cell hit lights the cell

A pad hit on a visible panel cell SHALL light that cell for 120 ms, the time of a pad hit flash.
An active cell SHALL light in its own color. A grey cell SHALL light grey, run no action and show a notice that says why. An empty cell SHALL light grey and run no action.
A hit that the panel does not take SHALL light no cell.

#### Scenario: A cell hit lights the cell
- **WHEN** the owner hits an active cell and then a grey cell on the visible panel
- **THEN** each hit lights its own cell for 120 ms, the active one in its color and the grey one grey
- **AND** the grey cell runs no action and a notice says why

### Requirement: Pads use the device numbers with an SMC-PAD connection

While an SMC-PAD Master port has a connection, each pad frame SHALL show the device number of its position. Pad 1 is bottom left and pad 16 is top right. The keyboard key SHALL show in the frame corner. The side panel, messages and questions SHALL name pads by the same number with the bank. Without an SMC-PAD connection, the grid SHALL show the keyboard keys as now. Saved files and pad indexes SHALL stay unchanged.

#### Scenario: The printed pad 1 reads as pad 1
- **WHEN** an SMC-PAD has a connection and the owner hits the device pad printed 1
- **THEN** the bottom-left frame shows 1 with the key Z in its corner
- **AND** the side panel names pad 1 of the current bank

#### Scenario: Keyboard numbers return without an SMC-PAD
- **WHEN** the SMC-PAD disconnects
- **THEN** the grid shows the keyboard keys again and the selected pad stays the same

### Requirement: Page rows name the knob that turns them

A row can belong to a pad edit page, the FX screen or a picker. If an SMC-PAD knob turns the row, the row SHALL show that knob number. The row and the knob strip SHALL use the same parameter name. A row without a knob SHALL show no number.

#### Scenario: Pad edit rows show knobs 7, 5 and 3
- **WHEN** the owner opens pad edit TONE with an SMC-PAD connection
- **THEN** the rows read 7 volume, 5 pitch and 3 mute, and the knob strip uses the same three words

#### Scenario: FX rows show their knobs
- **WHEN** the owner opens the FX screen with an SMC-PAD connection
- **THEN** each slot row shows the knob that turns it, and no row shows a number of another knob

### Requirement: A mode line shows the next step

A mode line SHALL show above the hints during a mode, an item in hand or an operation. It SHALL have four parts in this order: the mode, the item in hand or the target, the next step and the exit control. The line SHALL stay after the owner releases PAD BANK. It SHALL use the words of the last input device. A device pad SHALL be spelled `P<n>`. While the panel is hidden, the line SHALL start the cells with `PAD BANK:`. It SHALL NOT hide notices. Without an active mode the line SHALL be empty.

#### Scenario: The mode line shows an item in hand
- **WHEN** the owner takes a file with the SMC-PAD and releases PAD BANK
- **THEN** the mode line names the file, says to hit a pad and names PAD BANK and P1 as cancel

#### Scenario: The mode line shows a running recording
- **WHEN** an output recording runs
- **THEN** the mode line shows the recording time and the control that stops it

#### Scenario: The mode line shows the next Assign slice
- **WHEN** a placement by hand with two of nine slices on pads is open
- **THEN** the mode line names slice 3 as the next slice and the exit control `place off`
- **AND** an in-order plan names the apply control and the cancel control

### Requirement: The LEFT and RIGHT hint names what the arrows do

With the panel shown, the LEFT and RIGHT hint SHALL name the panel views. With the panel hidden, the hint SHALL name what LEFT and RIGHT do on the screen, for example pad edit pages or slice pages.

#### Scenario: Chop names slice pages before an assign
- **WHEN** Chop has 20 slices and no assigned pad, and the panel is hidden
- **THEN** the LEFT and RIGHT hint names the slice page, not the bank

### Requirement: Chop notices keep the wave fields readable

A notice on Chop SHALL use the notice row. It SHALL NOT cover the slice time, length, cursor or threshold fields.

#### Scenario: A hits notice leaves the fields readable
- **WHEN** the owner runs hits on Chop at 80×26 and at 120×40
- **THEN** the notice shows in the notice row and the threshold and time fields read in full

### Requirement: The mode line fits at 80 by 26

At 80×26, the mode line SHALL keep its exit control visible in full. The middle parts SHALL give way first. A line with apply and cancel SHALL keep both. Hint columns SHALL give way to the mode line.

#### Scenario: Assign keeps apply and cancel at 80 by 26
- **WHEN** the owner opens Assign and hits a pad at 80×26
- **THEN** the mode line names the apply and the cancel control in full, or `place off` in full by hand

#### Scenario: Pad edit keeps its close control at 80 by 26
- **WHEN** the owner opens pad edit with the SMC-PAD on each of its five pages at 80×26
- **THEN** the mode line ends with «P1 close» in full

### Requirement: Chop knob labels name the trim and the hit level

On Chop, the knob strip SHALL name the trim knobs `trim<` and `trim>` and the threshold knob `hits`. The line of the last turned knob SHALL name them «trim start», «trim end» and «hit level».

#### Scenario: The trim knob names its edge
- **WHEN** the owner turns knob 5 on Chop
- **THEN** the knob strip says `trim<` and the line of the last knob says «trim start»

### Requirement: Modes show their state where they start

Each active mode SHALL have a mode line on the screen where it starts. The slice edit SHALL show `EDIT slice N · BOUNDS` and its close control. The copy line SHALL name the source sound, bank and pad. After the first SMC-PAD tap, the line SHALL say «TAP · 1 hit · tap again». With PAD BANK set to Off and no mode, the line SHALL say «PAD BANK: hit to show commands».

#### Scenario: The slice edit shows its close control
- **WHEN** the owner opens the slice edit with the SMC-PAD and the panel is hidden
- **THEN** the mode line says `EDIT slice 1 · BOUNDS` and ends with «PAD BANK + 1 close»

#### Scenario: The copy line keeps its source after a bank change
- **WHEN** the owner copies pad 1 of bank 1 and moves to bank 2
- **THEN** the mode line names the source sound and B1/P1

#### Scenario: Tap tempo confirms the first tap
- **WHEN** the owner taps tempo once on A1 from the SMC-PAD
- **THEN** the mode line says «TAP · 1 hit · tap again»

### Requirement: A1 modes show their state on A1

The Pattern screen SHALL show `COUNT N` during the count-in and `REC A1` with its stop control during the recording. The step edit SHALL name the step, that a pad hit adds or removes a hit, and its close control. With the SMC-PAD, the setup focus SHALL name the knobs of its values and its close control.

#### Scenario: A1 shows the count-in and the recording
- **WHEN** the owner presses RECORD on the Pattern screen
- **THEN** the Pattern screen shows `COUNT 4` and then `REC A1` with the stop control

#### Scenario: Step edit names its next step and close control
- **WHEN** the owner opens the step edit on the Pattern screen with the SMC-PAD
- **THEN** the mode line names the step, says that a pad hit adds or removes a hit and ends with «PAD BANK + 1 close»
- **AND** the line names «P16 next hit» when the cell holds more than one hit

#### Scenario: A1 setup names its knobs
- **WHEN** the setup focus is on and the last input is from the SMC-PAD
- **THEN** the mode line names knob 3 bars, knob 4 tempo, knob 6 quantize, knob 7 strength and «PAD BANK + 1 close»

### Requirement: Sound strip shows pad sample regions

F2 Sound SHALL show the full focus sample wave and the ranges of pads that use it. It SHALL highlight each sounding region and show its playback position. It SHALL group voices by loaded sample and keep all new playback position marks in the strip. It SHALL use the current project and loaded sample identities.

#### Scenario: Sound strip groups multiple slices of one sample

- **WHEN** two pads with different regions of the same sample sound in the current project
- **THEN** the Sound strip shows one full wave with both ranges highlighted and both playback lines

#### Scenario: Sound strip rejects replaced samples and old projects

- **WHEN** a pad sample changes or the app opens a new project during playback
- **THEN** a voice from the replaced pad sample or old project does not mark the loaded wave

### Requirement: Sound strip fits other sounding samples

Sound SHALL show other sounding samples in order of their newest voice. Each named row SHALL show its wave and positions. The strip SHALL show up to one other sample at 80x26 and two at 120x40. A count and pad labels SHALL identify the remaining sounding samples. The pad labels SHALL use the current input labels and name another bank when necessary.

#### Scenario: Sound strip names hidden sounding pads

- **WHEN** four distinct samples sound at 80x26 and 120x40
- **THEN** one and two other samples get named rows respectively
- **AND** the count and pad labels identify the remaining samples and pads

### Requirement: Sound strip focus follows or pins

Sound SHALL follow the newest sounding pad after a 150 ms view hold. A pin SHALL select and retain the loaded sample of the selected pad. It SHALL clear on a second pin action or when its sample is gone. In silence the strip SHALL keep the last available wave and show `silent`.

#### Scenario: Sound strip keeps the last wave in silence

- **WHEN** the last sounding pad voice ends
- **THEN** its sample wave stays visible and the strip shows `silent`

#### Scenario: Sound strip holds focus and pins the selected sample

- **WHEN** another sample sounds within the hold period or while a pin is active
- **THEN** the focus stays until the hold ends or the owner clears the pin

### Requirement: Sound strip position follows the callback

Sound SHALL use positions from completed audio blocks. A restart SHALL replace the position of the new voice with its own start and progress. The envelope level SHALL set the region brightness. Recording and pad edit SHALL have priority over Sound and Rhythm, and the chosen view SHALL return after exit.

#### Scenario: Sound strip follows a restarted voice and its fade

- **WHEN** a pad restarts while its former voice fades
- **THEN** the newest voice position starts in its own region, and the older fade loses brightness

#### Scenario: Sound strip gives priority to edit and recording

- **WHEN** the owner edits a pad or records from Pads
- **THEN** the edit or recording view takes the strip, and the previous view returns after exit

### Requirement: The visible mode has its badge

Placement badges SHALL use `IN HAND`, `COPY`, `SWAP` or `ASSIGN`.
Marking SHALL show `MARK` or `N MARKED`. Edit SHALL show `EDIT` with its page.
Learning and questions SHALL use `LEARN` and `ASK`. Recording SHALL show `REC`
with elapsed time if it fits. Chop toggles SHALL show `LOOP` and `AS PAD`.
Marks and Assign SHALL retain their counts. A badge SHALL show only an active mode.
Transport and pad playback SHALL show separate feedback.

#### Scenario: Every existing mode has its badge
- **WHEN** each existing placement, marking, edit, learning, question, recording or Chop toggle state is active in a separate fixture
- **THEN** its badge uses the specified label, page, count or elapsed time
- **AND** transport feedback remains separate from pad playback

#### Scenario: One placement badge names the held item
- **WHEN** a successful pickup replaces an item in hand
- **THEN** the badge names only the new item

### Requirement: The narrow A1 panel uses the work area

At 80x26, an open A1 command panel SHALL replace the grid below the title and use the full width. The project picker and full Help SHALL have priority over that panel. The confirmation question SHALL stay in front of the panel. Closing the panel SHALL restore the grid.

#### Scenario: Compact A1 panel and picker stay readable
- **WHEN** the owner opens the A1 panel at 80x26, then opens or closes the project picker or full Help
- **THEN** the active view uses the work area and the panel shows all 16 cells when active
- **AND** closing the panel restores the A1 grid

### Requirement: Rhythm stays visible with MIDI and the pad grid

At 80x26, the Pads screen SHALL show Rhythm and the full pad grid with SMC-PAD connected. An absent pattern SHALL show the hint `F5 pattern`. An empty or populated A1 SHALL show the header and both event rows. The MIDI footer SHALL preserve the knob roles, the current view and its controls. The notice SHALL remain visible. Pad Edit, recording, and Full Help SHALL take priority over Rhythm.

#### Scenario: Compact Rhythm keeps its rows and MIDI roles
- **WHEN** the owner opens Pads Rhythm at 80x26 with the grid visible and an SMC-PAD connected
- **THEN** Rhythm, all sixteen pads, the notice and both MIDI banks are visible
- **AND** Pad Edit takes the strip until it closes

### Requirement: Setup line accepts focus

On the Pattern screen, the setup line SHALL accept a focus on bars, record quantize, strength and clear, in this order.
The selected field SHALL be bright and in brackets. During the focus, the line SHALL show only these four fields, so they fit at 80x26. The other values SHALL return when the focus ends.
During the focus, the header badge SHALL say `SETUP` and the short help SHALL name the keys.
The Pattern screen SHALL NOT show a setup side panel.

#### Scenario: Setup line focus selects and changes a field
- **WHEN** the owner presses N on the Pattern screen, selects each field with K and changes bars with L
- **THEN** the selected field is bright, the bars value changes on the line and no side panel shows
- **AND** Esc ends the focus and the line shows the new value

#### Scenario: Setup line focus shows its badge and keys
- **WHEN** the setup focus is on at 80x26 and 120x40
- **THEN** the header shows `[SETUP]` and the short help names N, I/K, J/L and Esc
- **AND** the selected field stays visible on the line

### Requirement: Step Edit shows the pads mode

In Step Edit, the header badge SHALL say `STEP · pads = steps of <pad>` or `STEP · pads = sounds`.
In pads = steps, the beat row SHALL show the pad key over each step that a pad reaches.
At 80x26 and 120x40, the badge and the keys SHALL fit. A long pad name SHALL end with `…` at a word boundary.

#### Scenario: Step Edit badge and pad keys show the pads mode
- **WHEN** the owner opens Step Edit on a long-named row at 80x26 and 120x40 and switches the pads mode
- **THEN** the badge names the mode and the row, and pads = steps shows `1 2 3 4 Q W E R A S D F Z X C V` over the steps
- **AND** pads = sounds shows the beat numbers again

### Requirement: Pattern knob strip names plain roles

At 120x40, the knob strip SHALL label E1 as `step` and E2 as `row`. For E3 to E8 it SHALL show `bars`, `tempo`, `grid`, `quantize`, `strength` and `master`.
Each name SHALL show whole. No role SHALL read `STEP`.
At 80x26, the status row SHALL name the knob 1 role with the same word.

#### Scenario: Knob strip names the pattern roles in plain words
- **WHEN** the owner opens the Pattern screen with the SMC-PAD at 120x40 and at 80x26, outside Step Edit and inside it
- **THEN** at 120x40 the strip shows `step`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength` and `master` in both views
- **AND** each name shows whole and no role reads `STEP`
- **AND** at 80x26 the status row says `E1 step` in both views

### Requirement: The Pattern map shows the full loop

The map SHALL cover every bar. It SHALL distinguish the visible page from playback, also when both cover the same map cell. The map SHALL follow the current view division and loop length. A stopped transport or unavailable clock SHALL show no moving mark.

#### Scenario: Browse away from playback
- **WHEN** the player browses a different bar while playback continues in a long pattern
- **THEN** the page mark follows the chosen bar and the playback mark follows audio time
- **AND** both marks remain clear when playback returns to the page

#### Scenario: The map fits the full bank
- **WHEN** the player shows all rows at 80x26 or 120x40 in a 64-bar loop
- **THEN** the map identifies the visible part of the loop, including a page shorter than a bar
- **AND** the selected row, warnings, velocity lane and controls remain visible

### Requirement: Panel labels have at most two words

Each panel cell label SHALL have at most 2 words. Numbers, units and the short words `to` and `as` SHALL NOT count.

#### Scenario: Panel labels have at most two words
- **WHEN** the test reads each panel cell label of each screen
- **THEN** each label has at most 2 words

### Requirement: Every screen has one title row

Each screen badge SHALL be 14 cells wide. A 10-cell state slot SHALL follow it on every screen, blank when idle. The badges SHALL follow the slot. PATTERN SHALL use the same title. Its status text SHALL follow the badges in muted color. Its mode badge SHALL use the pad-mode badge style, without brackets.

#### Scenario: The transport stands in one column
- **WHEN** the owner opens PADS, CHOP, FILES, FX, SETTINGS and PATTERN at 80×26 with the transport stopped
- **THEN** the transport badge «■» stands in the same column on each screen

#### Scenario: PATTERN uses the common title
- **WHEN** the owner opens PATTERN in step edit
- **THEN** the title starts with the inverse badge «F5 PATTERN» and the mode badge has no brackets

### Requirement: An item in hand shows its hint on every screen

A pad copy, a pad swap or a file can be in hand. Then every screen SHALL show the IN HAND help group with the put back control.

#### Scenario: An item in hand shows its hint on every screen
- **WHEN** a pad copy is in hand and the owner opens CHOP, FX and SETTINGS
- **THEN** each screen shows the IN HAND group and «put back»

### Requirement: One selection mark

A selected row of a list or an edit frame SHALL start with `▸` in cyan bold. Other rows SHALL start with a space. This SHALL apply to FILES, the project and folder lists, SETTINGS, the CHOP slice edit, FX and the pad panel.

#### Scenario: A selected row starts with the mark
- **WHEN** the owner selects a row on FILES, SETTINGS, the CHOP slice edit, FX and the pad panel
- **THEN** the selected row starts with «▸» on each of them

### Requirement: Edit frames name EDIT and their pages

The title of each edit frame SHALL start with `EDIT ·` and name its pages, with the open page lit. This SHALL apply to the pad edit, the CHOP slice edit, FX and SETTINGS. A frame that is too narrow for `EDIT ·` and all pages SHALL drop `EDIT ·` first. Then the screen title badge SHALL show EDIT.

#### Scenario: Edit frames name EDIT and their pages
- **WHEN** the owner opens the pad edit, the CHOP slice edit, FX and SETTINGS at 120×40
- **THEN** the CHOP slice edit, FX and SETTINGS frame titles start with «EDIT ·» and their open page is lit
- **AND** the pad edit frame names its six pages with the open page lit, and the screen title shows «EDIT»

### Requirement: Keys are spelled one way

Hints, help groups, mode lines and frame footers SHALL separate alternative controls with a space, not with `/`. A control and its words SHALL have no colon between them. They SHALL name the controls of the last input device only. Question answer rows SHALL keep their form.

#### Scenario: Keys are spelled one way
- **WHEN** the screen catalogue draws every screen and mode
- **THEN** no hint, help group or frame footer has a control pair joined by `/` or a control followed by a colon

### Requirement: The panel line names the panel page and the knob page

The panel line SHALL start with `PANEL`. It SHALL separate the panel pages with ` · ` and mark the open page with brackets. When a knob page applies, the line SHALL end with `knobs` and the knob page name.

#### Scenario: The panel line names the panel page and the knob page
- **WHEN** the owner opens the Edit page of the panel on PADS with the SOURCE knob page
- **THEN** the panel line says «PANEL», «Screens · Pad · [Edit]» and «knobs SOURCE»
