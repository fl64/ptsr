## ADDED Requirements

### Requirement: Loop changes during a preview

During an active preview, Loop On SHALL repeat the current play-mode span from the next turn. Loop Off SHALL let the current turn end. Neither change SHALL restart the current turn. When the preview is idle, changing Loop SHALL leave the preview silent until Play.

#### Scenario: Loop starts and ends during Chop playback
- **WHEN** the owner starts a Chop preview with Loop Off and enables Loop while the preview plays
- **THEN** the current turn continues and the chosen span repeats
- **AND** disabling Loop lets the current turn end
- **AND** Stop ends the preview when Loop is still on
