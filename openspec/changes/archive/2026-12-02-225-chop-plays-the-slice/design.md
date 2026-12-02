## Context

`PlayMode` in `crates/app/src/chop.rs` has the default `ToEnd`. A new `Chop` takes the default. The owner asked to make `slice` the default (2026-12-02).

## Decisions

- `Slice` becomes the default. The cycle starts at the default and keeps the old neighbor order: `slice`, `to end`, `to cut`.
- The mode stays unsaved, as before. Each new chop opens in `slice`.
- Without cuts, the slice is the whole region, so play gives the same span as `to end` from the region start.

## Open questions

- Does a chop that is open again keep the last mode? Default: yes, while the program runs, as before. Only a new chop takes `slice`.
