## MODIFIED Requirements

### Requirement: A1 has one active edit mode

One press of the setup key SHALL open Setup over Step Edit. Setup SHALL own the field and value keys until it closes. Closing Setup SHALL restore the editor with its bank, pad, pads mode and step. If a shorter loop removes the step, the cursor SHALL move to the last step. Hidden hits SHALL remain stored. Back SHALL close the visible question, Help or the active mode first. On a value field of the setup line, Enter SHALL end the setup focus. During count-in, a Step Edit request SHALL keep the wait notice.

#### Scenario: Step Edit and Setup stay in order

- **WHEN** the owner opens Setup from Step Edit, changes record quantize and returns with Back
- **THEN** the editor selects the same row and step, and stored hits keep their timing
- **AND** Back closes a question or Help before closing Setup
- **AND** Enter on a value field of the setup line ends the setup focus

### Requirement: Setup line shows the pattern settings

A setup line on the Pattern screen SHALL show bars, tempo, view grid, record quantize and strength, metronome and `count-in 1 bar`.
A tap of the setup key SHALL focus the editable fields. The SMC-PAD knobs SHALL change their fields directly in either view.
At 80x26 and 120x40, the line SHALL fit or end with `…` at a word boundary.

#### Scenario: Setup line shows the current settings
- **WHEN** the owner changes bars, quantize or tempo through the current setup routes from the keyboard and the SMC-PAD
- **THEN** the setup line shows the new values and `count-in 1 bar`
- **AND** a focused field shows its value and the controls to change it or go back
