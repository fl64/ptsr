## Why

Chop stops a loop at 10 ms when the owner moves a slice edge. A slice pad can also play only once with Loop on.

## What Changes

- Repeat each nonempty Chop loop, including a 1 ms slice.
- Use the selected slice for a slice pad before pad assignment. Keep the Play range for Space and PLAY.
- Apply new edges on the next turn. Keep STOP available during each turn.

## Capabilities

### Modified Capabilities

- `chopping`: Repeat short slices during playback and after edge edits.

## Impact

The change affects the Chop preview and its audio loop.

## Owner Checks

- Keyboard: Open a Chop with two unassigned slices. Press Alt+O. Hit the first slice key. Move its end to 1 ms and back. Press Space to stop.
- SMC-PAD: Set Loop on. Hit a slice pad. Move the slice edges with the knobs. Press STOP.
- Listen to `renders/212-short-chop-loop.wav` for the short loop, the longer loop and the final silence.
