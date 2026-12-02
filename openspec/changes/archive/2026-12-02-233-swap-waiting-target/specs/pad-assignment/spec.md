## ADDED Requirements

### Requirement: A loading refusal keeps the swap source

A swap that refuses because a pad loads SHALL keep the source in hand and the current pad selection. A hit after the load SHALL retry the swap. The existing cancel control SHALL remain available.

#### Scenario: A swap can retry or cancel after a loading refusal
- **WHEN** the owner takes a source and hits a target while that pad loads
- **THEN** the screen keeps the source in hand and the previous selection
- **AND** the owner can hit the ready target to exchange the sounds or cancel the swap
