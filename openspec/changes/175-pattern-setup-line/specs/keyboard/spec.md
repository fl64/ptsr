## MODIFIED Requirements

### Requirement: Pattern control keys

On the Pattern screen, `N` SHALL move the focus to the setup line, and `N` again SHALL end the focus. On Pads without the Pattern screen, `N` SHALL open the Pattern screen with the setup focus. `Alt+N` SHALL open the Pattern screen with the setup focus from every current screen. With the focus on, I/K and Up/Down SHALL select a field, and J/L and Left/Right SHALL change a value field. On the clear field, L and Enter SHALL show the clear question. Esc SHALL end the setup focus and keep the Pattern screen open. Alt+E SHALL toggle erasure in a pass and on Pads outside a pass. Esc SHALL first turn off erasure, then finish Recording or cancel CountIn. Alt+Z SHALL undo the pattern pass globally. Ctrl+Z on Pads SHALL use common history. Pad keys SHALL remain pads.

#### Scenario: Adjust a pattern without opening a step grid
- **WHEN** the owner presses Alt+N on any current screen, or N on the Pattern screen, and direction keys change each field
- **THEN** the Pattern screen shows the setup focus and those keys change only the selected pattern setting
- **AND** Esc ends the focus and the Pattern screen, bank, selection and edit page stay

#### Scenario: Pattern keys work in both layouts and protocols
- **WHEN** recording, setup, erasure and pattern Undo keys arrive in English or Russian with extended or legacy key input
- **THEN** their logical actions agree and plain or Shift pad keys never execute those commands
- **AND** repeats or releases do not toggle recording, the setup focus or erasure again

#### Scenario: Enter runs Clear A1 from pattern controls
- **WHEN** the owner selects the clear field on the setup line and presses L, then cancels and presses Enter
- **THEN** each key shows the clear question without clearing
- **AND** Enter on the bars field ends the setup focus

#### Scenario: Esc leaves erasure first
- **WHEN** erasure is on during Recording and the owner presses Esc twice
- **THEN** the first Esc turns off erasure and recording continues
- **AND** the second Esc finishes Recording

### Requirement: Pattern controls own the edit controls

While the setup focus is on, keyboard commands that change a pad, a slice or an effect SHALL change nothing. These include the pad mode, Pitch Gate, pad clear, rename, marks and edit pages. Pad keys SHALL still play pads. Screen, bank, transport, recording, erasure and Undo keys SHALL keep their roles.

#### Scenario: Pad commands wait while pattern controls are open
- **WHEN** the setup focus is on and the owner presses H, Alt+G, Backspace and Tab, then a pad key
- **THEN** the pad mode, Pitch Gate, sound and panel page stay unchanged
- **AND** the pad key plays its pad

### Requirement: A1 overview browses time and bars

On the Pattern screen, effective J/L and Left/Right SHALL move one time cell. Effective I/K and Up/Down SHALL move one bar. With the panel hidden, SMC-PAD LEFT/RIGHT SHALL move bars. SMC-PAD E1 SHALL move cells in Step Edit and select pad rows outside it. Help SHALL name the active controls. Pad play, transport, grid view, bank changes and pattern actions SHALL keep their roles.

#### Scenario: Overview browses cells and bars with both inputs

- **WHEN** the owner changes cell and bar with the keyboard, and bar and row with the SMC-PAD, while the Pattern screen is open
- **THEN** the keyboard and LEFT/RIGHT move the browse cursor through the same cells and bars, and E1 selects the next shown pad row
- **AND** the help shows the controls for the active mode

