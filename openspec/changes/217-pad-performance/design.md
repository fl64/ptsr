## Context

The owner selected held-pad drum rolls. A first version also had temporary sample loops.
The owner selected all held pads as the common target.

Verified baseline facts:

- A1 has one saved pattern and raw hit rows without per-hit sample windows: `openspec/specs/patterns/spec.md` and `crates/app/src/session.rs`.
- The audio thread owns clock and event boundaries: `crates/engine/src/lib.rs`, `process_part`.
- The existing loop path belongs to preview voices. It is not a held-pad performance path.
- N opens Setup.
- Knob 7 has a current Pattern role. A visible mode-specific role must preserve it outside Roll.
- The archive of change 216 is prepared locally at `684ad5c`. Its publication remains blocked by approval review.

## Decisions

### Rework to Roll

The first version had one Repeat mode with FREE loops, a start/end window and knobs 3, 4 and 7.
The owner tried it on 2026-12-01 and rejected it:

- The panel with 16 Pad actions covered the pads. Only two cells applied to the mode.
- Ten pads stayed lit after the release.
- The window numbers in percent did not tell which part of the sound played.
- Two different effects in one mode needed too many controls.

The owner selected Roll, as Note Repeat on an MPC or Roll on an SP-404.
Roll has no FREE loops and no window. A stutter loop can come back as a separate effect.

### Scope

Roll is temporary. Keep source audio, saved bounds, cuts and pad settings unchanged.
Use generated reference sounds and the current lock-free audio command path.
Do not change the saved project format or add dependencies.
Do not increase `crates/app/src/main.rs` or `crates/tui/src/lib.rs`.

Stutter loops, velocity ramps, per-hit automation and permanent pad loops are outside this change.

### Controls and feedback

Shift+N toggles Roll from Pads or Pattern. Keep the existing N action.
Put the `roll` cell on device pad 7 of the Pad and Pattern pages.
Roll is a play toggle, not a work mode. The owner selected this on 2026-12-01.
P7 `roll` shows on or off and toggles Roll. P1 keeps `screens`, and the screens view stays available.
Roll stays on between Pads and Pattern with its rate. Another screen ends it with the notice `roll off`.
Mark, copy, swap, place and erase do not start during Roll. Their notice names P7.
The mode walker checks P1 exits. Roll leaves it, and a separate test checks the P7 exit under Help and a question.
Within Roll, bank 1 knob 7 selects the rate. The other knobs keep their ordinary roles.
Keep owner assignments separate from factory mode roles.
The keyboard selects the rate with Left and Right, or J and L.
The owner rejected Ctrl+Alt+Left/Right on 2026-12-01: the right hand cannot hold a three-key chord while the left hand plays.
These value keys lose their value and time-step roles only during Roll.
The internal action names stay `repeat.*`, so saved Learn assignments keep working.

The title shows `ROLL`, the rate and the held pad names, or `hold pads`.
The pad grid keeps its ordinary size and look. Roll is a pad mode: every pad frame is yellow, as in mark and copy.
A held pad shows the white hit flash while it is held. Yellow fill stays reserved for marked pads.
Its light ends at the release. A pad must not stay lit after its release.
The owner selected on 2026-12-01 to follow `docs/ui/STYLE.md` and `docs/plans/VISUAL.md` here.
In every work mode, the open panel keeps the framed cells of its page. The text layout of change 216 is removed.
The owner asked for this in the same PR. Mark, place and erase change with Roll.
With the open panel, the help line shows `ROLL`, the rate and the PAD BANK route, without numbers in percent.
Keep the bank, pattern position and transport status visible.
Mark, Place, Erase and pad editing keep their own exits before Roll entry.

### Group and timing

The rate affects every held pad together. A new held pad joins the current rate.
Each release ends only its own hold. A remaining hold of the same pad keeps that pad active.
The initial rate is 1/16. The rate stays until mode exit.

Offer 1/8, 1/16, 1/32, 1/16T and 1/32T. The divisions are 480, 240, 120, 160 and 80 ticks.
The first hit starts at the press, as a Roll on hardware samplers. A short press makes one hit.
Later hits fall on the grid boundaries.
A boundary less than half a division after the press makes no hit, so a late press cannot flam.
Each hit is an ordinary pad hit: saved region, envelope, gain, pitch, pan, filter, drive and sends.
Ordinary retrigger and mute-group rules apply.
Changing the rate must not double an onset.
Use project tempo without resetting A1. With stopped transport, use a local musical clock.

