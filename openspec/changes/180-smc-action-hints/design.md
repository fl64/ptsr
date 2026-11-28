## Batch Scope

The owner requests one PR for the SMC-PAD work. Each change has its own requirements, tests and local commits. The owner and the developer will prepare the PR together after the local checks.

The controller must reach each setting in the interface, including MIDI bindings. Typed text still needs the keyboard. Keep current keyboard paths. Do not add sound features, write a device preset or change CI.

## Assign and Exit Recovery

Use the panel state to select the Assign hint. Use the same hold availability check as the panel. If the target menu is visible, show Back to targets instead of Apply.

Exit recovery already takes its answers from either pad bank. Use the physical pad numbers in both its question and mode line. Do not change the saved data or the exit retry path.

## Risks and Checks

- A short line can hide one action. Check both screen sizes with both inputs.
- The USB hold can be off or unavailable. In both cases check reveal, then the action.
- Back from the menu must keep the plan. Cancel from the target panel must discard the plan without changing any pad.
- A save refusal must leave the same project and edits. Check the existing retry and Back tests.

## Open Questions

None for this change.
