## ADDED Requirements

### Requirement: Pattern settings share one knob layout in both views

With or without setup focus, bank 1 SHALL use the Pattern roles in both views. E1 moves time. E2 selects the row. E3 to E7 change bars, tempo, view grid, record quantize and strength. The keyboard and knobs SHALL use the same recording limits. Leaving Patterns SHALL restore the screen roles. Master volume, held releases, panel cells and overlays SHALL keep priority.

#### Scenario: A1 encoders follow the open controls on every screen
- **WHEN** separate keyboard and raw MIDI runs change bars, quantize or strength on the Pattern screen
- **THEN** both runs reach the same values and bounds, and the MIDI run needs no setup cell
- **AND** leaving the Pattern screen restores the screen roles

#### Scenario: Knob 1 moves the step in both views
- **WHEN** raw MIDI turns knob 1 on the Pattern screen with hits on pads of two banks, then in Step Edit
- **THEN** each turn moves the selected time cell and keeps the selected pad
- **AND** the knob strip names `step` in both views and navigation makes no sound

### Requirement: Pattern time and row have separate knobs

Knob 2 SHALL select the next or previous shown pad row without sound on the Pattern screen.
Knob 1 SHALL move time and keep the selected row in both views.
The shown rows SHALL be the pads with visible hits and the selected pad, in bank order.
A row change SHALL change no hit and make no sound.

#### Scenario: Knob 2 selects the row in Step Edit
- **WHEN** the owner is in Step Edit with pads = steps on a pattern with hits on two pads and turns knob 2
- **THEN** the selected row moves to the other pad without sound and the badge names the new row
- **AND** a pad hit writes into the new row

#### Scenario: Step and row have separate knobs in the overview
- **WHEN** the owner turns knob 1 and then knob 2 outside Step Edit
- **THEN** knob 1 moves the time cell and keeps the selected row
- **AND** knob 2 moves the row and keeps the selected time cell

## REMOVED Requirements

### Requirement: A1 controls use the shipped pattern encoder context

**Reason**: The first knob now moves time in both views.
**Migration**: Use "Pattern settings share one knob layout in both views". Use the second knob to select a row.

### Requirement: Pattern row knobs

**Reason**: The owner needs time and row navigation from either view.
**Migration**: Use "Pattern time and row have separate knobs". Keep the second knob for the row.
