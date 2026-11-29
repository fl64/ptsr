## MODIFIED Requirements

### Requirement: Context buttons keep previews separate from transport

On Files and Chop, `play.context` SHALL start the selected preview only when no preview plays. It SHALL not stop or restart an active preview. `stop.context` SHALL stop that preview without starting it. On Files, STOP SHALL also cancel a pending preview load. With no preview, STOP MAY reset a paused transport but SHALL not start one. While the output recording runs and no preview or transport plays, STOP SHALL save the recording. These actions SHALL not answer a visible question.

#### Scenario: PLAY does not toggle an active preview
- **WHEN** a selected Files or Chop preview plays and the owner taps PLAY twice
- **THEN** the preview keeps playing after the second tap without a new start
- **AND** one STOP tap ends the preview without changing the transport state

#### Scenario: Preview buttons leave a question intact
- **WHEN** a replacement question is visible and PLAY or STOP arrives on Files or Chop
- **THEN** the applicable preview starts or stops without confirming the question
- **AND** its target and answer remain available

#### Scenario: STOP cancels a pending Files preview
- **WHEN** the owner taps STOP on Files before the selected preview finishes loading
- **THEN** that load cannot start a preview after STOP
- **AND** a later PLAY can request the selected file again

#### Scenario: STOP on Chop stops the preview before the recording
- **WHEN** the output recording runs and a Chop preview plays, and the owner taps STOP twice
- **THEN** the first tap stops the preview and the second tap saves the recording

#### Scenario: One STOP leaves the pattern playing in Chop

- **WHEN** the owner starts a Chop preview while a pattern plays, then presses context STOP
- **THEN** the preview stops on the first press
- **AND** the pattern continues and the Chop screen and cursor stay in place
