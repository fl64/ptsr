## 1. Specify the performance

- [x] 1.1 Complete the performance requirements and the affected controller, panel and Help deltas.
- [x] 1.2 Reconcile the older Note Repeat and pad-loop plans. Update the affected guides.
- [x] 1.3 Check the input and audio call sites, release identities, voice priority and capture boundaries.
- [x] 1.4 Check OpenSpec and English text. Commit the agreed specification before code.

## 2. Audio behavior

- [x] 2.1 Add bounded audio-thread state for holds, shared windows and timing methods.
- [x] 2.2 Implement smooth FREE loops and exact grid onsets without extra free hits.
- [x] 2.3 Preserve source ownership, bank identity and stopped-transport behavior.
- [x] 2.4 End affected holds on stop, Panic, replacement and disconnect.
- [x] 2.5 Keep original pad settings and sample data unchanged.
- [x] 2.6 Add sound tests, control runs and the two owner WAV files.
- [x] 2.7 Run format, Clippy, targeted tests and the callback benchmark. Commit the audio step.

## 3. Keyboard and controller

- [x] 3.1 Add learnable mode, start, end and repeat controls without changing existing keys.
- [x] 3.2 Add the Pad and Pattern P7 cell, P1 exit and mode-specific knobs 3, 4 and 7.
- [x] 3.3 Preserve saved assignments and restore ordinary roles after exit.
- [x] 3.4 Show method, rate, window, held pads, fallback and input-specific hints.
- [x] 3.5 Cover keyboard and raw MIDI paths, mode exits and counted routes.
- [x] 3.6 Keep pattern recording separate and check output-audio recording.
- [x] 3.7 Update the catalogue and compare 80x26 and 120x40 with the base.
- [x] 3.8 Run the required checks and commit the control step.

## 4. Finish

- [x] 4.1 Add the open 15-minute owner walk and listening checks to `docs/LIVE-CHECKS.md`.
- [x] 4.2 Run `task test:fast`, specification checks and names before publication.
- [x] 4.3 Publish one PR for this feature after the separate archive closure.
- [x] 4.4 Report the final checks, remaining physical checks and WAV paths.

## 5. Rework to Roll

- [x] 5.1 Record the owner decision and rewrite the specification for Roll with one control.
- [x] 5.2 Remove FREE loops and the window from the audio thread. Each grid hit is an ordinary pad hit.
- [x] 5.2a Record roll hits into an A1 pass as ordinary hits.
- [x] 5.3 Replace the start and end controls with the single rate control. Rename the visible words to `roll`.
- [x] 5.4 Keep the pad grid at its ordinary size and look. Find and fix the pads that stay lit after the release, with a test.
- [x] 5.5 Update the renders, the catalogue frames, the guides and the owner checks.
- [x] 5.6 Run the required checks and update PR #101.

## 6. Common look

- [x] 6.1 Record the owner decision: follow the style guide, framed cells in every work mode.
- [x] 6.2 Draw yellow pad frames and the white held flash in Roll.
- [x] 6.3 Remove the text layout of work modes. Keep the framed cells.
- [x] 6.4 Update tests, catalogue frames and guides. Run the checks and update PR #101.

## 7. Roll as a play toggle

- [x] 7.1 Record the owner decision: Roll is not a work mode, the screens view stays available.
- [x] 7.2 Keep Roll between Pads and Pattern, end it on other screens, block pad modes during Roll.
- [x] 7.3 Update tests, guides and owner checks. Run the checks and update PR #101.
