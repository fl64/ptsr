## ADDED Requirements

### Requirement: Loop settings move with the pad

Copy, swap, Undo and Redo SHALL carry `loop`, `xfade` and the saved hold with the other pad sound settings. File assignment and clear SHALL keep the loop settings of the target pad.

#### Scenario: Swap moves the loop settings
- **WHEN** the owner swaps a gate loop pad with 40 ms `xfade` and a one-shot pad without loop, then undoes the swap
- **THEN** the loop settings follow the sound after the swap and return after the undo
