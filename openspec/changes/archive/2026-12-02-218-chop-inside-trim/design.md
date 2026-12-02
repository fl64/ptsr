## Context

`open_chop` in `crates/app/src/chop.rs` turned the edges of a trimmed pad into two cuts of a whole-file chop. `apply_plan` then wrote slice 1, the part before the trim, onto the target pads.

## Decisions

- The trim becomes the Chop region. The region already limits slices, equal parts and playback, so the change adds no new concept.
- Only a new chop takes the trim. An existing chop keeps its region and cuts, because its linked pads depend on them.
- The owner can widen the region with the region knobs or clear it back to the whole file.

## Edge cases

| Case | Expected | Status |
| --- | --- | --- |
| Pad plays the whole file | The chop opens as before | Kept, test 1.3 |
| Trimmed pad, chop of the file exists | The existing chop stays. The view opens on the piece. | Kept, test 1.3 |
| Trimmed pad, new chop, owner cuts and puts slices on other pads | The trimmed pad keeps its trim | Test 1.1 |
| The owner puts slice 1 on the trimmed pad itself | The pad gets slice 1. Undo restores the trim. | Existing replace rule |
| Save and reopen the project | The region is part of the saved chop | Not changed |

## Open questions

None.
