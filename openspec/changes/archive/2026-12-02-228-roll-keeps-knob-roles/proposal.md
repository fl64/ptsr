## Why

In Roll, the owner turns knob 5 to change the decay of the selected pad. The knob strip says «decay», but the rate changes. Knobs 3, 5 and 6 all change the rate. The spec says that other knobs keep their ordinary roles in Roll.

## What Changes

- In Roll, the pad page knobs change the value that the knob strip names, as outside Roll.
- Knob 7 and the keys J, L, Left and Right still select the rate.

## Capabilities

### Modified Capabilities

- `pad-performance`: A scenario for the page knobs in Roll.

## Impact

The change affects only knob input during Roll. Sound, saved formats and keys stay unchanged.

## Owner Checks

- SMC-PAD: `PADS` → [P7] `roll` → turn knob 5 → the decay of the selected pad changes, the rate stays → turn knob 7 → the rate changes.
- Keyboard: Shift+N → J or L → the rate changes.
- No new render: the sound of Roll stays the same.
