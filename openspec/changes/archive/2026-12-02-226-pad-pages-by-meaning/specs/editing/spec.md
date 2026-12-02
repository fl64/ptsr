## MODIFIED Requirements

### Requirement: Parameter pages
The system SHALL group edited parameters into pages of at most four.
On every screen, knob k SHALL turn parameter k of the current page.
Pads SHALL use these pages in order:
- TONE: volume, pitch, pan, fine tune.
- ENV: attack, decay, release, hold.
- FILTER: filter, cutoff, reso.
- SOURCE: source, start, end.
- FX: drive, send 1, send 2.
- HIT: velocity, curve, mute group.
Chop SHALL use BOUNDS: slice start, slice end.

#### Scenario: The envelope page fills three knobs
- **WHEN** the picked parameter of a pad is attack, decay or release
- **THEN** the page is ENV and the knobs turn attack, decay, release and hold in this order

### Requirement: Parameter page keys
In edit, and on Pads with edit closed, `Tab` SHALL select the next page and `Shift+Tab` the previous page, cyclically.
A page change SHALL select its first parameter.
An object with one page SHALL keep its page and selected parameter on `Tab`.

#### Scenario: Tab turns the page
- **WHEN** the pad edit is open on the pitch of TONE and the owner presses `Tab` twice
- **THEN** the page is FILTER, the program selects the filter type, and knob 1 turns it

#### Scenario: Shift+Tab turns back
- **WHEN** the pad edit is open on TONE and the owner presses `Shift+Tab`
- **THEN** the page is HIT and the program selects Velocity

### Requirement: The screen shows the layer
The system SHALL always show the active layer, selected object and selected parameter.
Edit SHALL change the edited panel's frame colour and name the mode and all pages in its title, with the current page lit.
The pad title SHALL use `EDIT · TONE ENV FILTER SOURCE FX HIT`.
A title wider than the panel SHALL omit `EDIT ·` first.
If the page names still do not fit, show the current page and its position.
Frame colour SHALL still identify edit mode.

#### Scenario: The frame tells the mode
- **WHEN** the owner presses `Enter` on a pad and then `Esc`
- **THEN** the pad panel frame changes colour and its title says
  `EDIT · TONE ENV FILTER SOURCE FX HIT` with TONE lit, and after `Esc` the frame is
  as before

#### Scenario: The title shows where Tab leads
- **WHEN** the pad edit is open on TONE and the owner presses `Tab` until HIT
- **THEN** the lit page in the title moves through every page in order, the other pages
  stay named in it

### Requirement: Parameter selection follows the page

In edit, and on Pads with edit closed, `I` `K` (`↑` `↓`) SHALL select each object parameter in sequence.
The page SHALL follow the selected parameter.
Shared effects SHALL use the FX screen.
The pad panel SHALL show the FX block, with each send naming its slot's effect kind.

#### Scenario: Up down walks the parameters
- **WHEN** the edit mode is open and the owner presses `K` and then `I`
- **THEN** the next parameter is picked and then the previous one, and the page follows
  each pick

#### Scenario: The filter page
- **WHEN** the owner presses `K` past the end of the ENV page
- **THEN** the page is FILTER and the knobs turn the filter type, the cutoff and the
  resonance, in this order

#### Scenario: The FX page
- **WHEN** the pad edit is on the FX page
- **THEN** knob 1 turns the drive, knob 2 send 1, knob 3 send 2, and each send line names
  the effect of its slot

#### Scenario: A slot page
- **WHEN** the owner opens the shared FX screen and selects FX 2 with a delay
- **THEN** the controls change the shared slot type, time and feedback rather than the pad

#### Scenario: Up down with the edit closed
- **WHEN** the pads screen is open, the pad edit is closed, the pick is on the volume and
  the owner presses `K` twice, `↓` once and then `I`
- **THEN** the pick goes to the pitch, the pan, the fine tune and back to the pan, and the
  edit stays closed

#### Scenario: Tab with the edit closed
- **WHEN** the pads screen is open, the pad edit is closed, the pick is on the volume and
  the owner presses `Tab` twice and then `Shift+Tab`
- **THEN** the pick goes to the attack of ENV, the filter type of FILTER, and back to the
  attack of ENV
