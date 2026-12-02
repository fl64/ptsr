## Context

Change 216 added `to pads` and the target view on preset 3. Device pads 5 to 16 of the open panel and all 16 playing pads are targets. In order, one hit places all slices. By hand, hits only build a plan, and P4 `apply` writes it with one undo step. The council of 2026-12-02 found that a plan without sound makes the owner place slices blind and press more.

## Decisions

- By hand writes each hit at once through the same pad write as the apply, with one undo step per hit.
- By hand asks no question for a replaced pad. The hit is one undo step, and the target mark shows the pad with a sound before the hit. The rule "Ask before overwriting pads" asks only for steps without undo.
- The hit plays the slice that it puts on the pad.
- After the last free slice, the selection stays. A later hit puts that slice on one more pad.
- In order keeps its question and its one undo step.

## Edge cases

| Case | Expected | Status |
| --- | --- | --- |
| Hit on a pad that got a slice earlier in this placement | The new slice replaces it. Undo gives the earlier slice back. | Test 1.1 |
| Hit on the pad that opened the chop | The pad gets the slice. Undo gives back its sound and trim. | Test 1.1 |
| PAD BANK tap during the placement | Only the layer changes. Both layers accept targets as today. | Existing |
| Bank change with LEFT or RIGHT | Hits go to the new bank | Existing |
| Project save during the placement | The project keeps the slices on pads. Nothing is pending. | Test 1.4 |
| Pattern recording owns the pads | The existing guard stays | Existing |

## Open questions

- Should a hit with all slices placed put the selected slice on one more pad (default), or do nothing? Default: put it, so one slice can go on more pads.
- What does Enter do by hand from the keyboard? Default: Enter ends the placement, as P1 `place off` does. Nothing waits for apply.
