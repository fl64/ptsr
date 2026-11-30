## ADDED Requirements

### Requirement: Assign names the available controls

The Assign line SHALL show Apply and Cancel at 80×26 and 120×40. For keyboard input, it SHALL name Enter and Esc. For SMC-PAD input, it SHALL name P4 and P1. If the panel is hidden, it SHALL show a PAD BANK hold when that shortcut is available. Otherwise, it SHALL show two presses in pad bank 2. If the target menu is visible, it SHALL show P1 Back to targets instead of Apply and Cancel.

#### Scenario: Assign hints name the active panel route
- **WHEN** the owner opens Assign and uses the keyboard or SMC-PAD with the panel hidden
- **THEN** the line shows the Apply and Cancel route for that input at both screen sizes
- **AND** the SMC-PAD line shows the hold or the two presses in pad bank 2 as applicable

#### Scenario: Assign menu names the way back to targets
- **WHEN** the owner opens the Assign menu with SMC-PAD
- **THEN** the line names P1 Back to targets
- **AND** P1 restores the target panel and its Apply and Cancel controls without a change to the plan

### Requirement: The save recovery line names direct answers

The exit save recovery line SHALL show the same answers as the question. For SMC-PAD input, it SHALL show P4 Retry Save and P1 Back without a PAD BANK hold. For keyboard input, it SHALL show Enter and Esc.

#### Scenario: Exit save recovery line names its direct answers
- **WHEN** exit save recovery is visible after keyboard or SMC-PAD input
- **THEN** the line names the applicable controls at 80×26 and 120×40
- **AND** the SMC-PAD line does not ask for a PAD BANK hold
