## Context

Preset 3 makes PAD BANK a latch. The walker uses the production route: a recorded bank report, recorded pad notes and the shipped profile `config/devices/smc-pad.toml`. The catalogue frames use the same route. No test-only route exists.

## Decisions

- The walker has its own file. It reuses the mode table of the hold walker and adds the project list.
- A pass of pattern recording has its own test. Ctrl+Q ends a running pass before it asks, so the exit question cannot open over a pass.
- The hold tests send the button edges with their times and a tick after the hold time.
- The test keeps the replacement of "P2 undo" by "Ctrl+Z" in the comparison of panel and keyboard results. Without it the test fails on one text. The Clear pad question shows "P2 undo brings it back." after a controller press and "Ctrl+Z brings it back." after a key. Each text is right for its device. The comparison needs a different change. Change 220 owns it.

## Edge cases

| Case | Expected | Status |
| --- | --- | --- |
| Hit on bank B notes before a bank report | The hit uses its own bank | Covered by an existing test |
| A mode hides the panel and leaves the lamp on (MIDI editor) | The first tap turns the lamp off, the second tap shows the panel | Walked, see Open questions |
| Count-in | P1 cancels it | Walked |
| Erase during recording | P1 closes erase and the pass goes on | Walked |
| Finishing | The pass ends by itself. There is no way back to check. | Frame only |

## Open questions

- Q1. During an A1 recording pass, P1 shows `screens`. The pass stops with the RECORD button, which the mode line names. During the count-in P1 cancels. Default: keep. The test records this.
- Q2. During a microphone take, P1 shows `screens`. The take stops with the `rec mic` cell. Default: keep. The test records this.
- Q3. The MIDI editor hides the panel and leaves the PAD BANK lamp on. The owner needs two taps of PAD BANK to see the panel, and P1 then closes the editor. Default: keep.
- Q4. The pad edit on the controller is the Edit page of the panel. It sets the knob page and does not open keyboard pad edit. The frames show that page.
