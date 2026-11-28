## ADDED Requirements

### Requirement: SMC-PAD pads follow the Step Edit pads mode

In Step Edit, the 16 SMC-PAD playing pads SHALL follow the pads mode with the same pad numbers as the screen.
The hit velocity SHALL become the step velocity. Knob 1 SHALL move the step in Step Edit.
The command panel SHALL keep Undo, Redo and Back for Step Edit.

#### Scenario: SMC-PAD pads write steps in Step Edit
- **WHEN** the owner enters Step Edit from the panel and hits SMC-PAD pads softly and hard, then turns knob 1
- **THEN** the hit pads add soft and loud steps in the selected row, and knob 1 moves the step
- **AND** panel Undo restores the last step and P1 Back ends Step Edit
