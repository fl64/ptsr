## ADDED Requirements

### Requirement: Save explicit MIDI binding edits before use

The app SHALL save an explicit MIDI binding edit before it changes the active bindings. This rule applies to learn, each step of a run, clear, reset and layout review. An error SHALL keep the old file and active bindings. The app SHALL report the error and let the owner retry or cancel. A failed run step SHALL keep its position and earlier saved steps. The editor SHALL NOT write to the controller.

#### Scenario: Failed binding save keeps the active map
- **WHEN** the owner confirms a MIDI binding edit and the user file cannot be replaced
- **THEN** the file and the active map stay the same and the app reports a save failure
- **AND** the owner can retry after the problem is gone or cancel without a map change
- **AND** a successful retry takes effect without a restart and stays saved

### Requirement: Save profile reset in one file update

The app SHALL save the reset map and its device record in one update to the user file.

#### Scenario: Failed reset keeps the map and device record
- **WHEN** the owner confirms a reset and the user file cannot be replaced
- **THEN** the old file, active bindings and seeded device list stay the same
- **AND** a successful retry saves both sections and replaces the selected profile only
