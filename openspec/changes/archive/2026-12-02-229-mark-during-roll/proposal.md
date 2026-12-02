## Why

The owner plays Roll and wants to mark pads, for example to change the decay of several pads at once. Now `mark pads` and `mark all 16` refuse with «Roll is on: P7 ends it first». The owner must end Roll, mark, and start Roll again.

## What Changes

- `mark pads` and `mark all 16` work during Roll. Roll pauses while marking is on: a pad hit marks the pad and sounds once, without repeats.
- Held rolls end when marking starts.
- When marking ends, Roll continues with the same rate. The title shows both states.
- Copy, swap, place and erase still refuse during Roll.

## Capabilities

### Modified Capabilities

- `pad-performance`: Marking pauses Roll.

## Impact

The change affects marking and Roll input. Sound of Roll, saved formats and keys stay unchanged.

## Owner Checks

- SMC-PAD: `PADS` → [P7] `roll` → hold a pad → it repeats → PAD BANK → `[mark pads]` → hit pads → they mark, no repeats → [P1] `mark off` → hold a pad → it repeats with the same rate.
- Keyboard: Shift+N → M → hit pads → M → hold a pad → Roll repeats.
- No new render: the Roll sound stays the same.
