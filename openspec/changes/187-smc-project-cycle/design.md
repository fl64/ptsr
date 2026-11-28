## Test Scope

Use generated audio, a temporary projects root, the background decoder and the offline audio callback. Use the shipped profile and production input dispatch. Start without a project. Use only raw SMC-PAD input for commands. Release PAD BANK for playing pads. Test data SHALL not replace a project action or a callback result.

Save to disk, then open the saved project in a fresh app with its saved bindings. Use Hold panel for the first part and the second pad layer for the reopen. Verify the restored pad, the FX value, the A1 event and audible output. No test opens a live JACK stream or writes the controller preset.

## Limits

Output and microphone recording need a live source. The offline path loads a file and records A1 events. The owner tests live audio and the physical controls. The first dated project starts in a directory with no project. With projects in the list, P4 opens the selection and the current new-name route uses keyboard text.

## Open Questions

None for this test change.
