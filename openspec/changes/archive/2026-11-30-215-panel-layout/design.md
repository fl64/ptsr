## Context

The owner uses the printed SMC-PAD positions to find related actions. The working pages and the operation modes have different entry routes. Both use the same physical grid. The full factory map is in [Command panel layout](../../../docs/plans/PANEL-LAYOUT.md).

## Decisions

- Keep Screens, three Pads pages, Files, two Chop pages, two Patterns pages, FX, Settings and Help. Use arrows to browse the working pages of the current screen. A page change alone must not start Edit, recording, placement or playback.
- Keep To pads as one operation. On Sample, P13 starts manual placement and P14 starts ordered placement. Use P13 and P14 for the same methods during the plan. Pressing the selected method leaves the plan intact. If switching methods would discard work, show the consequence before discarding the plan.
- Use all 16 target pads with the command panel closed. With the panel open, P4 applies the plan when targets exist. Keep the replacement question and Undo. A question covers the plan. Declining a replacement keeps the plan.
- With To pads open, LEFT opens Screens and preserves targets. P1 or Esc returns to To pads. P3 remains Redo. Without the panel, LEFT and RIGHT keep the existing target-bank controls.
- Resolve the top input owner once for the P1 label and action. Use Close to dismiss a panel or Help. Use Cancel to discard pending placement or count-in. Use No to decline a question. Retain a more specific existing recovery action when a save fails. Show the action that one press will take. Do not label a completed edit as cancelable.
- Preserve the key, pad and knob routes for existing actions. Controls that need text keep their text-entry rules. Use the existing shared microphone capture action for the new panel cell. Distinguish a one-press toggle from the dedicated hold control.
- Peak adjustment from Pad Edit uses the selected pad's slice and reports the number of affected pads. Find the same targets as the existing Chop operation. Preserve source data, pad volume and a single undo step. Disable the operation when there is no matching slice.
- Keep the user's learned assignment. Show its actual label in the panel and hints. Continue to deliver an earlier Gate release to its original pad when a screen, page or layer changes.
- Leave the four rows at their usual size. At both widths use the existing pad borders. Add no group captions beside or under the grid.
- Entering Chop during pattern capture and the slice-only playing layer belong to change 214. This change specifies menu actions. It does not change the audio capture boundary.

## Integration checks

- Preserve custom maps, including the earlier single-page Pads map. The factory Organize page uses the next available Pads action page.
- Keep held pad releases when browsing pages or changing the bank. Preserve Preset 3 and hold profiles.
- Close Help before canceling the operation below it. Declining replacement keeps the plan.
- Repeating the active placement method keeps its targets. Changing methods uses the existing discard question.
- Peak adjustment on Pads follows its selection even when Chop has another selected slice. Keep the Chop keyboard and custom-map action.
- Test the microphone toggle through the existing capture dispatcher. Retain the hold control.
- Support now: manual and ordered plans keep targets and the bank through Screens, Help and their exit controls. Test both devices and terminal sizes.
- Preserve: questions take priority, old Gate releases reach their original pad, and target-bank movement works with the panel closed.
- Preserve: reopening the same placement method keeps targets. Reject the alternative P3 Menu route because it would remove direct Redo.

## Cut position

Cut here and M use the stationary edit cursor during playback and while stopped. The playhead only shows the active sound position. Availability uses the same cursor as the cut action. A cut keeps playback active.

## Dependencies

Change 213 introduces page browsing. Reconcile this delta with its effective specification after change 213 reaches master. Keep its keyboard arrows and square brackets. Show all available page names in navigation order, as the owner requested. Change 211 supplies the Preset 3 layer signal. Test both latching and hold profiles.

## Open questions

- The physical walk and the runtime checks in tasks.md remain open.
