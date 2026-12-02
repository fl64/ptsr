## MODIFIED Requirements

### Requirement: One visible control operates the roll

Shift+N and device pad 7 of Pad and Pattern SHALL toggle Roll.
Within Roll, bank 1 knob 7 SHALL select the rate. Left/Right or J/L SHALL select the rate on the keyboard.
Other knobs and keys SHALL keep their ordinary roles.
The title SHALL show `ROLL`, the rate and the held pad names.
P7 `roll`, Esc and Shift+N SHALL end Roll. Exit SHALL restore the ordinary roles.

#### Scenario: Enter adjust and leave the roll
- **WHEN** the owner enters Roll from keyboard or SMC-PAD
- **THEN** the title shows the rate, the held pads and the exit, and the pad grid keeps its size
- **AND** it shows the playing-layer route
- **AND** exit ends the roll without stopping A1

#### Scenario: Saved owner roles survive the roll
- **WHEN** an owner with saved bindings enters and leaves Roll
- **THEN** its temporary rate role is explicit and the saved bindings remain unchanged

#### Scenario: Overlays keep the release
- **WHEN** Help or a question opens over held pads
- **THEN** releases end the relevant rolls without closing or answering the overlay

#### Scenario: Page knobs keep their roles in Roll
- **WHEN** Roll is on and the owner turns knob 5, which the knob strip names «decay»
- **THEN** the decay of the selected pad changes and the rate stays
- **AND** knob 7 still selects the rate
