## Why

On the Pattern screen, the owner writes a step in a slow way. The owner moves the time cursor and then hits a pad.
Four kicks need four cursor moves. No mode makes the 16 pads the 16 steps of one sound, as on a drum machine.
Pattern work also uses Alt chords and a separate pattern Undo key. The owner must remember them.

## What Changes

- `Enter` on the Pattern screen starts and ends Step Edit. F7 still works for one release and shows `· step edit moved to Enter`.
- Step Edit opens in pads = steps. The 16 pad keys and the 16 SMC-PAD playing pads are the 16 steps of the selected row on the visible page.
  A hit adds or removes that step. A new step plays the pad once. A removal is silent.
  Keyboard Shift gives full velocity. The SMC-PAD gives the hit velocity.
- `Tab` switches to pads = sounds, the current mode: J/L move the time column and a pad changes its own hit there.
- The badge says `STEP · pads = steps of kick` or `STEP · pads = sounds`. In pads = steps, the beat row shows the pad key over each step.
- Right-hand keys on the Pattern screen: J/L step, I/K row, U/O bar page, Y/H finer or coarser view. Tap tempo stays on Alt+B.
  Backspace deletes the hit at the cursor. Backspace held with a pad erases that pad.
  Ctrl+Backspace clears the selected row after a question.
- Alt+E, Alt+N, Alt+Up, Alt+Down, Alt+Z and F7 still work for one release. Each shows its new key in the notice row.
- Ctrl+Z and Ctrl+Y undo and redo the latest owner action on the Pattern screen, passes and steps included, in time order.
- In Step Edit, SMC-PAD knob 1 moves the step. Outside Step Edit it selects the row (175).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- patterns: pads = steps, the pads mode switch, delete at the cursor, clear a row, one Undo history on the Pattern screen and the steps render.
- keyboard: Enter for Step Edit, right-hand Pattern screen keys, Tab for the pads mode and moved-key notices for the old keys.
- screen-layout: pad keys over the steps and the pads mode badge.
- screen-help: help names the pads mode and the new keys.
- controller-reach: SMC-PAD pads and knob 1 in Step Edit.

## How to check

Use a project with a kick on pad 1 and a snare on pad 2. Repeat at 80x26 and 120x40.

### Keyboard

1. [F5] → `PATTERN` → [Enter] → «STEP · pads = steps of kick» and the keys `1 2 3 4 Q W E R …` over the steps.
2. [1] [3] [Q] [E] → four kicks on steps 1, 3, 5 and 7. Each new step sounds once.
3. [K] → the snare row → «pads = steps of snare» → [W] → a snare on step 6.
4. [Shift]+[1] on an empty step of the kick row → a loud step. [1] again → the step goes, silently.
5. [Tab] → «STEP · pads = sounds» → [L] → the time column moves → [2] → the snare hit at that column changes.
6. [Ctrl+Z] → the last step comes back. [Ctrl+Y] → it goes again.
7. [Enter] → Step Edit ends. [F7] → Step Edit starts and the notice says «step edit moved to Enter».

### SMC-PAD

1. Screens view → [pattern] → `PATTERN` → PAD BANK + [edit steps] → «STEP · pads = steps of kick».
2. Hit [P13] [P15] softly → two soft steps. Hit [P1] hard → a loud step.
3. Turn knob 1 → the time column moves.
4. PAD BANK + [P2] Undo → the last step comes back. PAD BANK + [P1] → Step Edit ends.

### Sound

Listen to `renders/176-pattern-steps.wav`: a one-bar beat written only in pads = steps.
The kick steps are loud, the hat steps alternate soft and medium, and the snare is medium.
Each hit starts on its step without clicks or doubled hits.
