## Why

The owner trims a sample on its pad and chops it from that pad. The chop covers the whole file, and the trim edges become two cuts. Slice 1 is the part before the trim. When the owner puts the slices on pads from the trimmed pad, that pad gets slice 1 and the trim is lost.

## What Changes

- A new chop of a trimmed pad covers only the trim: the trim becomes the Chop region, without extra cuts.
- Slice 1 starts at the trim start. The parts before and after the trim stay outside the region. Chop shows them dim.
- The pad that opened the chop keeps its trim until the owner puts a slice on it.
- An existing chop of the same file stays as it is, so its linked pads keep their sound.

## Capabilities

### Modified Capabilities

- `chopping`: Open a new chop of a trimmed pad on the trim as the region.

## Impact

The change affects how Chop opens from a pad. Sound, saved formats and controls stay unchanged.

## Owner Checks

- Keyboard: Record or load a sample on a pad. Trim it on the SOURCE page. Press F3. Check that the dimmed parts are outside the trim and that slice 1 starts at the trim start. Cut twice and put the slices on other pads. Play the first pad: the trim is still there.
- SMC-PAD: Do the same with the panel: `chop pad`, knobs for the cuts, `to pads`, then a hit on another pad. Play the trimmed pad.
- No new render: the sound of the slices and pads stays the same.
