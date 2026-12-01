## Why

The owner wants to hold one or several pads and change their sound with three knobs.
The performance needs two repeat methods: a tempo-grid roll and a freely shortened sample loop.
The owner explicitly requested both methods in one mode.

## What Changes

- Add a temporary Repeat mode from Pads and Pattern.
- Apply three controls to all held pads: knob 3 start, knob 4 end and knob 7 repeat.
- Offer FREE and the grid rates 1/8, 1/16, 1/32, 1/16T and 1/32T.
- In FREE, repeat the selected sample window continuously. Moving its end toward its start can produce a buzzing tone.
- On the grid, start the selected window at the press, then once per boundary without extra free repeats.
- Keep the window and the method between holds until mode exit.
- Show held pads, the window as a bar, repeat method and exit.
- End each hold independently and preserve the original pad settings and sample data.
- Let existing audio recording capture the result. Pattern automation is separate work.
- Supply offline WAV examples with sound, timing and click checks.

## Capabilities

### New Capabilities

- `pad-performance`: Held-pad ownership, temporary windows, loop and grid timing, controls and lifetime.

### Modified Capabilities

- `controller-reach`: Repeat entry, three knob roles, exit and recorded input routes.
- `screen-help`: Repeat instructions for the last input device.
- `command-panel`: The Repeat cell and work-mode exit.

## Owner Checks

Level 2, about 15 minutes. Use a disposable project with three different drum sounds.

### Keyboard

1. Pads or Pattern → Shift+N → hold a pad → release it.
2. Change repeat with Left or Right. A short press makes one hit at once.
3. In FREE, hold two pads. Move start with Ctrl+J/L and end with Alt+J/L.
4. Release one pad, then the other. Check the original sounds afterward.
5. Play A1 beneath the performance. Record the result with output recording.

### SMC-PAD

1. Open the Repeat cell on Pads or Pattern. Change to the playing layer and hold a pad.
2. In bank 1, use knob 7 for FREE or a grid rate, knob 3 for start and knob 4 for end.
3. Hold two or three pads and change the window. Release one, then the others.
4. Open the panel and use P1 repeat off. Check that A1 continues.
5. Repeat entry and exit with Preset 3 and the Hold panel preference.

### Renders

Catalogue frames: `pads-repeat-grid`, `pads-repeat-free`, `pads-repeat-group`,
`pads-repeat-panel`, `pads-repeat-pattern` and `pads-repeat-fallback`, each at 80x26 and 120x40.

Listen to `renders/217-pad-performance.wav` for grid rolls, a shrinking FREE loop and a held group.
Listen to `renders/217-pad-performance-record.wav` for the audio recording and its source comparison.
These are local files from the offline sound checks.
