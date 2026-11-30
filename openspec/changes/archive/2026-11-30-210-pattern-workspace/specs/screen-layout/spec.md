## MODIFIED Requirements

### Requirement: A1 overview fits bank sections at supported sizes

F5 SHALL open the Pattern screen with the title `F5 PATTERN`. It SHALL take the place of the pad grid and the pad inspector. It SHALL show the loop map near the header, above the beat numbers and pad rows. Below them it SHALL show the velocity lane, the detail line and the setup line. At 80x26 and 120x40, the safety warning, status and help SHALL stay visible. When the rows do not fit, the list SHALL keep the selected pad row visible and show the count of hidden rows.

#### Scenario: Overview keeps 16 rows and safety text visible
- **WHEN** the Pattern screen shows long pad and project names, a safety warning and many used rows at both terminal sizes
- **THEN** the header, the selected pad row, the lane, the detail and setup lines, the warning, status and help stay within the screen
- **AND** names clip without breaking a wide grapheme or changing the pad order

#### Scenario: Overview uses wide terminal space for names and steps
- **WHEN** the Pattern screen opens on a 120x40 terminal with a one-bar pattern at 1/16
- **THEN** the step cells are wider than three terminal cells and extend across the width that the row labels leave
- **AND** the selected full pad name appears in the detail line when its row label clips

#### Scenario: Overview pages align to musical beats
- **WHEN** the owner selects each straight and triplet division on one, two and long loops at both terminal sizes
- **THEN** each page starts on a whole beat and shows one bar, half a bar or one beat as its width allows
- **AND** no page divides a beat or invents a cell beyond the loop

### Requirement: Pattern knob strip names plain roles

At 120x40, the knob strip SHALL label E1 as `step` and E2 as `row`. For E3 to E8 it SHALL show `bars`, `tempo`, `grid`, `quantize`, `strength` and `master`.
Each name SHALL show whole. No role SHALL read `STEP`.
At 80x26, the status row SHALL name the knob 1 role with the same word.

#### Scenario: Knob strip names the pattern roles in plain words
- **WHEN** the owner opens the Pattern screen with the SMC-PAD at 120x40 and at 80x26, outside Step Edit and inside it
- **THEN** at 120x40 the strip shows `step`, `row`, `bars`, `tempo`, `grid`, `quantize`, `strength` and `master` in both views
- **AND** each name shows whole and no role reads `STEP`
- **AND** at 80x26 the status row says `E1 step` in both views

## ADDED Requirements

### Requirement: The Pattern map shows the full loop

The map SHALL cover every bar. It SHALL distinguish the visible page from playback, also when both cover the same map cell. The map SHALL follow the current view division and loop length. A stopped transport or unavailable clock SHALL show no moving mark.

#### Scenario: Browse away from playback
- **WHEN** the player browses a different bar while playback continues in a long pattern
- **THEN** the page mark follows the chosen bar and the playback mark follows audio time
- **AND** both marks remain clear when playback returns to the page

#### Scenario: The map fits the full bank
- **WHEN** the player shows all rows at 80x26 or 120x40 in a 64-bar loop
- **THEN** the map identifies the visible part of the loop, including a page shorter than a bar
- **AND** the selected row, warnings, velocity lane and controls remain visible
