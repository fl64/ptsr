## ADDED Requirements

### Requirement: Preset 3 modes have a checked way back

On preset 3, each mode SHALL have a way back that a test walks with recorded raw MIDI through the shipped profile. The walk SHALL tap PAD BANK, read the label of P1, press P1 and tap PAD BANK again. A mode that ends by another control SHALL name that control in its mode line.

#### Scenario: Every mode on preset 3 has a way back on the latched panel

- **WHEN** the owner enters each mode in separate runs on preset 3 and taps PAD BANK
- **THEN** the panel shows P1 with a label
- **AND** P1 leaves the mode or closes its question or Help
- **AND** the next tap of PAD BANK returns to play

#### Scenario: A recorded pass has a way back on the latched panel

- **WHEN** the owner starts an A1 pass on preset 3
- **THEN** P1 cancels the count-in
- **AND** P1 closes erase and the pass goes on
- **AND** RECORD stops the pass that the mode line names

#### Scenario: A microphone take has a way back on the latched panel

- **WHEN** the owner records the microphone on preset 3 and taps PAD BANK
- **THEN** P1 shows `screens` and the take goes on
- **AND** the `rec mic` cell stops the take

### Requirement: PLAY and RECORD holds follow the shipped profile

A hold of PLAY SHALL toggle the metronome and a hold of RECORD SHALL record the microphone. A tap of PLAY SHALL run the play action only. A press of RECORD SHALL record nothing until the hold time passes. A test SHALL send these buttons as raw MIDI through the shipped SMC-PAD profile.

#### Scenario: PLAY hold toggles the metronome through the shipped profile

- **WHEN** the owner holds PLAY for the hold time and lets go
- **THEN** the metronome turns on and the transport does not start
- **AND** a tap of PLAY starts the transport and leaves the metronome alone

#### Scenario: RECORD hold records the microphone through the shipped profile

- **WHEN** the owner holds RECORD for the hold time
- **THEN** a microphone take starts
- **AND** the release of RECORD ends the take

### Requirement: Controller frames show the controller input

The screen catalogue SHALL hold frames that follow raw SMC-PAD input, with the preset-3 panel shown and released. In each frame the status line SHALL show the controller as the active input and the keyboard as inactive.

#### Scenario: Controller frames show the controller input

- **WHEN** the catalogue draws a mode after raw SMC-PAD input
- **THEN** the controller is the active input and the keyboard is inactive
