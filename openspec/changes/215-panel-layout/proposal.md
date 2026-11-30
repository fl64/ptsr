## Why

A player has to search across pages for controls that act on the same sound. The word `Back` also hides the result of pressing P1 during placement.

## What Changes

- Group the factory controls into 12 pages and seven operation layouts. Use the same four physical rows in both terminal sizes.
- Put the Chop slice loop beside the play range. Put both joins beside the manual cut. Keep placement out of the page order.
- Put microphone and output capture together. Keep shared FX returns separate from pad sends.
- Name the next action on P1. Use Close for a panel or Help, Cancel for a pending change and No for a question.
- Keep Cut here and M at the stationary edit cursor during playback.
- Keep custom mappings and the pad numbers on the device. Give neutral cells to ordinary actions. Show state through words and existing accents.

## Capabilities

### Modified Capabilities

- `command-panel`: Change the factory rows and show the effect of P1. Keep the existing keyboard and controller routes.
- `screen-layout`: Show all available page names and use neutral borders for ordinary commands.
- `screen-help`: Show the placement menu return for the current input and saved bindings.
- `chopping`: Use the stationary edit cursor for Cut here and M during playback.

## Owner Checks

### Keyboard

1. Open Chop and press the loop key. Select a slice and join it with the next slice. Check the selected slice and the loop state.
2. Start placement. Open Help. Press Esc. Check the plan, then press Esc again to cancel it.
3. Open each working screen. Read the page, values and available keys.
4. On Chop, set the edit cursor before playback. Start playback and press M after the playhead passes the cursor. Check the cut position and continued playback.

### SMC-PAD

1. With Preset 3, open the panel. On Chop, use RIGHT to select Slice. Press P10 for Loop and P7 for Join right.
2. On Sample, press P14 to place slices in order. Select a start pad in the playing layer. In the command layer, open Help. P1 closes Help. P1 on the plan cancels placement.
3. Compare the factory map with a saved custom map. Check the visible label and the action from the same control.
4. Set the Chop edit cursor before playback. Start playback and use Slice P5 Cut here after the playhead passes the cursor. Check the cut position and continued playback.

### Screens

Compare `chop-panel-main-80x26.ansi`, `chop-panel-targets-120x40.ansi` and `pads-panel-context-80x26.ansi`. Allow 15 minutes for the targeted walk after each set of pages. Agree on the full walk before it starts.

### Renders

The layout needs no new sound render. The input checks must distinguish slice preview, placing a slice and recording pad events.
