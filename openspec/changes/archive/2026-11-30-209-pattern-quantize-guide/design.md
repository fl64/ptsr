## Ruler

Keep the beat number or pad key at the center. Use the next character for the dot or diamond. Keep the playback and cursor backgrounds. A cell can contain several grid lines or a triplet line inside a straight step.

Use the same placement function and tick rounding as recording. The destination can wrap to the first step or be on a different page.

## Boundary checks

| Case | Expected result |
| --- | --- |
| Stopped, paused, count-in, finishing or no current clock | Static grid only |
| Step Edit or pad erasure | Keep the dots and hide the destination until live input resumes |
| Quantize off | No guide |
| Midpoint at full strength | Later line |
| Strength below full | Destination can fall between lines |
| Seam or manual browsing | Give the destination bar and step if it is outside the page |

## Open questions

None for the recording guide. The map and its navigation belong to a separate change.
