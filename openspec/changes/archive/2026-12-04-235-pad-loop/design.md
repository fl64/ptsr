## Context

The owner asked for a loop pad and a reverse pad, as on an SP-404. Change 235 adds the loop.
Change 236 adds reverse and uses this change.

Verified baseline facts:

- A pad has the modes one-shot and gate. `H` selects the next mode: `openspec/specs/pad-playback/spec.md`, "Pad modes".
- The linear envelope without hold fades at the source end. Decay is a distance to the region end, not a time: `crates/engine/src/lib.rs`, the voice loop near "With no timed shape".
- Hold or the exponential curve select a timed envelope that counts output time from the hit: `crates/engine/src/pad_shape.rs`, `TimedEnvelope`.
- Hold runs from zero to 2000 ms: `HOLD_LIMIT_MS` and `pad-playback`, "A pad shapes its envelope".
- Only Chop preview voices loop now. Their seam has a fade to zero, not a crossfade.
- A1 saves a gate length on each raw hit. Gate pads release at that length. One-shot hits ignore it: `patterns`, "Sequenced gate lengths".
- A manual release cannot release a newer pattern note: `patterns`, "Automatic releases retain note ownership".
- The Edit panel page has a free cell 8 (device pad 12). Its cells 1–6 open knob pages: `config/panel.toml`.
- On Chop, `Alt+O` toggles the preview loop (`chop.loop_toggle`). On Pads, `Alt+O` and `Alt+Comma` have no binding: `config/keymap.toml`.
- A Ctrl or Alt chord has one role on all screens: `keyboard`, "Key meaning is consistent".
- Format 5 adds new per-pad values with an absent default, as `pitch_gate` did: `projects`, "Saved pattern and Pitch Gate state".

## Decisions

### Loop is a separate setting

The owner selected two separate settings, loop and reverse, as on the SP-404 (2026-12-04).
Mode keeps one-shot and gate. `H` keeps its two steps.
Loop works in both modes:

| Mode | Hit | Second hit | Release |
| --- | --- | --- | --- |
| one-shot | starts the loop | stops it through the release | nothing |
| gate | starts the loop | restarts it, as a gate pad does now | stops it through the release |

The stop uses the pad release time. A zero release uses the existing short click-free cut.
A "second hit" is a manual hit of that pad while a manual loop of that pad sounds.
A hit that finds only a pattern note on the pad starts a manual loop. The existing same-pad retrigger rule applies to the pattern note.
A mute group cut, Panic and voice steals keep their stop conditions.

### The loop region and the crossfade

The loop plays the saved pad region from start to end and back to start.
The pad keeps its bounds, chops and sample data.

`xfade` runs from 0 to 1000 ms. A new pad starts with 10 ms. A zero value uses a 2 ms fade to avoid a click.
The crossfade length is at most half of the region. The panel shows the length that plays.
In the last `xfade` frames before the region end, the voice mixes the region start in with an equal-power curve.
After the seam, the voice continues from the start plus `xfade`.
The voice reads two positions only during the crossfade. The audio thread does not allocate.
Pitch changes the read rate of both positions in the same way.

### The envelope of a loop pad

The owner selected time from the hit (2026-12-04).
A loop pad always uses the timed envelope: attack, hold, decay, then the release at the stop.
The linear decay of a loop pad is a time from the end of hold. It does not fade at the region end.
A zero decay keeps the level until the stop.

Hold on a loop pad runs from zero to 30 s in steps, then `no end`.
`no end` keeps the level until the stop. Decay then has no effect, and the panel shows it dim.
The word `no end` replaces `∞`. The `∞` glyph has an ambiguous terminal width (`docs/ui/STYLE.md`).
When loop turns off, the pad uses at most 2000 ms of its saved hold.
The saved hold stays, and it comes back when loop turns on again.
The ENV knob order stays attack, decay, release, hold (owner decision of 2026-12-04).

