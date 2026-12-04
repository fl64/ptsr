## ADDED Requirements

### Requirement: Roll on a loop pad

Each Roll hit on a loop pad SHALL restart the loop from its region start. A Roll hit SHALL NOT toggle the loop. The release of the Roll hold SHALL stop the loop through the pad release.

#### Scenario: Roll restarts a loop and the release ends it
- **WHEN** Roll is on at 1/16 and the owner holds a one-shot loop pad for one bar, then releases it
- **THEN** the loop restarts on each 1/16 step and fades through the pad release after the release
