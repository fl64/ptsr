## MODIFIED Requirements

### Requirement: Assign names the available controls

The Assign line SHALL show Apply and Cancel at 80×26 and 120×40. For keyboard input, it SHALL name Enter and Esc. For SMC-PAD input, it SHALL name P4 and P1. If the panel is hidden, it SHALL show a PAD BANK hold when that shortcut is available. Otherwise, it SHALL show two presses in pad bank 2. With factory cells and the target menu visible, the line SHALL name P1 or Esc to return to targets instead of Apply and Cancel. If a saved P1 binding runs another action, the hint SHALL name reopening PAD BANK when the shortcut is available. Otherwise, it SHALL name Esc. Help SHALL describe LEFT to open Screens during placement and P3 to run Redo directly.

#### Scenario: Assign hints name the active panel route
- **WHEN** the owner opens Assign and uses the keyboard or SMC-PAD with the panel hidden
- **THEN** the line shows the Apply and Cancel route for that input at both screen sizes
- **AND** the SMC-PAD line shows the hold or the two presses in pad bank 2 as applicable

#### Scenario: Assign menu names the way back to targets
- **WHEN** the owner presses LEFT to open Screens over Assign with the command panel visible
- **THEN** the line names P1 or Esc to return to targets for the last input device
- **AND** that control restores To pads and its Apply and Cancel controls without changing the plan
