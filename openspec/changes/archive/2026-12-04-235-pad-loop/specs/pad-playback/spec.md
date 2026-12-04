## ADDED Requirements

### Requirement: A pad loops its region

Each pad SHALL have a `loop` setting, off for a new pad. A loop pad SHALL play its saved region from start to end, then again from start, until a stop. Loop SHALL work in one-shot and gate modes. Loop SHALL NOT change the sample data, the pad bounds or the chops. Pitch, volume, pan, filter, drive and sends SHALL apply as on other pads.

#### Scenario: A one-shot loop plays past its region end
- **WHEN** a one-shot loop pad with a 500 ms region is hit and plays for 2 s
- **THEN** the region plays four times without silence between the laps

#### Scenario: A gate loop plays while the owner holds the pad
- **WHEN** the owner holds a gate loop pad for 1.5 s and releases it
- **THEN** the loop plays until the release and then fades through the release envelope

### Requirement: A loop stops by a hit, a release or a cut

On a one-shot loop pad, a manual hit SHALL start a loop. A manual hit of the same pad while its manual loop sounds SHALL stop that loop through the pad release. That hit SHALL start no new loop. On a gate loop pad, the release SHALL stop the loop through the pad release. A zero release SHALL use the short click-free cut. A mute group cut, Panic and a voice steal SHALL stop a loop with their existing timing. A manual hit SHALL NOT stop a pattern loop note through its release.

#### Scenario: A second hit stops a one-shot loop
- **WHEN** keyboard or raw MIDI hits a one-shot loop pad, waits 1 s and hits it again
- **THEN** the loop fades through the pad release and no new loop starts

#### Scenario: A mute group stops a loop
- **WHEN** a one-shot loop pad plays and another pad of its mute group is hit
- **THEN** the loop stops with the group cut timing

### Requirement: The loop seam crossfades

A loop pad SHALL have an `xfade` value from 0 to 1000 ms, 10 ms for a new pad. Before the region end, the voice SHALL mix the region start in with an equal-power crossfade of that length. A zero value SHALL use a 2 ms crossfade. The crossfade SHALL be at most half of the region, and the panel SHALL show the length that plays. The audio thread SHALL NOT allocate for the crossfade.

#### Scenario: The seam has no click
- **WHEN** a loop pad with a region that ends on a loud sample plays eight laps with `xfade` 0, 10 and 100 ms
- **THEN** the render has no click at any seam and the RMS of each lap stays within 0.5 dB of the first lap

#### Scenario: The region length limits a long crossfade
- **WHEN** the owner sets `xfade` to 1000 ms on a pad with a 300 ms region
- **THEN** the panel shows 150 ms and the loop plays with a 150 ms crossfade

## MODIFIED Requirements

### Requirement: A pad shapes its envelope

The pad SHALL have linear or exponential decay and Gate release. Hold SHALL run from zero to 2000 ms. Linear with zero hold SHALL keep the fade at the source end. With a hold or the exponential curve, a positive decay SHALL start after attack and hold in output time. The attack SHALL stay linear. The exponential stages SHALL reach minus 60 dB at their set duration. They SHALL then fade to zero within 2 ms. The source end, Panic, voice steals and mute groups SHALL keep their stop conditions.

A loop pad SHALL always count its envelope in output time from the hit, also with linear decay and zero hold. Its decay SHALL NOT fade at each region end. A zero decay SHALL keep the level until the stop. On a loop pad, hold SHALL run from zero to 30 s, then `no end`. `no end` SHALL keep the level until the stop, and the panel SHALL show decay dim. When loop turns off, the pad SHALL use at most 2000 ms of its saved hold. The saved hold SHALL return when loop turns on.

#### Scenario: Hold delays the selected decay curve

- **WHEN** a long pad plays with attack, hold and decay
- **THEN** the decay starts at the end of hold
- **AND** the linear and exponential results reach their defined endpoints

#### Scenario: Gate release preserves Panic and group cuts

- **WHEN** an exponential Gate pad releases or a group cut or Panic stops it
- **THEN** the Gate uses the selected release curve
- **AND** a group cut or Panic retains its normal stop timing

#### Scenario: A loop decays once from the hit
- **WHEN** a one-shot loop pad with a 400 ms region, 1 s hold and 2 s linear decay is hit
- **THEN** the level stays for 1 s, falls to silence 2 s later and shows no dip at the seams before that

#### Scenario: A loop with no end hold plays until the stop
- **WHEN** a one-shot loop pad has hold `no end` and is hit, then hit again after 40 s
- **THEN** the loop keeps its level for 40 s and then fades through the release

#### Scenario: Loop off limits the saved hold
- **WHEN** a loop pad has a 10 s hold and the owner turns loop off, then on again
- **THEN** the pad without loop holds for 2000 ms and the loop pad again holds for 10 s

### Requirement: The mode line of a pad
Below the pad name, its mode line SHALL show `⇥` for a gate pad (play until release).
A one-shot pad (play to end) is the default and SHALL show no mode glyph.
A loop pad SHALL show `↻` after the mode glyph.
It SHALL append nonzero volume, active `mute N`, then `✱` for extra settings per editing, "The pad marks its settings".
No separators SHALL appear, so `⇥ -24 mute 8 ✱` fits 13 cells. When the line does not fit, `mute N` SHALL shorten to `mN`. A line that still does not fit SHALL be cut at the right end.
The panel SHALL name the mode in words (`mode    one-shot` or `mode    gate loop`). The Pitch Gate word SHALL give way to the mode words when the row does not fit. The next row names the Pitch Gate state. F1 SHALL name `⇥` and `↻` and state that one-shot has no mark.

#### Scenario: The mode as a glyph
- **WHEN** pad Q is one-shot at +1 dB and pad W is gate at 0 dB
- **THEN** the mode line of pad Q says `+1` and the one of pad W says `⇥`

#### Scenario: F1 names the mode glyphs
- **WHEN** the owner opens the full help (F1) on the pads screen
- **THEN** it names `⇥` gate and `↻` loop and states that a one-shot pad has no mark

#### Scenario: A loop pad shows its glyph
- **WHEN** pad E is a gate loop at -24 dB in mute group 8 with a filter
- **THEN** at 120x40 its mode line says `⇥↻ -24 mute 8 ✱` and the panel says `mode    gate loop`
- **AND** at 80x26 its mode line starts with `⇥↻ -24 m8`
