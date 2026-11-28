## Why

Change 174 shows the pattern settings on the setup line of the Pattern screen, but the line only shows values.
The owner still changes them in a side panel that opens with Alt+N. On the SMC-PAD, the knobs change the
settings only after the `A1 setup` cell. The settings must be where the owner reads them.

## What Changes

- `N` on the Pattern screen moves the focus to the setup line. I/K select a field. J/L change it. Esc or N ends the focus.
- The focus fields are bars, record quantize, strength and clear. L or Enter on clear shows the clear question.
- Tempo, view grid, metronome and `count-in 1 bar` stay on the line with their current keys.
- `Alt+N` opens the Pattern screen with the setup focus from every screen. `N` on Pads does the same.
- The setup side panel goes away on all screens.
- The header shows `[SETUP]` during the focus. The short help names N, I/K, J/L and Esc.
- On the Pattern screen, the SMC-PAD knobs always change position, tempo, quantize, strength and bars.
- Outside Step Edit, knob 1 selects the pad row. In Step Edit, it moves the step. The knob strip says `row` or `step`.
  The `A1 setup` cell still moves the setup focus.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- patterns: the setup line replaces the setup panel.
- keyboard: N and Alt+N move the setup focus. The clear field uses L or Enter.
- screen-layout: the setup line focus. The side panel requirements go.
- screen-help: help names the setup focus keys and `pattern setup`.
- controller-reach: the pattern knobs act on the whole Pattern screen.
- midi-learn: learned edit knobs follow the setup focus.
- chopping: pattern setup no longer opens on Chop.

## How to check

Use a project with a pattern. Repeat at 80x26 and 120x40.

### Keyboard

1. [F5] → `PATTERN` → [N] → «[SETUP]» and a bright «bars» field.
2. [L] → «bars» grows by one. [K] → «record quantize» is bright. [L] → the next grid.
3. [K] [K] → «clear» is bright. [L] → the clear question. [Esc] → the question closes.
4. [Esc] → «[SETUP]» goes. The Pattern screen stays open.
5. [F2] → `PADS` → [Alt+N] → `PATTERN` with «[SETUP]».

### SMC-PAD

1. Screens view → [pattern] → `PATTERN`.
2. Turn knob 5 → «bars» changes without a setup cell. Turn knob 2 → the tempo changes.
3. PAD BANK + [A1 setup] → «[SETUP]». PAD BANK + [P1] → the focus ends.

### Sound

The change needs no new WAV. It changes where the owner edits the settings, not the sound.
