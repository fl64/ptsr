## ADDED Requirements

### Requirement: Hints are a control and two words

The hint line under the help groups SHALL have at most 5 items. Each item SHALL be a control and at most 2 words. Items SHALL be separated by `·`. Names and numbers SHALL NOT count as words.

#### Scenario: Hints are a control and two words
- **WHEN** the owner opens each screen and each mode with the keyboard at 80x26 and at 120x40
- **THEN** each hint item is a control and at most 2 words, and the line has at most 5 items

### Requirement: Notices are short

A notice SHALL have at most 8 words. Names in quotes, file names, pad names and numbers SHALL NOT count. A notice about more than 4 items SHALL give their count and the first and last item, not a list. A notice SHALL fit one row at 80 columns.

#### Scenario: A notice has at most eight words
- **WHEN** any action makes a notice
- **THEN** the notice has at most 8 words

#### Scenario: A long result gives a count
- **WHEN** the owner places 16 slices on pads in order
- **THEN** the notice gives the count of placed slices, the first and the last pad and the undo control, and does not list each slice

### Requirement: SMC-PAD texts name no keyboard keys

After an SMC-PAD input, the hint line, the mode line, notices, question answers and mode texts SHALL NOT name a keyboard key. F1 SHALL keep both devices.

#### Scenario: The SMC-PAD walk shows no keyboard names
- **WHEN** the owner enters each screen and mode with the SMC-PAD at 80x26 and at 120x40
- **THEN** no text outside F1 names `Ctrl`, `Alt`, `Shift+`, `Esc`, `Enter`, `Tab`, `Backspace`, `PgUp`, `PgDn` or an F key

### Requirement: One undo word source

Each text that names the undo control SHALL take it from one source in the words of the last input device. After an SMC-PAD input it SHALL be `P2 undo`. After a key it SHALL be the key of the undo action.

#### Scenario: Undo after an SMC-PAD cut names P2
- **WHEN** the owner cuts a slice with the SMC-PAD
- **THEN** the notice names `P2 undo` and no keyboard key

### Requirement: Chop names the real cells

The SMC-PAD words for a Chop panel action SHALL come from the cell that does the action on the open panel. A text SHALL NOT name a fixed pad number for a panel action.

#### Scenario: Chop names the real cells
- **WHEN** the owner opens Chop with slices after an SMC-PAD input
- **THEN** the words for `to pads` and `by hand` name the cells that do these actions on the Chop panel

### Requirement: F1 THIS SCREEN is short

F1 THIS SCREEN SHALL show at most 12 rows for each screen with its details closed. A step SHALL have at most 5 words. A recipe title SHALL have at most 3 words. A missing key SHALL show as empty, not as `none`.

#### Scenario: THIS SCREEN fits
- **WHEN** the owner opens F1 THIS SCREEN on each screen at 120x40
- **THEN** the page has at most 12 rows, each step has at most 5 words and no row says `none`

## MODIFIED Requirements

### Requirement: Hints follow the last input device

The hint lines, the mode line, notices, question answer rows and mode texts SHALL use the words of the last input device. After an SMC-PAD press, hit or knob turn, they SHALL name device pads, buttons and knobs that work through current production dispatch. A device pad SHALL be spelled `P<n>`. After a key, they SHALL name keys as now. A release SHALL NOT change the device. A change of device SHALL redraw these texts at once. F1 SHALL keep both inputs. A question SHALL keep its target and safety text.

#### Scenario: SMC-PAD input switches hints to controller words
- **WHEN** the owner takes a file with the SMC-PAD
- **THEN** the hints and the in-hand text name pad hits and P1 cancel, and name no arrow keys or Enter

#### Scenario: A key switches hints back
- **WHEN** after an SMC-PAD input the owner presses a keyboard key on Pads
- **THEN** the hints name keys again

#### Scenario: A question changes answer words with the device
- **WHEN** a question shows after a keyboard input and the owner then turns an SMC-PAD knob
- **THEN** the answer row names P1 and P4, and the question and its target stay

### Requirement: First steps hint
The system SHALL, while no pad holds a sample, say on the pads screen how to put one there; short-lived messages (a controller connects, audio is unavailable) do not remove the hint — it is back as soon as the message is gone.

#### Scenario: Empty session
- **WHEN** the program starts with no samples on pads and there is no other message
- **THEN** the hint line says "F6 files · Enter take · pad place"

#### Scenario: A message passes
- **WHEN** no pad holds a sample, the program shows "MIDI connected" and the message fades out
- **THEN** the first-steps hint is on the pads screen again

#### Scenario: Done with the hint
- **WHEN** the first pad gets a sample
- **THEN** the hint is not shown anymore

### Requirement: F1 opens on the tasks of the current screen

F1 SHALL open on the `THIS SCREEN` tab. The tab SHALL list the tasks of the current screen and mode as short recipes of one to three lines. Only the selected recipe SHALL show its steps. The other recipes SHALL show their titles. Each recipe SHALL name its controls in the order of use. The recipes SHALL use the effective bindings. A recipe SHALL NOT name a removed or rebound key. The Pattern screen SHALL have the recipes "Record a beat", "Write steps", "Change one hit", "Erase a pad", "Bars, tempo, grid" and "Undo".

#### Scenario: F1 opens on the tasks of the current screen
- **WHEN** the owner presses F1 on Pads, Chop, Files, FX, Settings and the Pattern screen
- **THEN** each F1 opens on `THIS SCREEN` with the recipes of that screen and mode
- **AND** the Pattern screen shows the six Pattern recipes in their order

#### Scenario: Recipes follow the effective bindings
- **WHEN** the owner keymap removes the record key and binds it to another key
- **THEN** the "Record a beat" recipe names the new key
- **AND** no recipe names the removed key

### Requirement: Recipes name the controls of the last input

After an SMC-PAD input, the recipes SHALL name the SMC-PAD controls of each step: pads, buttons, knobs and panel cells with their printed numbers. After a key input, the recipes SHALL name the keys. A step without a controller path SHALL name the key and say that it needs the keyboard.

#### Scenario: Recipes name SMC-PAD controls after a controller input
- **WHEN** the owner turns an SMC-PAD knob and then opens F1 on the Pattern screen
- **THEN** "Record a beat" names RECORD and the pads, and "Bars, tempo, grid" names the knobs
- **AND** after a key press the same recipes name the keys
