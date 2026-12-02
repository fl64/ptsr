## Why

In Chop, the owner starts the preview and then turns Loop on. Loop shows On, but the sound stops at the end of the span. Change 201 had this fix, but it did not merge.

## What Changes

- Apply Loop to the active Chop preview. Keep its playback position when Loop changes.
- Use the current bounds at the next turn. When Loop changes to Off, let the active turn end.
- If the preview is idle, the Loop control changes the setting for the next Play.

## Capabilities

### Modified Capabilities

- `chopping`: Loop changes during playback.

## Impact

The Chop Play and Loop controls use the current engine commands. No engine format or key binding changes.

## Owner Checks

- Keyboard: `CHOP` with cuts → Space → while it plays, Alt+O → the slice repeats → Alt+O → the current turn ends.
- SMC-PAD: `CHOP` with cuts → PLAY → while it plays, PAD BANK → [P] «loop» → PAD BANK → the slice repeats → STOP → the sound stops.
- Listen to `renders/231-loop-during-playback.wav`: one turn, then the loop, then the end of the turn, a silent pause, the loop again and the stop.
