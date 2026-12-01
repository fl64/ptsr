## Context

The owner first selected held-pad drum rolls, then requested temporary sample loops.
The owner explicitly approved both methods with three controls in one performance mode.
The owner selected all held pads as the common target.

Verified baseline facts:

- A1 has one saved pattern and raw hit rows without per-hit sample windows: `openspec/specs/patterns/spec.md` and `crates/app/src/session.rs`.
- The audio thread owns clock and event boundaries: `crates/engine/src/lib.rs`, `process_part`.
- The existing loop path belongs to preview voices. It is not a held-pad performance path.
- N opens Setup. Knobs 3 and 4 already form the start/end pair on Chop.
- Knob 7 has a current Pattern role. A visible mode-specific role must preserve it outside Repeat.
- The archive of change 216 is prepared locally at `684ad5c`. Its publication remains blocked by approval review.

## Decisions

### Scope

Use one Repeat mode for FREE loops and tempo-grid rolls.
The mode is temporary. Keep source audio, saved bounds, cuts and pad settings unchanged.
Use generated reference sounds and the current lock-free audio command path.
Do not change the saved project format or add dependencies.
Do not increase `crates/app/src/main.rs` or `crates/tui/src/lib.rs`.

Full-mix stutter, velocity ramps, per-hit automation, permanent pad loops and a fourth control are outside this change.

### Controls and feedback

Shift+N toggles Repeat from Pads or Pattern. Keep the existing N action.
Put the Repeat cell on device pad 7 of the Pad and Pattern pages.
P1 reads `repeat off` while the mode is active.
Within Repeat, bank 1 knob 3 selects start, knob 4 selects end and knob 7 selects FREE or a grid rate.
Show all three role labels. Exit restores the ordinary roles.
Keep owner assignments separate from factory mode roles.

Keyboard start uses Ctrl+J/L. End uses Alt+J/L. These are the bound keys of Chop.
Repeat selection uses Left and Right, or J and L, while Repeat is active.
The owner rejected Ctrl+Alt+Left/Right on 2026-12-01: the right hand cannot hold a three-key chord while the left hand plays.
These value keys lose their value and time-step roles only during Repeat.
Show the mode, method, held pad names, normalized window and exit.
Show the window as a bar over the full region, also when no pad is held.
Keep the bank, pattern position and transport status visible.
Explain the command/playing layer transition after mode entry.
Mark, Place, Erase and pad editing keep their own exits before Repeat entry.

### Group and window

The three controls affect every held pad together.
Start and end are fractions of each pad's original playable region.
Each sound has its own read position and loop, even when its duration differs.
A new held pad joins the current group settings.
Each release ends only its own hold. A remaining hold of the same pad keeps that pad active.
Keep the window and the repeat method for the next gesture until mode exit.
Start and end can change while no pad is held. The next hold uses them.
The owner selected this on 2026-12-01: a window that resets after the release cannot be prepared.
The initial method is 1/16. Mode exit clears all holds and temporary state.

Clamp a window to valid source frames with a positive length.
Moving a boundary must not read outside the source or produce a click.
Smoothing must remain useful for short, tonal loops.
Ordinary retrigger and mute-group rules remain applicable.

### Two timing methods

In FREE, a held pad starts its selected region and loops continuously.
Its window length sets the repeat period. It does not need a playing transport.
Smooth the seam and moving boundaries.

On the grid, offer 1/8, 1/16, 1/32, 1/16T and 1/32T.
The divisions are 480, 240, 120, 160 and 80 ticks.
The first hit starts at the press, as a Roll on hardware samplers. A short press makes one hit.
Later hits fall on the grid boundaries.
A boundary less than half a division after the press makes no hit, so a late press cannot flam.
The owner selected this on 2026-12-01: a press that waits for the grid sounded broken.
If the window ends before the next boundary, wait without an extra loop.
Changing a method or rate must not double an onset.
Use project tempo without resetting A1. With stopped transport, use a local musical clock.

Keep the original absolute pad across bank changes and preserve each source hold identity.
A stale release must not stop a newer hold.
Without keyboard releases, one press has a one-bar limit, shown on the screen.
Stop, Panic, project replacement, disconnect and sound replacement clear affected holds.
The pattern clock continues independently.
Held pads temporarily take priority over their ordinary pattern voices.
Consume their pattern events on time without starting a second voice for them.
Other pattern pads remain audible. A released pad returns on its next scheduled hit.

