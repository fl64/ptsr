## Context

Change 235 adds the loop, the PLAY page and the `↻` mode glyph. This change adds reverse on top of it.

Verified baseline facts:

- A voice reads its region forward. The linear decay without hold fades toward the region end: `crates/engine/src/lib.rs`, the voice loop.
- Attack starts at the first read frame: `initial_env` in `crates/engine/src/lib.rs`.
- Pattern hits use the current pad settings: `patterns`, "Sequenced hits". A reverse pad therefore plays backward in A1 without a pattern change.
- Roll hits are ordinary pad hits: `pad-performance`. A reverse pad rolls backward.
- `Alt+Comma` has no binding on any screen: `config/keymap.toml`.

## Decisions

### Reverse is a pad setting

The owner selected separate settings, as on the SP-404 (2026-12-04).
Reverse combines with one-shot, gate and loop. The sample data, bounds and chops stay unchanged.
Change 114 keeps its separate offline reverse of sample data.

### The envelope follows the heard sound

The owner selected this on 2026-12-04.
"First heard frame" is the region end in the file. "Last heard frame" is the region start.
The attack starts at the first heard frame. The linear decay without hold fades toward the last heard frame.
The timed envelope counts output time from the hit, as without reverse.
With zero attack, a reverse start gets a 2 ms linear fade-in.
A region end inside a loud part of a slice otherwise starts with a click.

### Reverse loop

A reverse loop plays from the region end to the region start and again from the end.
The crossfade of change 235 mixes the region end in before the region start.
The `xfade` limits of change 235 apply.

### Controls

- Keyboard: `Alt+Comma` on Pads toggles reverse for the scope, edit open or closed. The key has `<`, which points back.
  The Russian layout has `Б` on this key. Change 235, open question 4, gives the reason for this key.
- Knobs: the PLAY page becomes `loop`, `xfade`, `reverse`. Knob 3 turns reverse off or on.
- SMC-PAD: `PAD BANK`, Edit page, [P12] play, knob 3. No new panel cell.

### Screen

- The pad mode line shows `◂` after the loop glyph. `◂` has a narrow width (East Asian Width N).
  The longest line `⇥↻◂ -24 m8 ✱` has 12 cells.
- The panel mode row adds `reverse`, for example `gate loop reverse`. At 80 columns it says `rev` when the full word does not fit.
- F1 names `◂` as reverse.

### Saved state

Format 5 saves `reverse` (boolean, absent = false). Loading refuses a non-boolean value.

### Scope

No change to sample data. No new dependency. `crates/app/src/main.rs` and `crates/tui/src/lib.rs` do not grow.
Reverse on one pattern hit is a `step-locks` target, outside this change.

## Risks

- A reverse voice reads backward through the interpolation. The interpolation must read neighbors on the correct side at the region bounds.
- Pitch changes the read rate in the reverse direction too. A render checks the length of a pitched reverse hit.

## Open questions

1. "Hear as pad" on Chop plays a slice with its pad settings. Default: it also plays the slice in reverse for a reverse pad.
2. The pad wave in the grid and the strip stays drawn forward. Default: the play position moves from right to left on a reverse pad.
