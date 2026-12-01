## ADDED Requirements

### Requirement: Temporary performance acts on held pads

Repeat mode SHALL support FREE loops and tempo-grid rolls.
It SHALL leave saved pad settings, cuts and sample data unchanged.
The three performance controls SHALL affect every held pad together.
Ordinary playing SHALL retain its behavior when the mode is off.

#### Scenario: Hold several pads as a group
- **WHEN** Repeat is active and the owner holds two or three playable pads
- **THEN** each uses its own source with the shared window and repeat controls
- **AND** releasing one ends its performance while the remaining holds continue

#### Scenario: Finish a temporary gesture
- **WHEN** the owner releases the last held pad
- **THEN** its performance ends and the temporary window stays for the next hold
- **AND** ordinary playing uses the unchanged original pad settings

#### Scenario: Set the window before a hold
- **WHEN** Repeat is active, no pad is held and the owner moves start or end
- **THEN** the screen shows the new window at once
- **AND** the next held pad uses that window
- **AND** mode exit resets the window to the full region

### Requirement: Performance windows belong to each source

Start and end SHALL select a positive-length window relative to each held pad's original playable region.
Boundary movement SHALL stay inside that region and use smooth transitions.
A new held pad SHALL join the current group controls.

#### Scenario: Shorten a held FREE loop
- **WHEN** the owner holds a pad in FREE and moves its end toward its start
- **THEN** its loop becomes shorter continuously and can produce a tonal repeat
- **AND** boundary movement and the loop seam introduce no unintended click

#### Scenario: Group windows use each sound's duration
- **WHEN** held pads contain sources of different durations and the owner changes the window
- **THEN** each uses the same relative start and end within its own source
- **AND** no source reads outside its valid region

### Requirement: FREE and grid have distinct timing

FREE SHALL loop the selected window continuously.
On the grid, a press SHALL start the window at once. Later starts SHALL fall on the selected boundaries.
A boundary less than half a division after the press SHALL make no start.
Grid methods SHALL NOT add free repeats between starts.
Offer 1/8, 1/16, 1/32, 1/16T and 1/32T, initially 1/16.
Grid onsets SHALL stay within one audio frame of the musical grid.

#### Scenario: FREE loops without transport
- **WHEN** transport is stopped and the owner holds a pad in FREE
- **THEN** its window loops without starting A1 or the metronome

#### Scenario: A grid press sounds at once
- **WHEN** a grid press and release arrive between two boundaries
- **THEN** that hold makes one start at the press and no other start

#### Scenario: A press near a boundary makes no double hit
- **WHEN** a grid press arrives less than half a division before a boundary
- **THEN** that boundary makes no start
- **AND** the next boundary starts the window

#### Scenario: A short grid window waits for the next hit
- **WHEN** a grid window ends before the next repeat boundary
- **THEN** it stays silent until that boundary and adds no free-loop hit

#### Scenario: Change timing during A1 playback
- **WHEN** a held group changes repeat method, rate or project tempo while A1 plays
- **THEN** future repeats follow the selected method without a doubled onset
- **AND** A1 keeps its clock position

### Requirement: Held pads have temporary voice priority

The performance SHALL take priority over ordinary pattern voices of held pads.
Their scheduled events SHALL still advance on time.
Other pads SHALL retain their audible pattern events.
FREE SHALL sustain while held, with smooth entry and release, and retain pad gain, pitch, pan, filter and effects.

#### Scenario: Release returns a pad to its running pattern
- **WHEN** a pad performs over A1 and the owner releases it
- **THEN** its ordinary pattern sound returns on its next scheduled hit
- **AND** the other pattern pads and clock retain their original timing

#### Scenario: A one-shot decay cannot stop a held FREE loop
- **WHEN** a pad with a finite one-shot envelope stays held in FREE beyond that envelope
- **THEN** its loop continues until release with its pad sound controls

### Requirement: Performance holds retain their owners

Holds SHALL retain source identities and original absolute pads.
A release SHALL end only its hold. A remaining hold of the same pad SHALL keep that pad active.
Disconnect, stop, Panic and replacement SHALL clear affected holds safely.

#### Scenario: A bank change preserves held targets
- **WHEN** held pads continue while the owner changes bank
- **THEN** their releases end the original absolute pads and start no pad in the new bank

#### Scenario: Independent sources retain their holds
- **WHEN** two controllers hold the same pad and one releases it
- **THEN** the remaining hold continues
- **AND** a stale release cannot stop a later hold

#### Scenario: Stop or replacement clears a performance
- **WHEN** stop, Panic, project replacement, sound replacement or disconnect affects a held pad
- **THEN** its performance ends and cannot resume from a stale event

### Requirement: Three visible controls operate the performance

Shift+N and device pad 7 of Pad and Pattern SHALL toggle Repeat.
Within Repeat, bank 1 knob 3 SHALL select start, knob 4 end and knob 7 the repeat method or rate.
Ctrl+J/L SHALL change start, Alt+J/L end and Left/Right or J/L the repeat method, as on Chop for the bounds.
Pads and Pattern SHALL show the window as a bar over the full region while Repeat is active.
P1 SHALL read `repeat off`. Exit SHALL restore the ordinary roles.

#### Scenario: Enter adjust and leave the performance
- **WHEN** the owner enters Repeat from keyboard or SMC-PAD
- **THEN** the screen shows method, rate, window, held pads and all three applicable knob roles
- **AND** it shows the playing-layer route and exit
- **AND** exit ends the performance without stopping A1

#### Scenario: Saved owner roles survive the performance
- **WHEN** an owner with saved bindings enters and leaves Repeat
- **THEN** its temporary roles are explicit and the saved bindings remain unchanged

#### Scenario: Overlays keep the release
- **WHEN** Help or a question opens over held pads
- **THEN** releases end the relevant performances without closing or answering the overlay

### Requirement: Missing keyboard releases have a visible limit

Without keyboard release events, one press SHALL last one musical bar and then end.
The screen SHALL explain that limit. It SHALL NOT limit a controller that supplies releases.

#### Scenario: A keyboard without releases ends its gesture
- **WHEN** the owner presses a pad through a terminal without release events
- **THEN** the performance ends after one bar and the screen shows the limit

### Requirement: Recording preserves the audible result

Existing output-audio recording SHALL capture performance sound.
Repeat and pattern recording SHALL remain mutually exclusive, with a refusal that names the active operation.
The system SHALL NOT silently store a different performance as ordinary A1 hits.

#### Scenario: Record performance audio
- **WHEN** output recording captures a held performance
- **THEN** the retained take contains the generated loop or roll and the existing output mix

#### Scenario: Refuse incompatible pattern recording
- **WHEN** pattern recording is requested during Repeat, or Repeat during a pattern pass
- **THEN** the request refuses and preserves the active work
- **AND** no temporary window or knob motion is silently discarded into A1

### Requirement: Performance stays independent of redraws

Audio scheduling SHALL use bounded, preallocated state.
It SHALL NOT allocate, lock, log or do I/O on the audio thread.
Redraws and callback block lengths SHALL NOT change timing or release ownership.

#### Scenario: A paused interface cannot hold a MIDI performance open
- **WHEN** MIDI starts and releases a performance while interface frame processing pauses
- **THEN** the audio thread retains timing and honors the release
- **AND** no UI timer supplies the repeated sound