Keep the original absolute pad across bank changes and preserve each source hold identity.
A stale release must not stop a newer hold.
Without keyboard releases, one press has a one-bar limit, shown on the screen.
Stop, Panic, project replacement, disconnect and sound replacement clear affected holds.
Held pads temporarily take priority over their ordinary pattern voices.
Consume their pattern events on time without starting a second voice for them.
Other pattern pads remain audible. A released pad returns on its next scheduled hit.

### Recording

The owner selected this on 2026-12-01: a roll that cannot go into a beat has little use.
A roll hit is an ordinary pad hit, so an A1 pass records it as an ordinary hit.
The audio thread records each roll hit at its own frame, with the pass quantize.
The roll end closes the recorded hit, as a release does.
Roll and an A1 pass start in either order. Erase hits keeps its own exit before Roll entry.
Existing output recording also captures the audible result.

### Validation

The timing reference is a generated 32-frame pulse at level 0.2.
Render every rate at 172 BPM and boundary cases at 40, 120 and 300 BPM.
Use 1, 128 and 1024-frame blocks plus irregular blocks.
Check onsets within one frame of the mathematical grid, releases, finite output, level and click limits.
Compare a roll hit with an ordinary hit of the same pad.
Compare unaffected pattern voices with a control run.
Check two and three held pads and independent releases.
Check that audio capture matches the generated master signal, with the monitor click off.
Run the 32-voice callback benchmark at the required 128-frame, 48 kHz budget.
Add keyboard and raw MIDI coverage, the mode walker and both catalogue sizes.

An input release can arrive between command admission and execution.
A reserved hold slot retains that silent source until the retirement queue has space.
Cancel also closes the source signal, so a late duplicate cannot restart it.

## Open questions

1. Resolved by owner on 2026-12-01: Roll only, without FREE loops and the window.
2. Resolved by owner: affect every held pad together.
3. Resolved by owner on 2026-12-01: one control, knob 7 and Left/Right.
4. The old plan used N. Default: Shift+N, because N opens Setup.
5. Resolved by owner: keep the rate between gestures until mode exit.
6. Resolved by owner on 2026-12-01: an A1 pass records roll hits as ordinary hits.
7. Publish the feature after the separate archive closure. Keep their commits and PRs distinct.
8. Default: a boundary less than half a division after the press makes no hit.
9. Preset 3 keeps three presses to enter and to leave: the controller switches the pad bank, not ptsr. Hold panel needs one hold and one press.
10. Default: the screen word is `roll`. The internal action names stay `repeat.*`.
11. Default: Roll stays a toggle. A hold-to-roll button needs a free SMC-PAD button, which is not measured.

## State boundaries

| Situation | Required result | Status | Check |
| --- | --- | --- | --- |
| Press and release fall between grid boundaries | One hit at the press, no grid hit | Support now | Offline boundary render |
| Press falls just before a boundary | Hit at the press, skip that boundary | Support now | Offline boundary render |
| One source of a shared pad releases | Preserve the remaining hold and reject stale releases | Support now | Two-connection MIDI sequence |
| Rate or tempo changes on a boundary | Keep A1 phase and avoid doubled onsets | Preserve | Control render and event trace |
| Help or a question opens | Honor releases and preserve the overlay | Support now | Mode walker and raw MIDI |
| A project or sound changes | No old hold reaches the new sound | Support now | Epoch and replacement tests |
| Roll and an A1 pass overlap | Record roll hits as ordinary hits | Support now | Engine capture test and keyboard route |
| Keyboard release events are absent | One bar, then end the hold | Support now | Recorded fallback sequence |
| UI processing pauses while MIDI continues | Keep sound timing and release independent of redraws | Support now | Direct MIDI queue and offline audio |
| A released pad stays lit | No pad stays lit after its release | Support now | Keyboard and raw MIDI sequence |
| Release follows command admission while retirement is full | Keep the source silent without freeing on the callback | Support now, audio test passes | `release_between_admission_and_execution_needs_no_retirement_slot` |
