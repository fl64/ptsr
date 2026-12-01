## Why

The owner wants drum rolls from held pads, as Note Repeat or Roll on hardware samplers.
The first version also had a free sample loop with a start/end window and three knobs.
The owner tried it on 2026-12-01 and could not use it.
The panel covered the pads, and released pads stayed lit. The window numbers did not tell what sounded.
The owner selected a Roll mode with one control.

## What Changes

- Add a temporary Roll mode from Pads and Pattern.
- A held pad plays at once, then repeats on the tempo grid until the release.
- Each repeat is an ordinary hit of the pad, with its saved region and sound controls.
- Offer the rates 1/8, 1/16, 1/32, 1/16T and 1/32T on knob 7 and on Left/Right.
- Keep the rate between holds until mode exit.
- Keep Roll on between Pads and Pattern. P7 toggles it, and P1 keeps the screens view.
- Show `ROLL`, the rate and the held pads in the title. Keep the pad grid at its ordinary size and look.
- Draw every pad frame yellow during Roll. A held pad shows the white hit flash.
- In every work mode (mark, place, erase and Roll), keep the framed panel cells instead of the text layout of change 216.
- End each hold independently and preserve the original pad settings and sample data.
- Record each roll hit as an ordinary A1 hit during a recording pass. Output recording also captures the sound.
- Supply offline WAV examples with timing and click checks.

## Capabilities

### New Capabilities

- `pad-performance`: Held-pad ownership, grid timing, the rate control and lifetime.

### Modified Capabilities

- `controller-reach`: Roll entry, the knob 7 role, exit and recorded input routes.
- `screen-help`: Roll instructions for the last input device.
- `command-panel`: The Roll cell, work-mode exit and framed cells in every work mode.

## Owner Checks

Level 2, about 10 minutes. Use a disposable project with three different drum sounds.

### Keyboard

1. Pads or Pattern → Shift+N → tap a pad. One hit sounds at once.
2. Hold a pad. It rolls on the grid. Release it. The roll stops and the pad goes dark.
3. Change the rate with Left or Right while you hold a pad.
4. Hold two pads, release one, then the other. Check the original sounds after Esc.
5. Start an A1 recording pass with Ctrl+R and hold a pad. Check the roll hits in A1.

### SMC-PAD

1. Open the Roll cell on Pads or Pattern. Change to the playing layer and hold a pad.
2. In bank 1, use knob 7 for the rate.
3. Hold two or three pads. Release one, then the others.
4. Open the panel and press P7 roll. Roll ends and A1 continues.
5. Repeat entry and exit with Preset 3 and the Hold panel preference.

### Renders

Catalogue frames: `pads-repeat-grid`, `pads-repeat-group`, `pads-repeat-panel`,
`pads-repeat-pattern` and `pads-repeat-fallback`, each at 80x26 and 120x40.

Listen to `renders/217-pad-performance.wav` for each rate and a held group.
Listen to `renders/217-pad-performance-record.wav` for the audio recording and its source comparison.
These are local files from the offline sound checks.
