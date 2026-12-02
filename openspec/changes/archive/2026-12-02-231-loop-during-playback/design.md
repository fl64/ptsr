## Playback

Use the preview position that the callback reports. When Loop changes to On during playback, send the current play region to the engine. Keep the region sent to the engine so later bound changes still apply. When Loop changes to Off, clear the region in the engine.

## Edge Cases

- Test: Start with Loop Off. Enable Loop during the first turn without starting the sound again.
- Test: Disable Loop while it plays. The current turn ends. A subsequent Play sounds once.
- Test: Stop an active loop. The preview position clears and the output becomes silent.
- Test: Change Loop while idle. Play starts only after the Play control.
- Test: Compare the keyboard, the SMC-PAD with the PAD BANK hold and the SMC-PAD on preset 3 on the same sound and bounds.
- Existing coverage: Short loops stay audible after a bound change and stop on request (188).

## Open Questions

None.
