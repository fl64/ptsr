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

### Requirement: Remove all cuts

Chop SHALL have `Clear cuts` on Sample P8 and on the `Delete` key. It SHALL be grey while the chop has no cut. When cuts made by hand would go, a press SHALL ask «Remove N cuts?». P4 is yes and P1 is no. Cuts made by the program SHALL go without a question. After it, the chop SHALL have one slice. Pads linked to the old slices SHALL keep their sound, as after `equal parts`. A notice SHALL say «N cuts removed · P2 undo brings them back».

#### Scenario: Remove all cuts asks and can be undone
- **WHEN** the chop has 6 cuts made by hand and the owner presses `Clear cuts` and answers yes
- **THEN** the chop has one slice and a notice says «6 cuts removed · P2 undo brings them back»
- **AND** one undo brings back the 6 cuts

#### Scenario: The Delete key removes all cuts
- **WHEN** the chop has cuts by hits only and the owner presses Delete on Chop
- **THEN** the chop has one slice without a question

### Requirement: Fewer hits acts on Chop

`fewer hits` SHALL be a Sample cell on device pad P6. It SHALL act as Shift+H. It SHALL be grey only while the chop is cut by hits at −6 dB. On a chop without a cut by hits it SHALL act as the first Shift+H and cut by hits at −6 dB.

#### Scenario: Fewer hits from Chop
- **WHEN** the chop is cut by hits at −20 dB and the owner presses `fewer hits` on Chop
- **THEN** the chop is cut by hits at a higher threshold with fewer slices

#### Scenario: Fewer hits at −6 dB is grey
- **WHEN** the chop is cut by hits at −6 dB and the owner holds PAD BANK on Chop
- **THEN** `fewer hits` is grey and a press says «by hits stays at -6 dB»
