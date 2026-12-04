## ADDED Requirements

### Requirement: Reverse moves with the pad

Copy, swap, Undo and Redo SHALL carry `reverse` with the other pad sound settings. File assignment and clear SHALL keep the reverse setting of the target pad.

#### Scenario: Copy takes the reverse setting
- **WHEN** the owner copies a reverse pad to a forward pad, then undoes the copy
- **THEN** the target plays backward after the copy and forward after the undo
