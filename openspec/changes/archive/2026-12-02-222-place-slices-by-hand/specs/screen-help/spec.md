## MODIFIED Requirements

### Requirement: Assign names the available controls

The Assign line SHALL show Apply and Cancel at both terminal sizes for a placement in order. A placement by hand has nothing to apply, so its line SHALL show only `place off`. Keyboard hints SHALL name Enter and Esc. SMC-PAD hints SHALL name P4 and P1, with the applicable hold or reveal route. In the placement menu, hints SHALL name the current return control. A saved binding SHALL keep its actual action. Help SHALL name LEFT for Screens and P3 for Redo.

#### Scenario: Assign hints name the active panel route
- **WHEN** the owner opens Assign and uses the keyboard or SMC-PAD with the panel hidden
- **THEN** in order, the line shows the Apply and Cancel route for that input at both screen sizes
- **AND** by hand, the line shows the `place off` route
- **AND** the SMC-PAD line shows the hold or the two presses in pad bank 2 as applicable

#### Scenario: Assign menu names the way back to targets
- **WHEN** the owner presses LEFT to open Screens over Assign with the command panel visible
- **THEN** the line names the available return route for the last input device
- **AND** that control restores To pads and its Apply and Cancel controls without changing the plan
- **AND** factory hints name P1 or Esc, while a saved P1 with another action names reopening PAD BANK when available, or Esc otherwise
