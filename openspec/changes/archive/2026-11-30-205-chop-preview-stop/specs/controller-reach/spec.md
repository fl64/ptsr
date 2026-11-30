## MODIFIED Requirements

### Requirement: SMC-PAD runs Panic with two STOP presses

With the SMC-PAD command panel open, two distinct STOP presses from its owner connection within 500 ms SHALL run Panic. The first press SHALL leave playback active. When a Chop preview can stop and it plays, one STOP SHALL stop that preview first and clear the Panic arm. An accepted Chop preview start SHALL also clear any earlier arm. The panel SHALL remain open. Panic SHALL require two new presses. Panel close, port disconnect, or expiry SHALL cancel the gesture. Ordinary STOP outside the panel SHALL keep its context action.

#### Scenario: Two STOP presses cut sound from the panel

- **WHEN** the owner opens the SMC-PAD panel with no active Chop preview and presses STOP twice within 500 ms
- **THEN** the first press arms Panic, and the second stops the sound without a question

#### Scenario: Panic needs two presses on one open panel

- **WHEN** the first press repeats, expires, comes from another connection, or the owner closes the panel before the next press
- **THEN** no Panic action completes
- **AND** ordinary STOP outside the panel keeps its context action

#### Scenario: Chop preview stops before two fresh Panic presses

- **WHEN** a Chop preview plays and the owner presses STOP with the panel open
- **THEN** the preview stops and Panic stays clear
- **AND** two new presses can run Panic, even before the audio thread reports the preview stop
- **AND** a repeat of the same held press cannot run Panic
