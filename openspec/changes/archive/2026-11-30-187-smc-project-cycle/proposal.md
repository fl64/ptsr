## Why

Separate route tests do not prove that a project survives the full SMC-PAD workflow.

## What Changes

- Test the first dated project, file load, Chop and Assign, pad and FX edit, A1 record, Save and Exit.
- Load the same project with a fresh app and the saved map. Use the second layer with Hold panel off.
- List the physical and listening checks separately. Keep all routes unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- controller-reach: cover the complete project workflow through raw MIDI.

## Owner Test

Follow the SMC-PAD project cycle in `docs/LIVE-CHECKS.md` at both sizes. Use a disposable projects root with no project and a sample you can use. No new WAV is necessary. Listen to the pad and the restored A1 loop from that project.
