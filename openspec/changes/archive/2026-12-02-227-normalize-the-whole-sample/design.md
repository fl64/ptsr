## Context

`normalize_pad` in `crates/app/src/chop.rs` measures the peak of each pad region and sets a separate sound gain on each pad. A placement sets the sound gain of the target pad to 0 dB.

## Decisions

- The measured span is the Chop region of the sample when a Chop of that file exists, else the whole decoded file.
- The target pads are the loaded pads with the same file. The selected pad on Pads, or the Chop file on Chop, gives the file.
- One common gain goes to every target pad. One history step holds them.
- A placement takes the gain of the other loaded pads of the same file when all of them have one equal gain. Otherwise it keeps 0 dB, as before.
- The saved project format stays: the gain stays per pad.

## Edge cases

| Case | Expected |
| --- | --- |
| A pad plays a different file | Its gain stays |
| A pad of the file is still loading | It is skipped, as now |
| Pads of the file have different gains, then a new slice | The new slice keeps 0 dB |
| The peak is near silence | The gain stops at +30 dB, and the notice says so |

## Open questions

None.
