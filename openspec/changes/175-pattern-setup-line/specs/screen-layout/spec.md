## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Pattern work keeps the shared frame

Pattern feedback SHALL keep the fixed title, status, strip, grid and three-row help positions. The setup line SHALL show bars, quantize and strength with the focused field and its edit restriction. Count digits SHALL use available content space without covering questions or text input. Safety indicators SHALL retain their existing width priority.

#### Scenario: Pattern controls fit without moving the pads
- **WHEN** the setup focus opens and closes from each current screen at 80×26 and 120×40
- **THEN** the Pattern screen shows the focused field, current values and the clear field
- **AND** the title, save failures and audio warnings retain their fixed frame

### Requirement: Pattern controls show restrictions in place

The edit restriction of the selected setup field SHALL show dim on the detail line. A refused edit SHALL show the restriction in the warning color.

#### Scenario: Pattern controls show restrictions in place
- **WHEN** the owner selects strength on the setup line, then tries to change bars during Recording
- **THEN** `step 10` shows dim on the detail line, and the bars refusal shows in the warning color

### Requirement: Pattern labels and hints stay whole

The pattern strip SHALL show the pad row label `pad` with its key whole at 80x26 and 120x40. With the setup focus on, the hint of the selected field SHALL show whole on the detail line. If Enter is bound, the short help SHALL name close on a value field and clear on the clear field.

#### Scenario: Pattern labels and hints stay whole
- **WHEN** the owner selects pad Q with hits, moves the focus to the setup line and selects quantize, strength and clear at 80x26 and 120x40
- **THEN** the strip shows `pad Q`, and `next hits`, `next hits, step 10` and `Enter` show whole
- **AND** the short help names close on value fields and clear on the clear field

### Requirement: A1 modes show their state on A1

The Pattern screen SHALL show `COUNT N` during the count-in and `REC A1` with its stop control during the recording. The step edit SHALL name the step, that a pad hit adds or removes a hit, and its close control. With the SMC-PAD, the setup focus SHALL name the knobs of its values and its close control.

#### Scenario: A1 shows the count-in and the recording
- **WHEN** the owner presses RECORD on the Pattern screen
- **THEN** the Pattern screen shows `COUNT 4` and then `REC A1` with the stop control

#### Scenario: Step edit names its next step and close control
- **WHEN** the owner opens the step edit on the Pattern screen with the SMC-PAD
- **THEN** the mode line names the step, says that a pad hit adds or removes a hit and ends with «PAD BANK + 1 close»

#### Scenario: A1 setup names its knobs
- **WHEN** the owner moves the setup focus with the SMC-PAD
- **THEN** the mode line names knob 2 tempo, knob 3 quantize, knob 4 strength, knob 5 bars and «PAD BANK + 1 close»

## REMOVED Requirements

### Requirement: Pattern controls take the side panel

**Reason**: The setup line of the Pattern screen replaces the setup side panel.
**Migration**: Press N on the Pattern screen, or Alt+N on any screen. Use I/K and J/L on the setup line.

### Requirement: Pattern controls use the pad edit frame

**Reason**: The setup side panel and its frame no longer exist.
**Migration**: The setup line shows the selected field bright and the header badge `SETUP`.
