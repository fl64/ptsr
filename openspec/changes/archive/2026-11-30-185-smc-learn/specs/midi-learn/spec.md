## MODIFIED Requirements

### Requirement: Binding changes are keyboard only

Outside the fixed SMC-PAD editor, F10 Learn and normal binding changes in F12 MIDI SHALL start and save from the keyboard. The controller SHALL select a control or cancel with P1. The fixed editor SHALL support SMC-PAD map edits. Recovery SHALL also offer profile reset. Other settings SHALL keep their routes.

#### Scenario: The MIDI tab names the keyboard path
- **WHEN** the owner opens the normal F12 MIDI tab at 80×26 and at 120×40
- **THEN** the tab names F10 and Enter for the keyboard path

#### Scenario: The controller can cancel a binding but cannot save it
- **WHEN** a pending keyboard binding, normal reset, layout update or forget question is open outside the SMC-PAD editor
- **THEN** P4 cannot change the map and the screen shows the key to use
- **AND** P1 cancels the pending change
- **AND** Enter saves a new binding when the owner confirms it

## ADDED Requirements

### Requirement: The fixed editor learns an SMC-PAD assignment

On an action or run row, P5 SHALL start Learn. P7 SHALL select tap or hold for a button action before Learn. Only a physical control of the originating Master SHALL enter the candidate. Capture SHALL not play a pad or run its old action. P1 and P4 SHALL remain available as candidates. The screen SHALL show the action, the candidate, what it replaces, and the next controls.

#### Scenario: A captured answer pad needs a second press
- **WHEN** the owner starts Learn and presses P4 as the control
- **THEN** the editor shows a candidate and does not save
- **AND** after release, a new P4 press saves it and a separate run with P1 cancels it
- **AND** a held repeat or another device does not answer

### Requirement: The editor saves before it activates learned bindings

P4 SHALL confirm the pending binding, and P1 SHALL cancel it. P5 SHALL discard the candidate and wait for another control. A save failure SHALL keep the old map, the candidate and the current run step. Cancel or disconnect SHALL keep the saved run steps only.

#### Scenario: Failed controller save keeps the active binding
- **WHEN** a controller confirmation fails to save
- **THEN** the active map stays the same and the editor shows Save and Cancel
- **AND** a successful retry activates the binding once

### Requirement: The fixed editor changes only the SMC-PAD map

P6 SHALL ask before the editor forgets an assignment on the selected row. P5 SHALL ask before it resets the profile or applies a layout change. P4 SHALL apply a successful save and P1 SHALL cancel. Only the SMC-PAD profile SHALL change. On failure the question SHALL stay. The screen SHALL name the edit and its scope.

#### Scenario: Controller map maintenance keeps other profiles
- **WHEN** the owner confirms Forget, Reset or a layout change in separate runs
- **THEN** only the SMC-PAD map changes after a successful save
- **AND** P1 leaves the file unchanged
