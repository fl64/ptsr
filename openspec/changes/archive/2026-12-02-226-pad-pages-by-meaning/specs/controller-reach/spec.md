## MODIFIED Requirements

### Requirement: Both inputs reach the pad sound shape

The keyboard SHALL reach TONE and HIT through the current page cycle and use the normal parameter controls. SMC-PAD SHALL show a `hit` page action on P14 of the pad edit panel. TONE and HIT SHALL show the row encoders, the current values and the way back after release of PAD BANK.

#### Scenario: Keyboard and raw controller events change the same sound shape

- **WHEN** the owner opens TONE or HIT and changes their values by either input
- **THEN** both routes change the same pad settings
- **AND** the screen shows the settings and how to return to the pad grid

### Requirement: Both inputs have a one-cent tuning step

A coarse Fine tune step SHALL change five cents. The keyboard SHALL use Shift for one cent. SMC-PAD SHALL use E6 on TONE with a verified PAD BANK hold for one cent. E6 SHALL use one-cent steps when PAD BANK hold is off or unavailable. A learned fine control SHALL select one-cent steps for its device.

#### Scenario: The controller can tune one cent with or without a hold shortcut

- **WHEN** the owner turns E6 on TONE during a verified PAD BANK hold or with the hold shortcut off
- **THEN** each detent changes Fine tune by one cent
- **AND** the hint shows the available route and the value remains visible after release
