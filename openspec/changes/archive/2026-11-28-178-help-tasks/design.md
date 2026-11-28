## Decisions

- The owner approved one PR for 175–178 on 2026-11-27.
- The owner checks batches later, not each change (2026-11-28).
- Recipes are data: a title, up to three steps, and for each step a list of actions. The drawing names each action through the effective keyboard binding or, after an SMC-PAD input, through its SMC-PAD route. So 176 and 177 can change keys without a change to the recipe text.
- A step that has no binding shows `none` and the action name.
- The `more` line belongs to one recipe. Enter opens it on the keyboard. Knob 1 selects a recipe and P4 opens it on the SMC-PAD, as P4 is the Yes or Apply cell.
- The `KEYS` tab replaces today's Help tab. It keeps the page and offset rules of "Full help remains readable across pages".

## Recipe sets

The sets come from `docs/USER-STORIES.md`. Each set has six recipes or fewer.

| Screen | Recipes |
| --- | --- |
| Pattern | Record a beat · Write steps · Change one hit · Erase a pad · Length, tempo and grid · Undo |
| Pads | Play pads · Load a sound onto a pad · Set up a pad (Pitch Gate `more` line) · Copy or swap pads · Change the bank · Undo |
| Chop | Chop a break · Move a slice bound · Listen to a slice · Assign the slices to the pads · Undo |
| Files | Find a sound · Listen to a file · Load it to a pad · Take a file to place it |
| FX | Select an effect slot · Change a value · Send a pad to an effect |
| Settings | Select a tab · Change a value · Bind a MIDI control |

Pattern recipe steps use the planned keys of `docs/plans/KEYMAP-CLEANUP.md` §8 and `docs/plans/SMC-PAD-INTEGRATION.md` §2.5 through their actions.

## Open questions

- Tab order: the owner text lists `CONTROLLER` third and `MESSAGES` fourth. Default: that order. Today `MESSAGES` is second.
- Recipes for Pad Edit and Chop Edit modes: default, the screen set plus one "Leave the edit" recipe.
