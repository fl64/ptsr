## Why

The owner asked why TONE and SOUND are two pages. TONE has volume, pitch and the mute group. SOUND has pan, fine tune, velocity and curve. Pitch and fine tune are on different pages, and so are volume and pan. One page holds at most four values, one for each page knob, so the seven values need two pages. They can be grouped by meaning.

## What Changes

- TONE: volume, pitch, pan and fine tune. That is how the pad sounds.
- A new page HIT replaces SOUND: velocity, curve and the mute group. That is how the pad answers a hit.
- On TONE, knob 7 is volume, knob 5 pitch, knob 6 fine tune and knob 3 pan. Pitch and fine tune are neighbors on one knob row.
- The `sound` cell of the Edit page becomes `hit`. The page order stays: TONE, ENV, FILTER, SOURCE, FX, HIT.
- The action name `edit.page_sound` stays, so saved keymaps and profiles keep working.
- The pad panel shows the rows of the knob page only. Its name is bright, also with the pad edit closed. The other pages show one title line each.

## Capabilities

### Modified Capabilities

- `editing`: The pad pages TONE and HIT.
- `pad-playback`: The page blocks, the mute group page and the `hit` cell.
- `controller-reach`: The sound shape page and the one-cent knob.
- `screen-help`: The pad edit shows the shape values on TONE and HIT.

## Impact

The change affects pad edit pages, page knobs, the Edit page cell and texts. Saved projects, sound and action names stay unchanged.

## Owner Checks

- SMC-PAD: `PADS` → PAD BANK → `[tone]` → turn knob 5 → pitch → turn knob 6 → fine tune → turn knob 3 → pan.
- SMC-PAD: `[hit]` → turn knob 7 → velocity → knob 3 → mute group.
- Keyboard: Enter on a pad → Tab around the pages → TONE shows volume, pitch, pan, fine tune. HIT shows velocity, curve, mute group.
- No new render: the sound stays the same.
