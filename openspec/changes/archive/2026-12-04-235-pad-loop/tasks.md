## 1. Specify the loop

- [x] 1.1 Record the owner decisions of 2026-12-04 in the proposal and the design.
- [x] 1.2 Write the deltas for pad playback, pages, the panel, patterns, keys, copy, projects and Roll.
- [x] 1.3 Update `docs/plans/README.md` and `docs/BACKLOG.md` for the new order.
- [x] 1.4 Check OpenSpec and English text. Commit the agreed specification before code.

## 2. Audio behavior

- [x] 2.1 Add the loop and `xfade` pad values to the engine commands, with smooth changes.
- [x] 2.2 Loop a voice over its region with the equal-power crossfade. Do not allocate in the callback.
- [x] 2.3 Use the timed envelope for loop pads. Add hold up to 30 s and `no end`. Keep the 2000 ms limit without loop.
- [x] 2.4 Stop a one-shot loop on the next manual hit and a gate loop on the release, through the pad release.
- [x] 2.5 Keep mute group cuts, Panic and voice steals.
- [x] 2.6 Play pattern hits on loop pads as notes with a length. Release them on Stop.
- [x] 2.7 Restart the loop on each Roll hit and stop it on the Roll release.
- [x] 2.8 Render the seams, the gate loop, hold `no end` and the pattern to `renders/235-pad-loop-*.wav`. Check seams, lap RMS, timing, clipping and silence.
- [x] 2.9 Run the callback benchmark with 32 voices at the seam. Commit the audio step.

## 3. Recording, controls and screen

- [x] 3.1 Record a one-shot loop start and stop as one hit with a length. Record an unfinished loop to the pattern end.
- [x] 3.2 Add `Alt+O` on Pads for the scope, with undo, both layouts and input priorities.
- [x] 3.3 Add the PLAY page and the Edit page cell 8 `play`. Update the page knob to seven pages.
- [x] 3.4 Show `↻` in the mode line, the mode words in the panel, `no end` and the dim decay. Name `↻` in F1.
- [x] 3.5 Save and load `loop`, `xfade_ms` and the longer hold in format 5. Refuse invalid values.
- [x] 3.6 Carry the loop settings through copy, swap, undo and redo.
- [x] 3.7 Test keyboard and raw MIDI paths for each shared scenario. Add the PLAY route to the route table and the `play` label to the glossary.
- [x] 3.8 Test the hints after an SMC-PAD input and after a key at 80x26 and 120x40. Update the screen catalogue.
- [x] 3.9 Run the required checks and commit the control step.

## 4. Finish

- [x] 4.1 Add the owner walk and listening checks to `docs/LIVE-CHECKS.md`.
- [x] 4.2 Run `task test:fast`, specification checks and names before publication.
- [ ] 4.3 Publish one PR. Archive the change when it merges.
- [ ] 4.4 Report the checks, the recommended walk level and the WAV paths to the owner.
