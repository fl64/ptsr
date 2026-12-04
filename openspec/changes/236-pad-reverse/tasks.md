## 1. Specify reverse

- [x] 1.1 Record the owner decisions of 2026-12-04 in the proposal and the design.
- [x] 1.2 Write the deltas for pad playback, the PLAY page, keys, copy and projects.
- [x] 1.3 Add the reverse decision to `docs/plans/README.md`.
- [x] 1.4 Check OpenSpec and English text. Commit the agreed specification before code.

## 2. Audio behavior

- [x] 2.1 Add the reverse pad value to the engine commands.
- [x] 2.2 Read the region from end to start, with correct interpolation at the bounds and with pitch.
- [x] 2.3 Start the attack at the first heard frame. Fade the linear decay toward the last heard frame. Add the 2 ms start fade.
- [x] 2.4 Loop in reverse with the crossfade of change 235.
- [x] 2.5 Render `renders/236-pad-reverse.wav`. Check the first frame, the end, the seam, timing, clipping and silence.
- [x] 2.6 Run the callback benchmark with 32 reverse loop voices. Commit the audio step.

## 3. Controls and screen

- [x] 3.1 Add `Alt+Comma` on Pads for the scope, with undo, both layouts and input priorities.
- [x] 3.2 Add `reverse` as knob 3 of the PLAY page.
- [x] 3.3 Show `◂` in the mode line and the mode words in the panel. Name `◂` in F1.
- [x] 3.4 Save and load `reverse` in format 5. Refuse invalid values.
- [x] 3.5 Carry reverse through copy, swap, undo and redo.
- [x] 3.6 Test keyboard and raw MIDI paths for each shared scenario. Add the route to the route table.
- [x] 3.7 Test the hints after an SMC-PAD input and after a key at 80x26 and 120x40. Update the screen catalogue.
- [x] 3.8 Run the required checks and commit the control step.

## 4. Finish

- [x] 4.1 Add the owner walk and listening checks to `docs/LIVE-CHECKS.md`.
- [x] 4.2 Run `task test:fast`, specification checks and names before publication.
- [ ] 4.3 Publish one PR. Archive the change when it merges.
- [ ] 4.4 Report the checks, the recommended walk level and the WAV paths to the owner.
