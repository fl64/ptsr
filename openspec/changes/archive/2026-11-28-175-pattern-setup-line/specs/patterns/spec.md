## MODIFIED Requirements

### Requirement: Change pattern settings without a step editor

The setup line of the Pattern screen SHALL expose bars, quantize and strength. Focus on the setup line without a pattern SHALL create an empty default pattern. Bars SHALL clamp to 1–64 while recording is Idle. Quantize SHALL use all existing grids and strength steps of 10. Grid and strength changes SHALL apply to later captured rows only. Count-in and Finishing SHALL refuse setting edits.

#### Scenario: Set loop length before recording
- **WHEN** the owner moves the focus to the setup line without a pattern, changes bars and reaches both length limits
- **THEN** an empty pattern uses the chosen length, values clamp at 1 and 64, without a TOML edit
- **AND** recording phases refuse length changes without changing hidden rows

#### Scenario: Change the recording grid without changing the raw take
- **WHEN** the owner changes among every quantize grid and strength 0, 50 and 100 during recording
- **THEN** later captured rows follow those settings and earlier rows keep their saved ticks
- **AND** CountIn and Finishing refuse those edits with the actual phase as the reason

### Requirement: A1 has one active edit mode

Step Edit and the setup focus SHALL be active one at a time. A request for one over the other SHALL name the active mode and keep the current cursor, bank and selected event. Back SHALL close the visible question, Help or the active mode first. On a value field of the setup line, Enter SHALL end the setup focus. During count-in, a Step Edit request SHALL keep the wait notice.

#### Scenario: Step Edit and Setup stay in order

- **WHEN** the owner tries to start one mode while the other is active with a key or SMC-PAD
- **THEN** the active mode stays visible and the notice names it
- **AND** Back over a question or Help returns to that mode before it can end the mode itself
- **AND** Enter on a value field of the setup line ends the setup focus
