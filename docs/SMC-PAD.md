# Set up the SMC-PAD

1. Connect the device over USB.
2. Use SHIFT and the printed PAD3 for a latched panel, or PAD5 for a held panel.
3. Open F1 and select Controller. On SMC-PAD, check for `encoders ready`.
4. Open F12 MIDI. The verified USB device offers `SMC-PAD PAD BANK`.
5. With `Bank panel` on preset 3, tap PAD BANK once for commands and again to play.
   The panel follows the lamp, including when you start with the lamp on.
   With `Hold panel` on preset 5, hold PAD BANK to show the panel. Hit a cell during the hold.
   Release PAD BANK to return to the playing grid. Pads play without a hold on
   either device layer. With `Off`, the first pad hit on each layer updates the panel.

If a saved map has old assignments, select `SMC-PAD layout review` in F12 MIDI.
Compare the current and proposed roles. Accept the roles to replace.
Chop knob 7 offers Auto cut amount for the previous Threshold role. Other owner roles stay.
The review also offers the knob roles of changes 221 and 223. Bank 2 knobs 1 to 7 then do
the same as bank 1, so the PAD BANK lamp does not change a knob. On FX, knobs 7, 5, 3
and 6 change rows 1 to 4, and knob 6 changes the return. On Pads, knob 2 selects the
page and knob 4 the bank. On Settings, knob 3 selects the tab. On Files, knob 2
jumps to the next first letter, knob 3 selects the target pad and knob 4 its bank.

The device Note Repeat uses its own clock. Leave it off when you use ptsr.
The supported repeat path is ptsr Note Repeat in change 100.

SHIFT with the printed PAD13–16 changes transpose or octave. If ptsr reports
shifted pads, reset transpose and octave on the device. If it reports another
preset, select preset 3 or 5. See the [hardware map](plans/SMC-PAD-INTEGRATION.md#1-what-the-smc-pad-gives-the-computer).

See [SMC-PAD paths](CONTROLLER-PATHS.md) for button and pad routes.

## Presets

The device keeps 8 presets. SHIFT with the printed PAD1–PAD8 selects one.
A preset holds what each pad, knob and button sends.

| Preset | Pads | PAD BANK |
| --- | --- | --- |
| 3 user | Note pads on channel 10 with velocity in both banks | Latches on the measured unit. |
| 1 Performance, 4–8 user | Note pads on channel 10, the same in each preset | Shows the second bank only during a hold |
| 2 DAW | Mackie Control (MCP) pads | Latches. ptsr does not support this preset. |

ptsr sets only the 16 knob records in the active supported preset to relative steps.
Preset 3 and preset 5 use CC 30–45. The PAD BANK lamp shows the second bank.
Preset 3 keeps the lamp on until the next tap. On preset 5 it follows the hold.

## Check the layout

These routes describe the factory layout of change 216. Physical checks remain open.
Use a disposable project with a break on pad 13 and a different sound on pad 14.
P numbers are the numbers printed on the device. Each cell shows its number.
Use preset 3 unless the step names Hold panel.

1. On Pads, close the panel. Press LEFT or RIGHT to change banks. Turn knob 1 to select pad 13 without sound.
2. Tap PAD BANK. Press P13 Chop pad. Turn knob 2 to zoom.
   Turn knobs 3 and 4 for slice bounds. Turn knobs 5 and 6 for trim.
3. Press P9 Cursor step. Turn knob 1 or press P10 Next slice to select a slice.
4. Press P13 Auto cut to select By hits or Equal. Turn knob 7 to change the amount. Hand cuts must ask before replacement.
5. Press P8 To pads. The target pads appear. Press P14 to place the slices from that pad.
6. Repeat To pads. Press P4 By hand. Hit target pads 13 and 10. Check that each hit puts its slice on the pad at once and plays it. Press P2 Undo once. Check that pad 10 gets its old sound back. Press P1 Place off.
7. On an action page, press P1 Screens, then P6 Help. Check the current controller roles. Press P1 Close.
8. Open Pads. Press RIGHT for Edit. Press P13 Tone, P14 Sound, P15 Envelope, P16 Filter, P9 Pad FX or P10 Source.
   Check the selected parameter page and knob strip. The cells must not open keyboard pad edit.
9. Return to the Pad page. Press P6 Mark all 16. Change Play mode with P9. Press P1 Mark off.
   Check that the marks clear and the changed play mode stays. Undo must restore the old values.
10. Press P11 Copy pad. Hit empty target P14 without changing layers. Repeat with an occupied target.
    Press P1 No to keep the target. Repeat and press P4 Yes. Play the source and target.
11. Open Pattern. Turn knob 4 to set tempo. Use RECORD to record a pass.
    Press P5 Place hits. Close the panel, hit steps, reopen it and press P1 Place off. Check that the hits stay.
12. Start playback. Turn knob 8 in each bank. Listen for smooth volume changes. Press STOP and check that playback pauses.
13. Repeat a screen change with Hold panel, then with Off. Count PAD BANK, reveal hits and action presses separately.
    Check that a hit cell flashes and that releases keep their original sounding pads.

See the [target routes](CONTROLLER-PATHS.md#target-routes) for playing-layer targets 1 to 4.
Record physical results separately from automated checks.

See [change 126 checks](../openspec/changes/126-knob-layout/proposal.md)
for the full knob and keyboard pass. Listen to the transport reference at
`renders/92-command-panel.wav`.
