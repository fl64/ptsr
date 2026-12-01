## 1. Specify the performance

- [ ] 1.1 Complete the performance requirements and the affected controller, panel and Help deltas.
- [ ] 1.2 Reconcile the older Note Repeat and pad-loop plans. Update the affected guides.
- [ ] 1.3 Check the input and audio call sites, release identities, voice priority and capture boundaries.
- [ ] 1.4 Check OpenSpec and English text. Commit the agreed specification before code.

## 2. Audio behavior

- [ ] 2.1 Add bounded audio-thread state for holds, shared windows and timing methods.
- [ ] 2.2 Implement smooth FREE loops and exact grid onsets without extra free hits.
- [ ] 2.3 Preserve source ownership, bank identity and stopped-transport behavior.
- [ ] 2.4 End affected holds on stop, Panic, replacement and disconnect.
- [ ] 2.5 Keep original pad settings and sample data unchanged.
- [ ] 2.6 Add sound tests, control runs and the two owner WAV files.
- [ ] 2.7 Run format, Clippy, targeted tests and the callback benchmark. Commit the audio step.

## 3. Keyboard and controller

- [ ] 3.1 Add learnable mode, start, end and repeat controls without changing existing keys.
- [ ] 3.2 Add the Pad and Pattern P7 cell, P1 exit and mode-specific knobs 3, 4 and 7.
- [ ] 3.3 Preserve saved assignments and restore ordinary roles after exit.
- [ ] 3.4 Show method, rate, window, held pads, fallback and input-specific hints.
- [ ] 3.5 Cover keyboard and raw MIDI paths, mode exits and counted routes.
- [ ] 3.6 Keep pattern recording separate and check output-audio recording.
- [ ] 3.7 Update the catalogue and compare 80x26 and 120x40 with the base.
- [ ] 3.8 Run the required checks and commit the control step.

## 4. Finish

- [ ] 4.1 Add the open 15-minute owner walk and listening checks to `docs/LIVE-CHECKS.md`.
- [ ] 4.2 Run `task test:fast`, specification checks and names before publication.
- [ ] 4.3 Publish one PR for this feature after the separate archive closure.
- [ ] 4.4 Report the final checks, remaining physical checks and WAV paths.
