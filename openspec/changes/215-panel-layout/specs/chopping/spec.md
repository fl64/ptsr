## MODIFIED Requirements

### Requirement: Chopping in time

Cut here and the M key SHALL cut at the stationary edit cursor during playback and while stopped. The moving playhead SHALL NOT select the cut position. A cut SHALL preserve the edit cursor and keep active preview playback running. Cell availability SHALL use the same edit cursor and cut limits as the action.

#### Scenario: Cut while playing
- **WHEN** preview playback runs past the stationary edit cursor and the player presses Cut here or M
- **THEN** the new cut appears at the edit cursor
- **AND** the cursor stays in place and playback continues

#### Scenario: Cut availability follows the stationary cursor
- **WHEN** playback passes a valid cut position but the edit cursor stands on an existing cut or the sample boundary
- **THEN** Cut here stays inactive
- **AND** a press changes no cut and playback continues

### Requirement: Snap to hits

With hit snapping active, Cut here and M SHALL place a cut at the nearest hit within 90 ms of the stationary edit cursor. The moving playhead SHALL NOT select that hit. With hit snapping inactive, the cut SHALL use the edit cursor position.

#### Scenario: Cut slightly off the hit
- **WHEN** preview plays, hit snapping is active, and the edit cursor stands 40 ms after a hit
- **THEN** Cut here or M places the cut on that hit and shows "marker snapped to hit"
- **AND** with hit snapping inactive, the cut uses the edit cursor without a snap notice
