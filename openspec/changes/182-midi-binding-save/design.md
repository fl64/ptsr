## Save Order

Build the new bindings in a copy. Save the copy before it replaces the live bindings. A reset writes the bindings and the seeded device list in the same file update. Publish the changed groups together.

The rule applies to explicit edits: learn, a step of a pad or bank run, clear, reset, and SMC-PAD layout review. Startup seeding and migrations stay as they are. A layout review still checks that its choices are current before it saves.

## Failure Cases

- No user path, unreadable TOML, write failure or rename failure: do not publish the copy. Report the failure. Keep the pending edit or let the owner open it again.
- A failed run step must not move to the next item. Earlier saved steps stay saved.
- If saving the reset fails, neither the bindings nor the seeded device list changes.
- Other profiles and other settings stay the same.

## Batch Decision

Keep the existing setup of SMC-PAD relative encoders at connection time. The binding editor writes only to the computer's user config. It does not write device presets.

## Open Questions

None for this change.
