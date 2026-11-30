## File task

Use the current screen group as the first group on Files. Insert the idle Pattern group after it. Keep the active Pattern controls first during count-in, recording, finish and erase. The renderer can omit the later groups when space is short.

Give the warning for a newer Undo step its own notice kind. Give Pattern controls first place only for that visible notice. Use the current notice and its existing expiry rules. Keep the placement controls first when a file is in hand.

## Catalogue

Add a Files case with the key labels of a terminal without kitty keys. Use the same label format as the program. Check the ordinary case and the file-in-hand state at both supported sizes.

## Checks

| Case | Check | Result |
| --- | --- | --- |
| Newer edit blocks Pattern Undo | Screen test passed | Pattern controls come first. |
| Warning expires, is hidden or another warning takes its place | Screen and notice tests passed | Files controls come first again. |
| File in hand during the warning | Screen test passed | Placement controls stay first. |
| Active Pattern pass | Screen test passed | Pass controls stay first. |
| Unrelated warning | Screen test passed | Files controls stay first. |

## Open questions

None.
