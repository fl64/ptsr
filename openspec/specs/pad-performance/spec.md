# pad-performance Specification

## Purpose
Let held pads roll on the tempo grid with one rate control, and record the hits into A1, without changes to saved pads.

## Requirements

### Requirement: Roll repeats held pads on the tempo grid

Roll mode SHALL repeat each held pad on the tempo grid, as Note Repeat or Roll on hardware samplers.
Each repeat SHALL play the pad as an ordinary hit: its saved region, envelope and sound controls.
Roll SHALL leave saved pad settings, cuts and sample data unchanged.
The rate SHALL affect every held pad together.
Ordinary playing SHALL retain its behavior when the mode is off.

#### Scenario: Hold several pads as a group
- **WHEN** Roll is active and the owner holds two or three playable pads
- **THEN** each pad repeats its own sound at the shared rate
- **AND** releasing one ends its roll while the remaining holds continue

#### Scenario: Finish a temporary gesture
- **WHEN** the owner releases the last held pad
- **THEN** its roll ends and the rate stays for the next hold
- **AND** ordinary playing uses the unchanged original pad settings

### Requirement: Roll hits start at the press and follow the grid

A press SHALL play the pad at once. Later hits SHALL fall on the boundaries of the selected rate.
A boundary less than half a division after the press SHALL make no hit.
Offer 1/8, 1/16, 1/32, 1/16T and 1/32T, initially 1/16.
Grid hits SHALL stay within one audio frame of the musical grid.
With stopped transport, Roll SHALL use a local musical clock at the project tempo.

#### Scenario: A grid press sounds at once
- **WHEN** a press and release arrive between two boundaries
- **THEN** that hold makes one hit at the press and no other hit

#### Scenario: A press near a boundary makes no double hit
- **WHEN** a press arrives less than half a division before a boundary
- **THEN** that boundary makes no hit
- **AND** the next boundary makes the next hit

#### Scenario: Roll without transport
- **WHEN** transport is stopped and the owner holds a pad
- **THEN** the pad repeats at the project tempo without starting A1 or the metronome

#### Scenario: Change timing during A1 playback
- **WHEN** a held group changes rate or project tempo while A1 plays
- **THEN** future hits follow the selected rate without a doubled onset
- **AND** A1 keeps its clock position

### Requirement: Held pads have temporary voice priority

The roll SHALL take priority over ordinary pattern voices of held pads.
Their scheduled events SHALL still advance on time.
Other pads SHALL retain their audible pattern events.

#### Scenario: Release returns a pad to its running pattern
- **WHEN** a pad rolls over A1 and the owner releases it
- **THEN** its ordinary pattern sound returns on its next scheduled hit
- **AND** the other pattern pads and clock retain their original timing

### Requirement: Roll holds retain their owners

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

#### Scenario: Stop or replacement clears a roll
- **WHEN** stop, Panic, project replacement, sound replacement or disconnect affects a held pad
- **THEN** its roll ends and cannot resume from a stale event

### Requirement: One visible control operates the roll

Shift+N and device pad 7 of Pad and Pattern SHALL toggle Roll.
Within Roll, bank 1 knob 7 SHALL select the rate. Left/Right or J/L SHALL select the rate on the keyboard.
Other knobs and keys SHALL keep their ordinary roles.
The title SHALL show `ROLL`, the rate and the held pad names.
P7 `roll`, Esc and Shift+N SHALL end Roll. Exit SHALL restore the ordinary roles.

#### Scenario: Enter adjust and leave the roll
- **WHEN** the owner enters Roll from keyboard or SMC-PAD
- **THEN** the title shows the rate, the held pads and the exit, and the pad grid keeps its size
- **AND** it shows the playing-layer route
- **AND** exit ends the roll without stopping A1

#### Scenario: Saved owner roles survive the roll
- **WHEN** an owner with saved bindings enters and leaves Roll
- **THEN** its temporary rate role is explicit and the saved bindings remain unchanged

#### Scenario: Overlays keep the release
- **WHEN** Help or a question opens over held pads
- **THEN** releases end the relevant rolls without closing or answering the overlay

#### Scenario: Page knobs keep their roles in Roll
- **WHEN** Roll is on and the owner turns knob 5, which the knob strip names «decay»
- **THEN** the decay of the selected pad changes and the rate stays
- **AND** knob 7 still selects the rate

### Requirement: Roll looks like the other pad modes

The pad grid SHALL keep its ordinary size and look.
While Roll is active, every pad frame SHALL use the pad-mode color, as in the other pad modes.
A held pad SHALL show the white hit flash while it is held, not the marked fill. Its light SHALL end at the release.

#### Scenario: A released pad goes dark
- **WHEN** the owner holds three pads in Roll and releases them
- **THEN** each held pad shows the white hit flash while held and every pad frame is yellow
- **AND** no pad stays lit or marked after its release

### Requirement: Missing keyboard releases have a visible limit

Without keyboard release events, one press SHALL last one musical bar and then end.
The screen SHALL explain that limit. It SHALL NOT limit a controller that supplies releases.

#### Scenario: A keyboard without releases ends its gesture
- **WHEN** the owner presses a pad through a terminal without release events
- **THEN** the roll ends after one bar and the screen shows the limit

### Requirement: Recording keeps the roll

An A1 recording pass SHALL record each roll hit as an ordinary hit of its pad, with the pass quantize.
Roll and an A1 pass SHALL start in either order.
Existing output-audio recording SHALL capture roll sound.

#### Scenario: Record a roll into A1
- **WHEN** an A1 recording pass runs and the owner holds a pad in Roll
- **THEN** each roll hit becomes an ordinary A1 hit of that pad on the grid
- **AND** Roll entry during a running pass keeps the pass

#### Scenario: Record roll audio
- **WHEN** output recording captures a held roll
- **THEN** the retained take contains the generated roll and the existing output mix

### Requirement: Roll stays independent of redraws

Audio scheduling SHALL use bounded, preallocated state.
It SHALL NOT allocate, lock, log or do I/O on the audio thread.
Redraws and callback block lengths SHALL NOT change timing or release ownership.

#### Scenario: A paused interface cannot hold a MIDI roll open
- **WHEN** MIDI starts and releases a roll while interface frame processing pauses
- **THEN** the audio thread retains timing and honors the release
- **AND** no UI timer supplies the repeated sound

### Requirement: Marking pauses Roll

During Roll, `mark pads`, `mark all 16` and the mark key SHALL start marking. Marking start SHALL end the held rolls. While marking is on, a pad hit SHALL follow the marking rules and SHALL NOT repeat. When marking ends, Roll SHALL continue with the same rate. The title SHALL show the MARK badge and the ROLL badge. Copy, swap, place and erase SHALL still refuse during Roll.

#### Scenario: Marking pauses Roll
- **WHEN** Roll is on at 1/16, the owner presses `mark pads` and hits pads 1 and 2
- **THEN** pads 1 and 2 are marked and each hit sounds once, without repeats
- **AND** after `mark off`, a held pad repeats at 1/16

#### Scenario: Copy still refuses during Roll
- **WHEN** Roll is on and the owner presses `copy pad`
- **THEN** a notice says that Roll is on and names the control that ends it

### Requirement: Roll on a loop pad

Each Roll hit on a loop pad SHALL restart the loop from its region start. A Roll hit SHALL NOT toggle the loop. The release of the Roll hold SHALL stop the loop through the pad release.

#### Scenario: Roll restarts a loop and the release ends it
- **WHEN** Roll is on at 1/16 and the owner holds a one-shot loop pad for one bar, then releases it
- **THEN** the loop restarts on each 1/16 step and fades through the pad release after the release
