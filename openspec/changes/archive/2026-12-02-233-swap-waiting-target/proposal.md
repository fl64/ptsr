## Why

The owner takes a pad for a swap and hits a target that still loads a file. The swap stops, and the source leaves the hand. The next hit plays the target, and the owner must take the source again. Change 195 had this fix, but it did not merge.

## What Changes

- Keep the source and the pad selection after a loading refusal.
- Let one hit on the same target retry after it loads.
- Keep the existing cancel control while the swap waits.

## Capabilities

### Modified Capabilities

- `pad-assignment`: keep the swap source after a loading refusal.

## Impact

Only a swap to a pad that loads changes. Sound, saved formats, keys and other swaps stay unchanged.

## Owner Checks

- Keyboard: start a long load on pad W → select Q → Ctrl+X → hit W while it loads → «Wait until loading finishes» and SWAP stay → after the load, hit W → the sounds change places.
- Keyboard: repeat → after the refusal, Esc → both sounds stay in place.
- SMC-PAD: start a long load on a pad → PAD BANK → [P] «swap pads» → PAD BANK → hit the loading pad → SWAP stays → after the load, hit it again → the sounds change places.
- SMC-PAD: repeat → after the refusal, PAD BANK → [P1] «cancel» → both sounds stay in place.
- No new render: the sound stays the same.
