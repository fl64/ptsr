## ADDED Requirements

### Requirement: Saved pad loop settings

Format 5 SHALL save the per-pad `loop` boolean, absent as false, and `xfade_ms` from 0 to 1000, absent as 10. It SHALL save hold from 0 to 30000 ms or `no end`. Loading SHALL refuse values outside these ranges with the existing refusal and read protection. Older files SHALL load with loop off and play as before.

#### Scenario: Loop settings survive restart
- **WHEN** a project and a scratch session save loop pads with custom `xfade`, a 20 s hold and a `no end` hold, then restart
- **THEN** each pad has the same loop, `xfade` and hold values

#### Scenario: A file without loop fields plays as before
- **WHEN** a format 5 file without loop fields loads
- **THEN** every pad has loop off, `xfade` 10 ms and its saved hold
