## ADDED Requirements

### Requirement: Files shows its current task first

The Files keyboard help SHALL put the current file task before idle Pattern controls. With the default keymap, the Files group SHALL show selection, preview and filter at 80x26 and 120x40. When a file is in hand, the `IN HAND` group SHALL show the target and return controls first. An active Pattern pass or erase mode SHALL keep its controls first. With no file in hand, a visible warning about a newer Undo step SHALL put Pattern controls first.

#### Scenario: Files keeps its controls in a narrow terminal
- **WHEN** the owner opens Files at 80x26 or 120x40 with or without kitty keys while no Pattern pass, erase mode or Undo warning is active
- **THEN** the Files controls come first and show how to select, preview and filter
- **AND** the Help shortcut stays visible

#### Scenario: Files in hand puts the placement controls first
- **WHEN** the owner takes a file with no active Pattern pass or erase mode
- **THEN** the first help group names the target and the route to put the file back

#### Scenario: The Pattern pass keeps its controls first on Files
- **WHEN** the owner opens Files during count-in, recording or finish
- **THEN** the first help group names the current recording control or wait step

#### Scenario: Files keeps Pattern recovery controls while the warning shows
- **WHEN** the owner tries to undo a Pattern pass from Files and a newer edit blocks Undo
- **THEN** Pattern controls come first while the warning shows
- **AND** Files controls come first when the warning no longer shows
- **AND** if a file is in hand, the placement and return controls stay first
