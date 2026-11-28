## ADDED Requirements

### Requirement: Settings show the available value controls

The Audio tab SHALL show the value role as inactive for the device rows when JACK routing is unavailable. Its hint SHALL explain why. Other available rows SHALL still show the value control. Ordinary MIDI value rows SHALL name E2 after SMC-PAD input and the keys after keyboard input. The screen SHALL NOT name an unavailable encoder as an active control.

#### Scenario: Settings hints follow the input and row
- **WHEN** the owner selects an Audio device or value row and a MIDI value row at 80×26 and 120×40
- **THEN** the screen explains the unavailable Audio device rows and names the current control on the editable rows
- **AND** MIDI value rows name E2 after a turn and J/L after a key

### Requirement: The output take names the next STOP action

The output take SHALL name only the current STOP action without the panel: stop preview, pause A1, or end recording. The screen SHALL show when the requested save waits for the pause. With the panel open, it SHALL name the two-press stop of all sound and save of the take. After the first press, it SHALL show how to complete or cancel it. Keyboard recording controls SHALL stay.

#### Scenario: The output take distinguishes ordinary STOP and Panic
- **WHEN** an output take runs with an active preview and A1 at both supported terminal sizes
- **THEN** the hint names only the next STOP action with the panel closed
- **AND** with the panel open the hint describes the two STOP presses and the cancel path after the first press
