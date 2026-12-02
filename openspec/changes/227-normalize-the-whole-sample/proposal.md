## Why

The owner chops a break into slices on pads and presses `peak -1 dB`. Each pad gets its own gain, so a quiet hi-hat becomes as loud as the kick, and the break loses its dynamics. On the MPC, Normalize works on the sample between its start and end, and users normalize before they chop. The owner chose one rule: normalize the whole sample (2026-12-02).

## What Changes

- `peak -1 dB`, `norm` and Ctrl+G measure the peak of the whole sample. When the sample has a Chop region, they measure the region.
- Every loaded pad that plays a part of that sample gets the same sound gain. The levels between the slices stay.
- A slice that the owner puts on a pad later takes the gain of the other pads of its sample, when they share one gain.
- One Undo brings back the old gains of all these pads. The file on disk does not change.

## Capabilities

### Modified Capabilities

- `chopping`: Normalize the whole sample.
- `command-panel`: Peak -1 dB on Pads uses the sample of the selected pad.

## Impact

The change affects the sound gain of pads after a normalize press and after a placement. Saved formats stay unchanged.

## Owner Checks

- SMC-PAD: chop a break into 8 slices → `to pads` → `[peak -1 dB]` → the notice names 8 pads and one gain → the hi-hat stays quieter than the kick (by ear).
- Keyboard: F3 → Ctrl+G → the same result → Ctrl+Z → all old gains come back.
- Put one more slice of the same break on a pad. It plays at the same level as the others (by ear).
- No new render: the gain uses the existing sound gain path.
