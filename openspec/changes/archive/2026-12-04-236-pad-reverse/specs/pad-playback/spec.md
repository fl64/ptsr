## ADDED Requirements

### Requirement: A pad plays its region in reverse

Each pad SHALL have a `reverse` setting, off for a new pad. A reverse pad SHALL read its saved region from end to start. Reverse SHALL work in one-shot and gate modes and with loop. Reverse SHALL NOT change the sample data, the pad bounds or the chops. Pitch SHALL change the read rate as on a forward pad.

#### Scenario: A reverse pad plays its region backward
- **WHEN** a one-shot reverse pad with a rising tone region is hit
- **THEN** the render has the falling tone and the same length as the forward hit

#### Scenario: A reverse loop repeats from the region end
- **WHEN** a one-shot reverse loop pad plays four laps
- **THEN** each lap reads from the region end to the region start, and the seams have no click

### Requirement: The reverse envelope follows the heard sound

On a reverse pad, the attack SHALL start at the first heard frame, the region end. The linear decay without hold SHALL fade toward the last heard frame, the region start. The timed envelope SHALL count output time from the hit. With zero attack, a reverse start SHALL use a 2 ms linear fade-in.

#### Scenario: The first reverse frame does not click
- **WHEN** a reverse pad with zero attack has a region that ends on a loud sample, and the pad is hit
- **THEN** the render has no click at the start and reaches full level within 2 ms

#### Scenario: The attack starts at the first heard frame
- **WHEN** a reverse pad with a 200 ms attack is hit
- **THEN** the level rises over the first 200 ms of output and the end fades toward the region start

## MODIFIED Requirements

### Requirement: The mode line of a pad
Below the pad name, its mode line SHALL show `⇥` for a gate pad (play until release).
A one-shot pad (play to end) is the default and SHALL show no mode glyph.
A loop pad SHALL show `↻` after the mode glyph. A reverse pad SHALL show `◂` after the mode and loop glyphs.
It SHALL append nonzero volume, active `mute N`, then `✱` for extra settings per editing, "The pad marks its settings".
No separators SHALL appear, so `⇥ -24 mute 8 ✱` fits 13 cells. When the line does not fit, `mute N` SHALL shorten to `mN`. A line that still does not fit SHALL be cut at the right end.
The panel SHALL name the mode in words (`mode    one-shot` or `mode    gate loop reverse`). At 80 columns, `reverse` SHALL shorten to `rev` when the row does not fit. The Pitch Gate word SHALL give way to the mode words when the row does not fit. The next row names the Pitch Gate state. F1 SHALL name `⇥`, `↻` and `◂` and state that one-shot has no mark.

#### Scenario: The mode as a glyph
- **WHEN** pad Q is one-shot at +1 dB and pad W is gate at 0 dB
- **THEN** the mode line of pad Q says `+1` and the one of pad W says `⇥`

#### Scenario: F1 names the mode glyphs
- **WHEN** the owner opens the full help (F1) on the pads screen
- **THEN** it names `⇥` gate, `↻` loop and `◂` reverse and states that a one-shot pad has no mark

#### Scenario: A loop pad shows its glyph
- **WHEN** pad E is a gate loop at -24 dB in mute group 8 with a filter
- **THEN** at 120x40 its mode line says `⇥↻ -24 mute 8 ✱` and the panel says `mode    gate loop`
- **AND** at 80x26 its mode line starts with `⇥↻ -24 m8`

#### Scenario: A reverse loop pad shows both glyphs
- **WHEN** pad R is a gate reverse loop at -24 dB in mute group 8 with a filter
- **THEN** at 120x40 its mode line says `⇥↻◂ -24 mute 8 ✱` and the panel says `mode    gate loop reverse`
- **AND** at 80x26 its mode line starts with `⇥↻◂ -24 m8` and the panel says `gate loop rev`
