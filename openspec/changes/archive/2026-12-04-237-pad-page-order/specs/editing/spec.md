## MODIFIED Requirements

### Requirement: Parameter page keys
In edit, and on Pads with edit closed, `Tab` SHALL select the next page and `Shift+Tab` the previous page, cyclically.
A page change SHALL select its first parameter.
An object with one page SHALL keep its page and selected parameter on `Tab`.

#### Scenario: Tab turns the page
- **WHEN** the pad edit is open on the pitch of TONE and the owner presses `Tab` twice
- **THEN** the page is PLAY, the program selects loop, and knob 1 turns it

#### Scenario: Shift+Tab turns back
- **WHEN** the pad edit is open on TONE and the owner presses `Shift+Tab`
- **THEN** the page is SOURCE and the program selects Source

### Requirement: Parameter page knob
The `edit.page` knob SHALL divide its travel equally among pages in their defined order.
It SHALL select the page at its position immediately, without pickup, and select that page's first parameter.
A turn within the current page's part SHALL keep the selected parameter.
An object with one page SHALL keep that page on the page knob.

#### Scenario: A knob picks the page
- **WHEN** the pad edit is on TONE and the owner turns the page knob just below its midpoint
- **AND** the owner turns it further inside the same part
- **THEN** the page is FILTER (the fourth of seven) at once, the program selects the filter type, and the
  second turn keeps it

#### Scenario: One page
- **WHEN** the slice edit is open on the slice end and the owner presses `Tab`
- **THEN** the page stays BOUNDS and the slice end stays picked

### Requirement: The screen shows the layer
The system SHALL always show the active layer, selected object and selected parameter.
Edit SHALL change the edited panel's frame colour and name the mode and all pages in its title, with the current page lit.
The pad title SHALL use `EDIT · TONE ENV PLAY FILTER FX HIT SOURCE`.
A title wider than the panel SHALL omit `EDIT ·` first.
If the page names still do not fit, show the current page and its position.
Frame colour SHALL still identify edit mode.

#### Scenario: The frame tells the mode
- **WHEN** the owner presses `Enter` on a pad and then `Esc`
- **THEN** the pad panel frame changes colour and its title says
  `EDIT · TONE ENV PLAY FILTER FX HIT SOURCE` with TONE lit, and after `Esc` the frame is
  as before

#### Scenario: The title shows where Tab leads
- **WHEN** the pad edit is open on TONE and the owner presses `Tab` until HIT
- **THEN** the lit page in the title moves through every page in order, the other pages
  stay named in it

## ADDED Requirements

### Requirement: Pad parameter pages in the order of use
The system SHALL group edited parameters into pages of at most four.
On every screen, knob k SHALL turn parameter k of the current page.
Pads SHALL use these pages in order:
- TONE: volume, pitch, pan, fine tune.
- ENV: attack, decay, release, hold.
- PLAY: loop, xfade, reverse.
- FILTER: filter, cutoff, reso.
- FX: drive, send 1, send 2.
- HIT: velocity, curve, mute group.
- SOURCE: source, start, end.
Chop SHALL use BOUNDS: slice start, slice end.

#### Scenario: The envelope page fills three knobs
- **WHEN** the picked parameter of a pad is attack, decay or release
- **THEN** the page is ENV and the knobs turn attack, decay, release and hold in this order

#### Scenario: The PLAY page follows ENV
- **WHEN** the pad edit is open on ENV and the owner presses `Tab`, or turns knob 1 on PLAY through raw MIDI
- **THEN** the page is PLAY with `loop` selected, and knob 1 turns loop on or off for the scope

#### Scenario: Knob 3 of PLAY turns reverse
- **WHEN** the PLAY page is open and the owner turns knob 3 through raw MIDI, or selects `reverse` and presses `L`
- **THEN** reverse turns on for the scope and the mode line shows `◂`

## REMOVED Requirements

### Requirement: Parameter pages
**Reason**: the page order changes, and the PLAY page now follows ENV, not SOURCE (237).
**Migration**: see "Pad parameter pages in the order of use".
