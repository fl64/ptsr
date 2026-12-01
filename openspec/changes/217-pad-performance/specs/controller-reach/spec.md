## MODIFIED Requirements

### Requirement: Pattern transport supplies the shipped tempo knob

Outside Repeat mode, the following knob roles SHALL apply.
The Pattern screen SHALL provide tempo, bars, quantize and strength on its knobs.
Each tempo step SHALL change 1 BPM, or 0.1 BPM while the owner holds fine mode.
The shipped SMC-PAD map SHALL have no tempo knob or step cell outside the Pattern screen.
The keyboard and learned tempo actions SHALL retain their routes.

#### Scenario: Tempo turns act only on the Pattern transport page
- **WHEN** the owner turns the tempo knob on the Pattern screen and on another screen
- **THEN** the turn changes tempo only on the Pattern screen
- **AND** each step uses the same value as the 1 BPM keyboard step

### Requirement: Pad edit knobs follow the screen rows

Outside Repeat mode, the following knob roles SHALL apply.
On Pads and in pad edit, bank 1 knob 1 SHALL select the next or previous pad of the open bank without sound. It SHALL stop at the first and the last pad.
A pad edit page SHALL have at most four values. On Pads and in pad edit, bank 1 knobs 7, 5, 3 and 6 SHALL change the first to fourth value of the current page.
Knobs 2 and 4 and a knob without a value SHALL have no role. LEFT and RIGHT SHALL select the page in pad edit.

#### Scenario: Pad knobs act only in pad edit
- **WHEN** the owner turns bank 1 knobs 7, 5, 3 and 6 on Pads without pad edit
- **THEN** the knobs change the values of the current page of the selected pad
- **AND** knobs 2 and 4 change nothing

#### Scenario: Pad edit knobs follow the screen rows
- **WHEN** the owner opens pad edit, selects each page with LEFT or RIGHT and turns knobs 7, 5, 3 and 6
- **THEN** the knobs change the page values in screen order from top to bottom
- **AND** knobs 2 and 4 and a knob without a value change nothing

#### Scenario: Knob 1 selects a pad without sound
- **WHEN** the owner turns bank 1 knob 1 on Pads and in pad edit
- **THEN** the next or previous pad of the open bank becomes the selected pad and no pad plays
- **AND** the selection stops at pad 1 and pad 16

### Requirement: Pattern knobs sit in pairs on one row

Outside Repeat mode, the following knob roles SHALL apply.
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

### Requirement: Pattern settings share one knob layout in both views

Outside Repeat mode, the following knob roles SHALL apply.
With or without setup focus, bank 1 SHALL use the Pattern roles in both views. E1 moves time. E2 selects the row. E3 to E7 change bars, tempo, view grid, record quantize and strength. The keyboard and knobs SHALL use the same recording limits. Leaving Patterns SHALL restore the screen roles. Master volume, held releases, panel cells and overlays SHALL keep priority.

#### Scenario: A1 encoders follow the open controls on every screen
- **WHEN** separate keyboard and raw MIDI runs change bars, quantize or strength on the Pattern screen
- **THEN** both runs reach the same values and bounds, and the MIDI run needs no setup cell
- **AND** leaving the Pattern screen restores the screen roles

#### Scenario: Knob 1 moves the step in both views
- **WHEN** raw MIDI turns knob 1 on the Pattern screen with hits on pads of two banks, then in Step Edit
- **THEN** each turn moves the selected time cell and keeps the selected pad
- **AND** the knob strip names `step` in both views and navigation makes no sound

## ADDED Requirements

### Requirement: Repeat has three temporary knob roles

On Pads and Pattern in Repeat, bank 1 knobs 3, 4 and 7 SHALL control start, end and repeat method.
Repeat SHALL use its own Learn group and override ordinary roles only while active.
Exit SHALL restore the saved map without a configuration write.
Questions, text, pickers and Learn SHALL block turns without losing held releases.
Knob 8 SHALL keep master volume. Bank 2 SHALL retain its roles.

#### Scenario: Repeat knobs restore the owner map
- **WHEN** keyboard and raw MIDI runs enter Repeat, turn its three controls and leave it
- **THEN** the controls affect only the temporary group window and repeat method
- **AND** ordinary roles and saved assignments return unchanged
- **AND** a start or end step moves 0.1 percent of the original region, or 0.01 percent with fine mode
- **AND** an absolute control covers the full relative region and a method step moves one choice
- **AND** bounds stop before crossing and methods stop at FREE and 1/32T

#### Scenario: Repeat controls retain their source ownership
- **WHEN** raw MIDI holds two pads, changes bank and releases one source beneath Help
- **THEN** the original absolute pad ends while the other held source continues
- **AND** Help remains open and no newly shown pad starts
