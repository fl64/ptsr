## Why

The Pattern grid shows playback time. A player needs to see which step will receive a hit at the current record quantize and strength.

## What Changes

- Mark each visible column that contains a record quantize line.
- Show the destination of a live hit at the current transport time. Hide it during Step Edit and pad erasure.
- Show the bar and step when that destination is outside the page.

## Capabilities

### Modified Capabilities

- `patterns`: Show recording positions on the Pattern ruler.

## Owner Checks

### Keyboard

1. Open a pattern with hits. Press [F5]. Select view 1/16 and record quantize 1/8 in setup.
2. Start playback. Look for a dot every two steps and a diamond at the nearest eighth note.
3. Set strength to 50 percent. Compare the destination with the playback column. Turn record quantize off. Only the ordinary ruler and cursors remain.

### SMC-PAD

1. Open the Pattern screen. Turn [E5] to view 1/16, [E6] to record quantize 1/8 and [E7] to full strength.
2. Start playback. Watch the diamond cross a bar line. Select a different bar to see the destination address.

### Screens

Compare `pads-pattern-overview-straight-80x26.ansi` and `pads-pattern-overview-straight-120x40.ansi`.

### Renders

This change draws the result of the existing capture rule. It needs no new audio render.

### Walk level

Allow 10 minutes for a targeted walk at both terminal sizes.
