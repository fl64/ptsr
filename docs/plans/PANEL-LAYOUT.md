# Command panel layout

This plan describes the proposed factory layout. The active OpenSpec change contains the requirements.

## Pages

Read each row from left to right in the order printed on the controller. An empty cell has no label. The panel has four pad rows at both 80×26 and 120×40. Each group has one purpose. The grid needs no group caption, extra divider or footer legend. The header shows all available pages in navigation order. It uses brackets for the current page. Screens keeps its magenta header. Text and symbols identify recording, selection and replacement in monochrome.

| Page or mode | P13–P16 | P9–P12 | P5–P8 | P1–P4 |
| --- | --- | --- | --- | --- |
| Chop: Sample | By hand · In order · — · — | Trim start · Trim end · Reset trim · Trim silence | Cut by hits · Fewer hits · Equal parts · Clear cuts | Close · Undo · Redo · — |
| Chop: Slice | Prev slice · Next slice · Cursor step · — | Play range · Loop · Hear as pad · — | Cut here · Join left · Join right · — | Close · Undo · Redo · — |
| Screens | Pads · Chop · Patterns · FX | Settings · Help · — · Exit | Save · Project · Files · — | Close · Undo · Redo · — |
| Pads: Play | — · — · Rec mic · Rec output | Pad grid · Wave view · Pin wave · — | Play mode · Pitch gate · — · — | Close · Undo · Redo · — |
| Pads: Edit | Tone · Sound · Peak -1 dB · — | Envelope · Filter · Pad FX · — | Source · Chop pad · — · — | Close · Undo · Redo · — |
| Pads: Organize | Mark pad · Mark bank · — · — | Copy pad · Swap pads · — · — | — · — · — · Clear pad | Close · Undo · Redo · — |
| Files | Star folder · — · — · — | Load to pad · Take file · — · — | Listen · Chop file · — · — | Close · Undo · Redo · — |
| Patterns: Record | — · — · — · Clear pat. | Tap tempo · Metronome · — · — | Record · `Erase hits` · — · — | Close · Undo · Redo · — |
| Patterns: Steps | — · — · — · Next hit | Grid - · Grid + · Rows · — | Step edit · Steps/sounds · — · — | Close · Undo · Redo · — |
| FX | Mute return · — · — · — | — · — · — · — | — · — · — · — | Close · Undo · Redo · — |
| Settings | — · — · — · — | — · — · — · — | Selected row · — · — · — | Close · Undo · Redo · — |
| Help | — · — · — · — | — · — · — · — | Up · Down · — · — | Close · — · — · — |

## Modes

A mode appears only after the player starts an operation. LEFT and RIGHT on an ordinary page do not open modes.

| Page or mode | P13–P16 | P9–P12 | P5–P8 | P1–P4 |
| --- | --- | --- | --- | --- |
| To pads | By hand · In order · — · — | — · — · — · — | — · — · — · — | Cancel · Undo · Redo · Apply |
| Select a pad | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · Undo · Menu · — |
| List | — · — · — · — | — · — · — · — | — · — · — · — | Close · — · — · Open / Pick |
| Question | — · — · — · — | — · — · — · — | — · — · — · — | No / Close · — · — · Yes / Retry |
| Learn | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |
| SMC map | — · — · — · — | — · — · — · — | Choose · `Remove` · — · — | Close / Cancel · — · — · Confirm |
| Text input | — · — · — · — | — · — · — · — | — · — · — · — | Cancel · — · — · — |

## What P1 does

- Use **Close** to dismiss the panel, Help, a list or the current editor.
- Use **Cancel** when one press drops a target, cancels a count-in, or abandons a pending operation. Before a change of mode, read the next action on P1.
- Use **No** when P4 accepts a question. For a save error, show the available recovery actions by name.
- With Help over a placement plan, P1 closes Help first. The plan stays active. The next P1 on the plan cancels it. P2 restores a completed edit through Undo when applicable.

¹ P4 creates a project when the list is empty. It selects a folder in the path list.

## Working routes

- In Chop, Sample acts on the whole recording. P9–P12 set or reset the trim. P5–P8 detect hits, adjust detection, cut equal parts or clear cuts. P13 or P14 starts placement by hand or in order.
- Slice acts on the selected piece. P9–P11 control the play range, loop and preview sound. P5–P7 cut or join. Knobs 3 and 4 move the slice bounds. On a keyboard, use Ctrl+Left/Right and Alt+Left/Right. Switching between pages keeps the playing loop.
- With Preset 3, press PAD BANK to leave the command layer. Hit a target pad. Press PAD BANK again for Apply or Cancel. An occupied target shows its old sound before replacement. Closing Help or switching the layer keeps the plan.
- During placement, LEFT opens Screens. P1 or Esc returns to To pads without changing targets. P3 runs Redo directly. With Help above that menu, close Help before closing the menu. With the panel closed, LEFT and RIGHT change the target bank.
- Outside placement, the Chop playing layer shows and plays slices. Saved assignments do not change their order. A later slice page changes the available slices. The project bank stays put. The recording boundary on entry to Chop belongs to change 214.
- On Pads, microphone and output recording are neighbors. The view controls sit together. Edit groups pitch and level, effects and envelopes, then sample source. Peak adjustment names the number of linked pads before it changes their gain. It keeps their volume controls and the source file intact.
- Files shows the destination for immediate loading. Taking a file allows a later target selection. FX identifies the selected shared return. Settings names the action of the current row. Help uses the same scrolling controls on all four tabs.
- Patterns separates record controls from step entry. The fixed count-in appears next to the recording status. Knobs keep their time, row, bar, tempo, grid, quantize, strength and master roles.

## Compatibility

The tables describe the factory map. Preserve custom bindings. Show the action that the current mapping will actually run. Dim peak adjustment when no matching pad exists. Test keyboard and raw MIDI routes with the real controller profile.
