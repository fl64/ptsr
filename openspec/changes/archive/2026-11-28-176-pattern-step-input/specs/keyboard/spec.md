## ADDED Requirements

### Requirement: Pattern screen keys use the right hand

On the Pattern screen, J/L SHALL move the step, I/K SHALL select the row and U/O SHALL move the bar page.
Y SHALL select a finer view and H a coarser view. Alt+B SHALL tap the tempo.
Backspace SHALL delete the hit at the cursor. Ctrl+Backspace SHALL ask to clear the selected row.
The keys SHALL follow owner bindings of their actions. Pad keys SHALL stay pads.

#### Scenario: Pattern screen keys act with the right hand
- **WHEN** the owner presses J, L, I, K, U, O, Y, H and Alt+B on the Pattern screen in both layouts
- **THEN** the step, the row, the bar page, the view and the tempo change as named
- **AND** no pad parameter, bank or pad sound changes

#### Scenario: Pattern screen keys follow owner bindings
- **WHEN** the owner moves `bank.next` to another key and sets `transport.tap` to `none`
- **THEN** the new key moves the bar page and Alt+B does not tap
- **AND** the help shows the effective keys

### Requirement: Old pattern keys name their new keys

Alt+E, Alt+N, Alt+Up, Alt+Down, Alt+Z and F7 SHALL keep their action for one release.
After the action, the notice row SHALL name the new key. A key that the owner's keymap binds SHALL show no notice.

#### Scenario: Old pattern keys act and name the new key
- **WHEN** the owner presses Alt+N, Alt+Up and F7 on the Pattern screen
- **THEN** each key does its old action
- **AND** the notice row names N, Y and Enter, unless the action shows its own result

#### Scenario: Owner bindings hide the moved-key notice
- **WHEN** the owner's keymap binds Alt+Up to `pattern.view_next` and the owner presses Alt+Up
- **THEN** the view changes and the notice row shows no moved-key text

### Requirement: Tab switches the Step Edit pads mode

In Step Edit on the Pattern screen, Tab SHALL switch between pads = steps and pads = sounds.
Outside Step Edit, Tab SHALL keep its current role. Tab SHALL work without the kitty keyboard protocol.

#### Scenario: Tab switches the pads mode in Step Edit
- **WHEN** the owner presses Tab twice in Step Edit, then leaves Step Edit and presses Tab
- **THEN** the mode changes to pads = sounds and back to pads = steps
- **AND** outside Step Edit, Tab does not change the pads mode

## MODIFIED Requirements

### Requirement: A1 correction has its own key in the overview

F5 SHALL keep opening the Pattern screen. Enter SHALL start and end Step Edit only while that screen is open.
F7 SHALL do the same for one release. F2 SHALL return to Pads and close Step Edit.
Unclaimed Esc SHALL close Step Edit before it closes the Pattern screen. Other screens SHALL keep their existing keys.

#### Scenario: Editor entry keys keep the overview route
- **WHEN** the owner presses F5, Enter, F7, Esc and F2 with absent, empty or playing A1
- **THEN** F5 opens the Pattern screen, Enter and F7 enter or leave Step Edit when permitted, and Esc closes the nearest mode
- **AND** F2 returns to Pads without creating A1 or stopping playback

### Requirement: A1 correction keys use contextual actions

In Step Edit, J/L and Left/Right SHALL select time cells. I/K SHALL select the row.
Up/Down SHALL select an event in a cell with several hits of the selected row.
Y/H, Alt+Up and Alt+Down SHALL change the view. U/O SHALL move the bar page.
Ctrl+Z and Ctrl+Y SHALL undo and redo. On ordinary Pads, pad parameter keys SHALL keep their roles.

#### Scenario: Correction keys change the target without changing a pad
- **WHEN** the owner uses step, row, event, view and page keys in Step Edit, then leaves it and uses the same keys
- **THEN** Step Edit selects its target without changing pad parameters or raw hits
- **AND** ordinary Pads keeps its pad actions and the Pattern screen uses its navigation

#### Scenario: Correction keys respect owner bindings and input owners
- **WHEN** the owner moves or disables a key, opens F1 or text, or holds an edit-layer key
- **THEN** effective bindings and input priority apply before Step Edit actions
- **AND** pad-block keys remain pads and Shift on a pad never becomes a command

### Requirement: Pattern view keys

Pads and the Pattern screen SHALL bind Alt+Up to `pattern.view_next` and Alt+Down to `pattern.view_prev`.
On the Pattern screen, Y and H SHALL do the same. A finer or coarser view SHALL stop at the ends.
The keys SHALL change only the view. Pad parameters, raw rows, history, dirty state and sound routing SHALL stay unchanged.
The keys SHALL work in both supported layouts and input protocols.

#### Scenario: Pattern view keys change only the view
- **WHEN** the owner presses Alt+Up and Alt+Down on Pads in extended and legacy input, then plays a pad in either layout
- **THEN** the view becomes finer or coarser and stops at 1/64 and 1/4
- **AND** raw rows, history and dirty state stay unchanged, and the pad press still plays its pad

#### Scenario: Overview view keys share the Pads division
- **WHEN** the owner changes the view on Pads, opens the Pattern screen and changes it again with Y and H
- **THEN** both screens show the same division and the view stops at 1/64 and 1/4
- **AND** neither change edits the pattern or pad parameters
