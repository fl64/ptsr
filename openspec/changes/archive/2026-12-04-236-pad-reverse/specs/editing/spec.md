## MODIFIED Requirements

### Requirement: Parameter pages
The system SHALL group edited parameters into pages of at most four.
On every screen, knob k SHALL turn parameter k of the current page.
Pads SHALL use these pages in order:
- TONE: volume, pitch, pan, fine tune.
- ENV: attack, decay, release, hold.
- FILTER: filter, cutoff, reso.
- SOURCE: source, start, end.
- PLAY: loop, xfade, reverse.
- FX: drive, send 1, send 2.
- HIT: velocity, curve, mute group.
Chop SHALL use BOUNDS: slice start, slice end.

#### Scenario: The envelope page fills three knobs
- **WHEN** the picked parameter of a pad is attack, decay or release
- **THEN** the page is ENV and the knobs turn attack, decay, release and hold in this order

#### Scenario: The PLAY page follows SOURCE
- **WHEN** the pad edit is open on SOURCE and the owner presses `Tab`, or turns knob 1 on PLAY through raw MIDI
- **THEN** the page is PLAY with `loop` selected, and knob 1 turns loop on or off for the scope

#### Scenario: Knob 3 of PLAY turns reverse
- **WHEN** the PLAY page is open and the owner turns knob 3 through raw MIDI, or selects `reverse` and presses `L`
- **THEN** reverse turns on for the scope and the mode line shows `◂`
