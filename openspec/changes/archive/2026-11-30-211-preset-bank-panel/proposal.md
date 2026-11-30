## Why

On USB preset 3, PAD BANK stays lit after release. Both banks report pad velocity. The player needs the menu to follow this lamp.

## What Changes

- Use the measured bank on preset 3 to show and close the command panel.
- Set up relative encoders in the active supported slot and check the saved records.
- Show tap instructions for preset 3 and hold instructions for preset 5.

## Owner Checks

### Keyboard

Open Help and close it with Esc while bank B is active. Check that the panel returns.

### SMC-PAD

On preset 3, tap PAD BANK and release it. Use a command. Tap PAD BANK again and play a soft hit. Reconnect with the lamp on and check the panel before a hit. Turn E1 in each direction.

### Screens

Check `pads-pattern-knobs-120x40.ansi` for the existing preset 5 controls.

### Renders

This input change needs no new sound render.
