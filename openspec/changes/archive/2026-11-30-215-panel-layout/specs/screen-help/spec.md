## MODIFIED Requirements

### Requirement: Assign names the available controls

The Assign line SHALL show Apply and Cancel at both terminal sizes. Keyboard hints SHALL name Enter and Esc. SMC-PAD hints SHALL name P4 and P1, with the applicable hold or reveal route. In the placement menu, hints SHALL name the current return control. A saved binding SHALL keep its actual action. Help SHALL name LEFT for Screens and P3 for Redo.

#### Scenario: Assign hints name the active panel route
- **WHEN** the owner opens Assign and uses the keyboard or SMC-PAD with the panel hidden
- **THEN** the line shows the Apply and Cancel route for that input at both screen sizes
- **AND** the SMC-PAD line shows the hold or the two presses in pad bank 2 as applicable

#### Scenario: Assign menu names the way back to targets
- **WHEN** the owner presses LEFT to open Screens over Assign with the command panel visible
- **THEN** the line names the available return route for the last input device
- **AND** that control restores To pads and its Apply and Cancel controls without changing the plan
- **AND** factory hints name P1 or Esc, while a saved P1 with another action names reopening PAD BANK when available, or Esc otherwise

### Requirement: Panel answers show the active question

A visible question SHALL name the SMC-PAD P1 No and P4 Yes paths when the device is connected. The question SHALL retain its current target and keyboard answers. The panel SHALL not advertise PLAY or STOP as confirmation. A controller answer SHALL close the question with its normal success or cancellation notice.

#### Scenario: Question shows both controller answers
- **WHEN** a replacement question opens while the SMC-PAD is connected and the panel is hidden or visible
- **THEN** the question shows P1 No and P4 Yes beside its keyboard answers
- **AND** a PLAY or STOP tap leaves the question visible with the same target
