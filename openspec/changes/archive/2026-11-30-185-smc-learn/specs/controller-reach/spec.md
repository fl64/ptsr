## MODIFIED Requirements

### Requirement: Some controller routes use a shared path

Pad banks MAY use the Pads list. Tempo MAY use only Pattern transport. Pad and A1 commands MAY use their screen actions. Assign order MAY use the Chop menu. A Chop trim clear MAY use knobs 5 and 6 turned to the ends. An A1 pass undo MAY use the undo cell. The setup line values MAY use the Pattern knobs. A row clear MAY use `erase` and a hit on the pad of that row. SMC-PAD binding changes SHALL have a route in the fixed editor.

#### Scenario: Trim clear and A1 pass undo have controller routes
- **WHEN** the reach test checks `chop.region_clear` and `pattern.undo` without their panel cells
- **THEN** knobs 5 and 6 turned to the ends clear the trim, and the undo cell undoes the A1 pass

#### Scenario: Setup values and a row clear have controller routes
- **WHEN** the reach test checks `pattern.controls` and `pattern.row_delete` without a panel cell for either
- **THEN** knobs 3 to 7 change the setup values as the setup focus keys do
- **AND** `erase` with a hit on the pad of the selected row removes the hits of that row as one Undo step

### Requirement: Input exceptions stay explicit

The controller-only steps SHALL be PAD BANK selection, its status mark, panel page navigation and the fixed SMC-PAD recovery entry. The keyboard-only operations SHALL be pad naming, file filtering, a typed new-project name, keymap edits and binding changes outside the fixed editor. A date-named project SHALL have a controller route. MIDI Learn SHALL NOT offer `app.quit`.

#### Scenario: Text entry keeps its exceptions
- **WHEN** the reach inventory examines pad naming, file filtering, a typed new-project name, keymap edits and quit
- **THEN** it marks only the four text operations as keyboard-only
- **AND** MIDI learn does not offer `app.quit`

### Requirement: Binding changes are keyboard-only exceptions

F10 Learn and binding changes in normal F12 MIDI SHALL start and save from the keyboard. The controller SHALL select the control to bind or cancel with P1 on those routes. The fixed editor SHALL give SMC-PAD owners a controller route for binding edits. The recovery question MAY also restore the profile.

#### Scenario: Binding changes are keyboard only
- **WHEN** the reach inventory examines F10 Learn and normal F12 MIDI outside the fixed editor
- **THEN** it marks them as keyboard-only binding changes
- **AND** no panel view shows learn, learn control or forget control
