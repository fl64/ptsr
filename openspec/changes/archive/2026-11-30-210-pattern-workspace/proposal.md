## Why

On the Pattern screen, the first knob changes its role when Step Edit opens. Changing recording settings interrupts a step edit. A player who browses a long loop needs to see both the open page and playback.

## What Changes

- Open Setup from Step Edit with one press of the setup key. Return to the same row and step with Back.
- Change length, record quantize and strength with bank 1 knobs 3, 6 and 7 during Step Edit.
- Use knob 1 for time and knob 2 for the pad row in both views.
- Show the full loop, the visible page and playback on a compact map.
- Show the setup route after a key. Show the knob and its new value after a controller turn.

## Capabilities

### Modified Capabilities

- `patterns`: Preserve the edit position across setup and length changes.
- `keyboard`: Give both devices the same time navigation.
- `controller-reach`: Give each pattern knob one role in the overview and Step Edit.
- `screen-layout`: Show the loop map and the current knob roles.
- `screen-help`: Show how to open, change and close Setup.

## Owner Checks

### Keyboard

1. Open a multi-bar pattern with F5. Press Enter and select a step in bar 2.
2. Tap N. Select record quantize with Down. Change it with Right and press Esc.
3. Check the selected pad and step. Browse with the arrows and U/O during playback. Read the map.
4. Shorten the loop past the selected step. Return to Step Edit and check the new position.

### SMC-PAD

1. Open Step Edit. Turn E1, then E2. Check the step and row after each turn.
2. Turn E3, E6 and E7. Read each new value. Continue on the same pad without leaving Step Edit.
3. Close the command panel. Use LEFT and RIGHT to browse bars while the loop plays.

### Screens

Compare `pads-pattern-overview-straight-80x26.ansi` and `pads-pattern-step-straight-120x40.ansi`.

### Renders

The change uses the existing recording and playback rules. It needs no new audio render.

### Walk level

Allow 15 minutes for a targeted keyboard and controller walk at both terminal sizes.
