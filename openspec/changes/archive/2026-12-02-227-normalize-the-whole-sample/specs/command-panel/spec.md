## MODIFIED Requirements

### Requirement: Pad tools use the selected pad

On Pads, Peak -1 dB SHALL use the sample of the selected pad and the same rules as Chop normalization. It SHALL name the number of affected pads, preserve pad volumes and source data, and create one undo step. An empty or unavailable selection SHALL disable the cell. Ctrl+G on Pads SHALL run the same action. The existing Chop shortcut and custom action SHALL retain their behavior.

#### Scenario: Peak adjustment follows the selected pad
- **WHEN** the player selects a loaded slice pad while a pad of another file is loaded and presses Peak -1 dB
- **THEN** only the pads of the selected pad's sample receive the sound gain
- **AND** one Undo restores their gain and their volume controls and source data stay intact

#### Scenario: Empty pads cannot change the peak
- **WHEN** the player selects an empty pad and presses Peak -1 dB or Ctrl+G
- **THEN** no gain changes and the screen asks for a loaded slice pad