### Patterns

The owner selected a note with a length (2026-12-04).
A pattern hit on a loop pad plays the loop for its saved length in both modes, then releases it.
A pattern hit never toggles a loop. Each pattern hit restarts the loop from its region start.
The release keeps its musical deadline across pattern seams and tempo changes, as gate notes do now.
Stop releases pattern loop notes as it releases gate notes.

During a recording pass:

- A one-shot loop start records one hit. The manual stop sets its length. The stop records no hit.
- A gate loop records its held length, as gate pads do now.
- A loop that plays at the end of the pass records a length to the end of the pattern (owner decision of 2026-12-04).
  On the next lap, the loop starts again at its hit.

### Roll

Each Roll hit on a loop pad restarts the loop. The release of the Roll hold stops the loop.
A Roll hit does not toggle the loop.

### Controls

- Keyboard: `Alt+O` on Pads toggles loop for the scope, edit open or closed. It acts once per press.
  On Chop, `Alt+O` already loops the preview. The chord keeps one role: loop on or off.
- Knobs: the new PLAY page has `loop` (off, on) and `xfade`. `J`/`L` and the knobs change them.
- SMC-PAD: the Edit page cell 8 (device pad 12) is `play`. It opens the PLAY page, as `source` opens SOURCE.
  Route: `PAD BANK`, Edit page, [P12] play, knob 1. This is the route of the other knob pages.
- The PLAY page comes after SOURCE: TONE, ENV, FILTER, SOURCE, PLAY, FX, HIT.
  The page knob divides its travel among seven pages.

### Screen

- The pad mode line shows `↻` after the mode glyph. `↻` has a narrow width (East Asian Width N).
- The panel mode row reads `one-shot loop` or `gate loop`.
- F1 names `↻` as loop.
- The selected pad info shows `hold no end` when it applies.

### Saved state

Format 5 saves `loop` (boolean, absent = false), `xfade_ms` (0–1000, absent = 10) and a hold up to 30000 ms or `no end`.
Loading refuses a non-boolean `loop`. It limits `xfade_ms` and hold to their ranges, as it limits pan and hold now (`PadShape::bounded` in `crates/app/src/session.rs`).
Older files load with loop off and play as before.

### Scope

No change to sample data, chops or pad bounds.
No new dependency. `crates/app/src/main.rs` and `crates/tui/src/lib.rs` do not grow.
Ping-pong loops, tempo sync, hold in beats and loop points inside the region are outside this change.

## Risks

- Long loops hold voices. 32 voices of `no end` loops reach the voice limit. Voice steal keeps its rule.
- The crossfade doubles the read cost of a voice during the seam. The callback benchmark must include 32 looping voices at the seam.
- A short region with a long `xfade` can sound like a drone. The half-region limit keeps the seam audible.

## Open questions

1. The mode line can exceed 13 cells, for example `⇥↻ -24 mute 8 ✱`.
   Default: when the line does not fit, `mute N` shortens to `mN`. The panel keeps the full text.
2. Stop of the transport and manual loops. Default: Stop does not stop manual loops, as for manual one-shots now.
   A second hit, a mute group or Panic stops them.
3. A zero-length pattern hit on a one-shot loop pad, for example from step input.
   Default: it plays to the end of the pattern, as an unfinished recorded loop.
4. Keys for loop and reverse. The first draft had `Alt+L` and `Alt+J`. They move the slice end on Chop,
   and the rule "Key meaning is consistent" does not permit a second role. All Alt letters on the right half are in use.
   Default: `Alt+O` for loop (the Chop loop key) and `Alt+Comma` for reverse (the key with `<`, `Б` in the Russian layout).
   The owner must confirm this change of the agreed keys.
5. The Edit page cell 2 has the label `hit` in `config/panel.toml`, but the command-panel table says `sound`.
   This change copies the table and does not fix this difference. It goes to `docs/BACKLOG.md`.
