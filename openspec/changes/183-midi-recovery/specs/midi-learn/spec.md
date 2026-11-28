## MODIFIED Requirements

### Requirement: Binding changes are keyboard only

F10 Learn and normal binding changes in F12 MIDI SHALL start and save from the keyboard. These changes include learn, forget, reset to profile and layout update. The controller SHALL select a control or cancel with P1. The MIDI tab SHALL say «Bindings: keyboard only (F10, Enter)». The separate SMC-PAD recovery question allows a profile reset from the controller. Other settings SHALL keep their routes.

#### Scenario: The MIDI tab names the keyboard path
- **WHEN** the owner opens the F12 MIDI tab at 80×26 and at 120×40
- **THEN** the tab says «Bindings: keyboard only (F10, Enter)»

#### Scenario: The controller can cancel a binding but cannot save it
- **WHEN** a pending binding, a normal reset, a layout update or a forget question is open
- **THEN** P4 cannot change the map and the screen shows the key to use
- **AND** P1 cancels the pending change
- **AND** Enter saves a new binding when the owner confirms it
