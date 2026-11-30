## Why

At 80x26 in a terminal without kitty keys, Files can hide its own controls. The short help shows Pattern instead. The owner cannot see how to select, preview or filter a file there.

## What Changes

- Put the Files controls before idle Pattern controls at both terminal sizes.
- Put `IN HAND` first when the owner holds a file.
- Keep the controls for an active Pattern pass or erase mode first.
- Keep Pattern controls first while the Undo warning shows, unless a file is in hand.

## Capabilities

### Modified Capabilities

- `screen-help`: Show the file task first on Files.

## Owner Checks

### Keyboard

1. Use a terminal without kitty keys at 80x26. Press [F6]. Read the selection, preview and filter controls.
2. Select a sound. Press [Enter]. Read `IN HAND` at the start of the help band. Press [Esc] to put the file back.
3. Repeat at 120x40. Press [F1] to read full Help.
4. Record a Pattern pass and make a newer pad edit. On Files, press [Alt+Z]. Read the warning and the Pattern controls. Wait for the warning to go. Read the Files controls again.

### SMC-PAD

1. Hold [PAD BANK]. Press [LEFT], then [P14] Files. Release [PAD BANK]. Turn [E1] to select a file.
2. Hold [PAD BANK]. Press [P6] Take File. Read the target cue. Press [P1] Back, then release [PAD BANK].

### Screens

Compare `files-legacy-help-80x26.ansi` and `files-legacy-help-120x40.ansi`.

### Renders

This change needs no audio render because it affects only the order of help groups.

### Walk level

Run a targeted walk of Files and file placement at both sizes. Allow 10 minutes.
