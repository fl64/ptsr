## ADDED Requirements

### Requirement: Files shows its current task first

The Files keyboard help SHALL put the current file task before idle Pattern controls. With the default keymap, the Files group SHALL show selection, preview and filter at 80x26 and 120x40. When a file is in hand, the `IN HAND` group SHALL show the target and return controls first. An active Pattern pass SHALL keep its controls first.

#### Scenario: Files keeps its controls in a narrow terminal
- **WHEN** the owner opens Files at 80x26 or 120x40 with or without kitty keys
- **THEN** the Files controls come first and show how to select, preview and filter
- **AND** the Help shortcut stays visible

#### Scenario: Files in hand puts the placement controls first
- **WHEN** the owner takes a file and the Pattern pass is idle
- **THEN** the first help group names the target and the route to put the file back
