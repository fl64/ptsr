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
- **THEN** Cut here or M places the cut on that hit and reports "marker snapped to hit"
- **AND** with hit snapping inactive, the cut uses the edit cursor without a snap notice

### Requirement: Chop pad line is display only

The pad line SHALL only display the position of the sounding pad. Drawing SHALL NOT add hits or previews, change sound, move the edit cursor or change hit-driven slice selection. Cut here and M SHALL use the stationary edit cursor, independent of the pad and preview playback positions. Space, transport, previews and assignment SHALL keep their existing behavior.

#### Scenario: Chop pad line keeps transport and edits unchanged
- **WHEN** a linked pad sounds on Chop and the player moves the cursor, presses M or uses Space
- **THEN** Cut here and M use the stationary edit cursor without following either playback line
- **AND** Space preview, bare slice previews and assignment previews keep their playback line behavior
