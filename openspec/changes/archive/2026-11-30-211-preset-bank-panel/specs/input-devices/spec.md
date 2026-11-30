## ADDED Requirements

### Requirement: Preset 3 uses its own encoder records

The USB setup SHALL accept preset 3 and preset 5. It SHALL update only the 16 measured encoder records in the selected slot. A slot change during setup SHALL stop the writes and restore the original slot. Preset 5 SHALL keep its hold and release behavior.

#### Scenario: Preset three configures only its encoders
- **WHEN** the owner connects preset 3 with the measured encoder records
- **THEN** setup verifies 16 relative encoders in preset 3 and preserves all other bytes
- **AND** a second setup with the same records makes no writes

#### Scenario: Switching supported presets restores the original slot
- **WHEN** the owner switches from preset 3 to preset 5 during a partial setup
- **THEN** setup restores the original bytes of preset 3 and preserves preset 5
