## ADDED Requirements

### Requirement: Saved pad reverse setting

Format 5 SHALL save the per-pad `reverse` boolean, absent as false. Loading SHALL refuse a non-boolean value with the existing refusal and read protection. Older files SHALL load with reverse off and play as before.

#### Scenario: Reverse survives restart
- **WHEN** a project and a scratch session save reverse pads and reverse loop pads, then restart
- **THEN** each pad has the same reverse and loop values

#### Scenario: A file without reverse plays forward
- **WHEN** a format 5 file without reverse fields loads
- **THEN** every pad has reverse off
