## Input order

An active Chop preview takes the first STOP press from the panel owner. Use the same preview stop as keyboard STOP. End the selected preview even if its position changes during the press. Clear any earlier Panic arm when Chop starts or stops a preview. Remember a preview stop until the app accepts a new preview command. The audio thread can report the old position for one more buffer.

## Edge Cases

- Test: With Hold panel On and Off, one STOP removes the preview and leaves the panel, cursor and pattern in place.
- Test: Two new presses can arm and run Panic before the audio thread reports the preview stop. A repeat of one press cannot run Panic.
- Test: An accepted preview start clears the old Panic prompt.
- Preserve: The same guards apply during Assign, project restore and input overlays. A visible question does not receive a STOP answer.
- Preserve: Other screens and closed panels retain their available STOP actions.

## Open Questions

None.
