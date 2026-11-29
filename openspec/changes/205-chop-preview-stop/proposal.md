## Why

STOP can arm Panic while a slice plays in Chop. The owner must press it again to stop the slice. That press also cuts a pattern that already plays.

## What Changes

- Stop an active Chop preview with one STOP press, including when the command panel is open.
- Keep the Chop screen, panel and running pattern in place.
- Start a new two-press Panic sequence after STOP ends the preview.

## Capabilities

### Modified Capabilities

- `controller-reach`: Give an active Chop preview priority over Panic.
- `transport`: Keep an active pattern running when STOP ends the Chop preview.

## Impact

Keyboard and SMC-PAD use the existing preview stop action. The audio callback and session format stay the same.

## Owner Checks

- SMC-PAD: Start a pattern. Open Chop and start a slice. Open the command panel and press STOP once. Hear the pattern continue while the slice stops. Repeat with Hold panel Off.
- Keyboard: Start a pattern. Open Chop and start a slice. Press Alt+Y once. Hear the same result.
- With Chop and the panel still open, press STOP twice within 500 ms. The first press arms Panic. The second stops all sound.
- In `renders/205-chop-preview-stop.wav`, hear the slice and pattern, then the pattern alone, then silence.
