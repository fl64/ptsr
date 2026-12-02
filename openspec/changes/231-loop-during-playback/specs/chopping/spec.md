## MODIFIED Requirements

### Requirement: Loop the play
`Alt+O` SHALL toggle Chop looping, with its state next to the play mode in help (`loop: on`).
Chop SHALL open with looping off.
With looping on, `Space` SHALL repeat the play-mode span (to the end, to the cut, the slice) from its start until `Space` stops it.
With looping off, `Space` SHALL play once as before.
During an active preview, Loop On SHALL repeat the current play-mode span from the next turn. Loop Off SHALL let the current turn end. Neither change SHALL restart the current turn. When the preview is idle, changing Loop SHALL leave the preview silent until Play.

#### Scenario: The slice over and over
- **WHEN** the play mode is "slice", the loop is on, the cursor stands in slice 3 and the owner presses `Space` and waits three times the length of slice 3
- **THEN** slice 3 plays three times in a row and goes on

#### Scenario: Space stops the loop
- **WHEN** the loop plays and the owner presses `Space`
- **THEN** the sound stops

#### Scenario: Loop starts and ends during Chop playback
- **WHEN** the owner starts a Chop preview with Loop Off and enables Loop while the preview plays
- **THEN** the current turn continues and the chosen span repeats
- **AND** disabling Loop lets the current turn end
- **AND** Stop ends the preview when Loop is still on
