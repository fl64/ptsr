## MODIFIED Requirements

### Requirement: Input exceptions stay explicit

The controller-only steps SHALL be PAD BANK selection, its status mark, panel page navigation and the fixed SMC-PAD recovery entry. The keyboard-only operations SHALL be `pad.rename`, `browser.filter`, a typed new-project name, keymap edits and normal binding changes. A date-named project SHALL have a controller route. MIDI learn SHALL NOT offer `app.quit`. No other exception SHALL enter the inventory without an owner decision.

#### Scenario: Text entry keeps its exceptions
- **WHEN** the reach inventory examines pad naming, file filtering, a typed new-project name, keymap edits and quit
- **THEN** it marks only the four text operations as keyboard-only
- **AND** MIDI learn does not offer `app.quit`

### Requirement: Binding changes are keyboard-only exceptions

F10 Learn and normal binding changes in F12 MIDI SHALL start and save from the keyboard. The controller SHALL select the control to bind or cancel with P1. The fixed recovery route MAY restore the SMC-PAD profile from the device.

#### Scenario: Binding changes are keyboard only
- **WHEN** the reach inventory examines F10 Learn, learn and forget in F12 MIDI, reset to profile in Settings and the SMC-PAD layout update
- **THEN** it marks them as keyboard-only binding changes
- **AND** no panel view shows learn, learn control or forget control

## ADDED Requirements

### Requirement: SMC-PAD can restore its map from an idle screen

An idle work screen SHALL show the fixed recovery entry on P4 of the second pad layer. This entry SHALL work before the app reads the owner's bindings or uses the USB hold status. It SHALL open a question without playing a pad, changing the map or leaving the screen. It SHALL NOT override P4 in another mode.

#### Scenario: A saved map cannot remove the recovery entry
- **WHEN** the owner replaces the command cells and arrows, then presses second-layer P4 on an idle work screen
- **THEN** the recovery question opens without a pad hit or map change
- **AND** the entry works when Hold panel is off, on or unavailable

#### Scenario: Other modes keep the meaning of P4
- **WHEN** the owner presses P4 in a question, picker or Assign
- **THEN** that mode keeps its existing P4 action and recovery does not open

### Requirement: Recovery requires a separate pad press

The recovery question SHALL accept P1 and P4 from either pad layer of the originating Master. After a release, P4 SHALL restore its profile. P1 SHALL keep the current map. Other devices SHALL NOT answer. The keyboard SHALL still answer. Disconnect SHALL close the question. A failed save SHALL keep the map and question.

#### Scenario: Recovery keeps the map until a new press
- **WHEN** an owner opens recovery, repeats a press without releasing P4 and sends a second device's answer
- **THEN** the map and question stay unchanged
- **AND** a press of P4 after release saves only the SMC-PAD defaults
- **AND** a separate run with P1 keeps the map and the screen