FREE uses a continuous held envelope with short entry and release fades.
Keep the pad's gain, velocity response, pitch, pan, filter, drive and sends.
Do not let a one-shot decay stop a FREE loop while the pad remains held.
Grid hits keep the ordinary pad envelope within the temporary window.

### Recording

The first version is a live audio performance.
Existing output recording captures its audible result.
A1 raw hit rows cannot store moving windows without a separate project-format change.
Repeat and pattern recording are mutually exclusive. Refusal names the active operation.
Do not silently record a different sound or discard knob movement.

### Validation

Use generated drum and sustained reference sounds.
Render every grid rate at 172 BPM and boundary cases at 40, 120 and 300 BPM.
Use 1, 128 and 1024-frame blocks plus irregular blocks.
Check onsets within one frame, releases, finite output, level and click limits.
Render a continuous boundary sweep from a full drum region to a short tonal loop.
Compare unaffected pattern voices with a control run.
Check two and three held pads, different source durations and independent releases.
Check that audio capture matches the generated master signal.
Run the 32-voice callback benchmark at the required 128-frame, 48 kHz budget.
Add keyboard and raw MIDI coverage, the mode walker and both catalogue sizes.

### Audio references and limits

The timing reference is a generated 32-frame pulse at level 0.2.
Check each grid method at 40, 120, 172 and 300 BPM.
Compare its onsets with the mathematical grid, within one frame.

The FREE references are generated 190 Hz and 220 Hz tones and a decaying drum.
The drum has a 2 ms attack and a falling pitch. It contains no external sample.
The owner render sweeps its 12000-frame window down to 48 frames.
The sweep peak stays below 0.5. Its largest adjacent-sample step stays below 0.025.
Check entry, moving boundaries, loop seams and release in the same render.
The master-tap render compares captured and output samples exactly, with the monitor click off.
The input and file-recording routes need their separate application checks.

Grid hits use the ordinary pad envelope inside the temporary window.
Compare a grid hit with an ordinary pad that has the same region and sound controls.
Keep the loop-seam history separate from the moving-boundary history.
Otherwise, overlapping transitions can apply the boundary fade twice and cause a click.

An input release can arrive between command admission and execution.
A reserved hold slot retains that silent source until the retirement queue has space.
Cancel also closes the source signal, so a late duplicate cannot restart it.

## Open questions

1. Resolved by owner: use both grid rolls and FREE loops in one mode.
2. Resolved by owner: affect every held pad together.
3. Three controls: use the existing start/end pair and knob 7. A fourth control is deferred.
4. The old plan used N. Default: Shift+N, because N opens Setup.
5. Resolved by owner: keep the repeat method and the window between gestures until mode exit.
8. Default: a boundary less than half a division after the press makes no grid hit.
9. Preset 3 keeps three presses to enter and to leave: the controller switches the pad bank, not ptsr. Hold panel needs one hold and one press.
6. Default: output recording captures the live result. A1 automation needs a separate change.
7. Publish the feature after the separate archive closure. Keep their commits and PRs distinct.

## State boundaries

| Situation | Required result | Status | Check |
| --- | --- | --- | --- |
| Press and release fall between grid boundaries | One hit at the press, no grid hit | Support now | Offline boundary render |
| Press falls just before a boundary | Hit at the press, skip that boundary | Support now | Offline boundary render |
| A boundary moves behind the read head | Stay inside the new window without a click | Support now | Sweep render and signal checks |
| Two held sounds have different lengths | Use each sound's relative region | Support now | Generated two-source render |
| One source of a shared pad releases | Preserve the remaining hold and reject stale releases | Support now | Two-connection MIDI sequence |
| Rate or tempo changes on a boundary | Keep A1 phase and avoid doubled onsets | Preserve | Control render and event trace |
| Help or a question opens | Honor releases and preserve the overlay | Support now | Mode walker and raw MIDI |
| A project or sound changes | No old hold reaches the new sound | Support now | Epoch and replacement tests |
| Pattern recording and Repeat overlap | Refuse entry without losing work | Support now | Keyboard and raw MIDI routes |
| Keyboard release events are absent | One bar, then end the hold | Support now | Recorded fallback sequence |
| UI processing pauses while MIDI continues | Keep sound timing and release independent of redraws | Support now | Direct MIDI queue and offline audio |
| Release follows command admission while retirement is full | Keep the source silent without freeing on the callback | Support now, audio test passes | `release_between_admission_and_execution_needs_no_retirement_slot` |
| Moving-boundary smoothing overlaps a loop seam | Apply each transition once without a jump | Support now, audio test passes | `loop_seam_does_not_apply_boundary_smoothing_twice` |
