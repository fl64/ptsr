## MODIFIED Requirements

### Requirement: Pad edit knobs follow the screen rows

On Pads and in pad edit, bank 1 knob 1 SHALL select the next or previous pad of the open bank without sound. It SHALL stop at the first and the last pad.
A pad edit page SHALL have at most four values. On Pads and in pad edit, bank 1 knobs 7, 5, 3 and 6 SHALL change the first to fourth value of the current page.
Knobs 2 and 4 and a knob without a value SHALL have no role. LEFT and RIGHT SHALL select the page in pad edit.

#### Scenario: Pad knobs act only in pad edit
- **WHEN** the owner turns bank 1 knobs 7, 5, 3 and 6 on Pads without pad edit
- **THEN** the knobs change the values of the current page of the selected pad
- **AND** knobs 2 and 4 change nothing

#### Scenario: Pad edit knobs follow the screen rows
- **WHEN** the owner opens pad edit, selects each page with LEFT or RIGHT and turns knobs 7, 5, 3 and 6
- **THEN** the knobs change the page values in screen order from top to bottom
- **AND** knobs 2 and 4 and a knob without a value change nothing

#### Scenario: Knob 1 selects a pad without sound
- **WHEN** the owner turns bank 1 knob 1 on Pads and in pad edit
- **THEN** the next or previous pad of the open bank becomes the selected pad and no pad plays
- **AND** the selection stops at pad 1 and pad 16

### Requirement: Help has a controller route

The help cell of the screens view SHALL open Controller Help on each view. While Help
shows, LEFT and RIGHT SHALL select its tabs. Cells 9 and 10 SHALL scroll or move the
selected control. Device pad 1 SHALL close Help. While Help shows, only knob 1 (recipe selection) and knob 8 (master volume) SHALL act. A Help cell or a knob turn SHALL leave the screen behind Help in place. F1 and the keyboard Help paths SHALL retain their results.

#### Scenario: Help cells navigate without acting behind Help
- **WHEN** the owner opens Help from the panel, uses LEFT, RIGHT, cells 9 and 10 and then device pad 1
- **THEN** only the Help tab, scroll position or selected controller control changes before Help closes
- **AND** the screen and its selected value remain unchanged

#### Scenario: Knobs change nothing behind Help
- **WHEN** the owner opens Help on each screen and turns bank 1 knobs 2–7 and bank 2 knobs 1–7
- **THEN** no value, selection, page or position behind Help changes
- **AND** knob 8 still changes master volume

## ADDED Requirements

### Requirement: A knob without a role shows no name

The SMC-PAD knob strip and Controller Help SHALL show `-` for a knob without a role on the current screen or mode. They SHALL NOT name a role that the program does not have.

#### Scenario: A knob without a role shows no name
- **WHEN** the owner opens the pattern setup and each screen with an SMC-PAD connected
- **THEN** every knob without a role shows `-`
- **AND** no knob shows `swing`
