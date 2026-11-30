# SMC-PAD paths for current stories

This table covers the headings in [User stories](USER-STORIES.md).
It describes the SMC-PAD profile and the factory command panel through change 215.
Raw MIDI tests check these paths. Physical press counts remain open.

## Count a command

On verified preset 3, tap PAD BANK once to open the panel (one press).
A cell takes one more press. Tap PAD BANK again to play. The lamp and panel show the same bank.

The following hold counts apply to preset 5. The counts give **visible panel / hidden panel with reveal**. On verified USB,
F12 MIDI defaults to `Hold panel` (change 131). The panel shows while PAD BANK is
held, and a pad hit during the hold runs its cell. The hold counts as one press.
With `Off` or an unverified unit, the hidden count includes one PAD BANK press and
one hit to reveal the panel.

| Action | Panel visible | PAD BANK held | PAD BANK and a reveal hit |
| --- | --- | --- | --- |
| Action of the current view | 1 | 2 | 3 |
| Screens view cell | 2 | 3 | 4 |
| Action of another screen | 3 | 4 | 5 |
| Knob turn in the active bank | 0 | 0 | 0 |
| LEFT, RIGHT, PLAY, STOP or RECORD | 1 | 1 | 1 |

A reveal shows the actions of the current screen or mode. LEFT and RIGHT move one group at a time. Screens is the leftmost group. A screen hit opens that screen and shows its
actions. The bottom row is the control row on every view (change 134). It has
P1 Close, No or Cancel, P2 Undo, P3 Redo and P4 Yes or Apply. P1 first leaves an active
mode, such as erase or a copy in hand, and keeps the screen (change 138). The P numbers are the numbers
printed on the device. With an SMC-PAD connection, the pad grid, the side panel,
messages and Help use the same numbers. The keyboard key shows in the pad corner.

A visible panel takes LEFT and RIGHT. Without a hold, LEFT and RIGHT change a
bank, a page or a folder.
The counts below start on the named action page. From Pads Play, RIGHT opens Edit.
A second RIGHT opens Organize. Count each page press separately.
Count KNOB BANK separately if a turn needs the other knob bank. Count target pad
hits separately. A visible modal question takes P1 (No) or P4 (Yes) without a
hold, from either device layer. No reveal hit is necessary.

### Restore SMC-PAD control

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open recovery | F12, MIDI, `reset to profile` | On an idle work screen, PAD BANK and P4 (2) |
| Browse the map instead of a reset | F12, MIDI | From the recovery question, P5 on either layer (1) |
| Move through the editor | Up or Down (1) | LEFT or RIGHT (1 per row). P5 on a group (1). |
| Learn one control | Enter, touch a control, Enter | P5, hit a control, release it, P4 (3). A knob turn counts as zero. |
| Forget a saved control | Backspace, Enter (2) | P6, P4 (2) |
| Review a layout update | Enter, Enter (2) | P5 on an update row, P4 (2) |
| Keep the map or go back | Esc (1) | P1 on either layer (1) |
| Restore the default map | Enter (1) | Release the entry pad, then press P4 on either layer (1) |

Recovery does not need Hold panel or working encoders. The question names the controller. The reset applies to the shared SMC-PAD map, not to other controller models. It does not change a device preset. With a failed save, the old map and the question stay. When another mode uses P4, finish that mode first.

After an SMC-PAD input, hints and questions name SMC-PAD controls. After a key, they
name keys. The line under the LEFT and RIGHT hint shows the active mode, its next
step and its cancel control. It stays after the PAD BANK release.

| User story | SMC-PAD route and command counts | Exception or limit |
| --- | --- | --- |
| Terms | Read the screen and pad labels (`0/0`). | Observation. |
| Two hands | Playing pads trigger sound. LEFT and RIGHT select banks (`1/1`). Knob 8 controls master in both banks (`0/0`). | Pad hits are separate. |
| SMC-PAD command panel | Enter with PAD BANK. Use an action of the current view (`1/3`). LEFT and a screens view cell (`2/4`). RIGHT returns to the actions. | The USB shortcut can omit the reveal hit. |
| Chop the sound of a pad | Select a pad. Pads Edit P6 `chop pad` (`1/3`). Knob 1 moves the cursor. Sample has cutting and placement methods. RIGHT opens Slice with P5 `cut here` (`2/4`). PLAY previews (`1/1`). | Count page presses, target pads and answers separately. |
| Edit a pad | Select a pad. On Pads Edit, P13 Tone, P14 Sound, P9 Envelope, P10 Filter, P11 Pad FX or P5 Source opens the editor (`1/3`). With the panel hidden, LEFT or RIGHT changes the parameter page (`1/1`). Turn knobs 7, 5, 3 and 6 for values (`0/0`). E1 selects a pad without sound. | P1 Close keeps the values. |
| Read modes and operation results | Pads Copy or Back (`1/3`). Screens Help (`2/4`). In Help, LEFT and RIGHT select tabs and P5/P6 move (`1/1`). | Badges, results, and current knob roles are observations. |
| Read pad playback | Hit a playing pad. Read PLAY (`0/0`). | Pad hits and releases are separate. |
| Your own keys | Edit `~/.config/ptsr/keymap.toml`. | Keyboard-only document edit. |
| The splash screen | Open a screen from the screens view (`2/4`). Play a pad in the playing layer. | Splash text is an observation. A silent hit keeps it open. |
| Play a beat | Hit playing pads. PLAY and STOP control transport (`1/1`). Hold PLAY for the metronome (`1/1`). Screens Patterns, then Record P9 `tap tempo` sets tempo (`3/5` for the first tap). | A Gate release belongs to its original pad. |
| Name a pad | Press `Ctrl+N` and type a name. | Keyboard-only text entry. |
| Copy a pad without a growing name | Organize P9 Copy pad (`1/3`). Hit a target pad. Organize P8 Clear pad and P4 Yes (`2/4`). Screens Save (`2/4` from Play). Fixed Undo (`1/3`). | Read the generated name. |
| A project for a track | Screens P6 Project (`2/4` from Play). Turn E1. P4 opens the project (`1/2`). With no project, P4 creates a project with a date name (`1/2`). | A typed name needs keyboard text. |
| Load a sound onto a pad | Screens P7 Files (`2/4` from Play). E1 moves through entries. With the panel hidden, LEFT or RIGHT changes folders (`1/1`). Files P9 Load to pad or P10 Take file (`1/3`). | The file filter needs keyboard text. Count the target separately. |
| Set up a pad | Open a parameter page from Pads Edit (`1/3`). Turn E7, E5, E3 and E6. Pads Play has Play mode and Pitch gate. Organize has Copy pad and Clear pad. | P1 closes the editor. P1/P4 answer a question. |
| Mute groups: the closed hat stops the open hat | Pads Edit P13 Tone (`1/3`). Turn E3 for the mute group (`0/0`). | Listen to the pad hits. |
| The pad panel in a small window | With the panel hidden, LEFT or RIGHT selects the edit page (`1/1`). Knobs 7, 5, 3 and 6 change values, also with the edit closed (`0/0`). | Read bank 1 and the master line at the bottom. |
| Effects: drive, reverb, delay | Screens P16 FX (`2/4` from Play). With the panel hidden, LEFT or RIGHT selects a slot (`1/1`). E2–E4 edit the slot. Pads Edit P11 Pad FX opens the sends (`1/3`). E5 and E3 set the sends. | Listen to each send. |
| Undo a change to the pads | Fixed Undo (`1/3`). The notice says what came back. | Undo is grey with nothing to undo, and a press says «nothing to undo». |
| What is set on a pad | Screens Pads (`2/4`). Hit a pad (`0/0`). Pads Play P5 Play mode (`1/3`). The cell shows the mode. | Read pad state and values. |
| Waves on the pads | Pads Edit P5 Source (`1/3`). Turn E5 and E3 for pad region start and end (`0/0`). | Wave drawing is an observation. |
| One look for the screens | Screens Pads, Files, or Chop (`2/4` each). | Read the current page and list in the knob strip. |
| Hide the pads | Pads Play P9 Pad grid (`1/3`). From another screen, Screens Pads, then P9 (`3/5` from its first action page). | The cell shows the grid state. |
| Set up a pad with the X-Session Pro | Use the X-Session profile and its controls. | Other-device story. |
| Chop a break | Screens Chop (`2/4`). E1/E2 move cursor and zoom. E3/E4 move slice bounds, E5/E6 trim the sound. E7 sets the hit level. Sample offers Cut by hits, Fewer hits, Equal parts, Trim silence and Clear cuts (`1/3`). RIGHT to Slice, then P5 Cut here, P6 Join left or P7 Join right (`2/4`). | Select a slice before a join. Replacing hand cuts asks first. |
| Keyboard and controller pads on Chop | Hit playing pads to select or assign. With the panel hidden, LEFT and RIGHT turn the slice page until a slice lies on a pad (`1/1`). Then they select a pad bank (`1/1`). | Pad hits and releases are separate. |
| Select what plays | Chop Slice P9 Play range, P10 Loop or P11 Hear as pad (`1/3` each). The cells show their states. PLAY and STOP control preview (`1/1`). | The playback bar is an observation. |
| Move the bounds of a slice | Turn knobs 3 and 4 for slice start and end (`0/0`). | Steps follow the wave view. |
| Bounds in edit mode | Chop Slice keeps E3/E4 for slice bounds and E5/E6 for trim. Pads Edit P15 Peak -1 dB adjusts the selected slice pads (`1/3`). Ctrl+G keeps the Chop action. | Read the bound indicator and the target count. |
| Assign the slices to the pads | Sample P13 By hand or P14 In order (`1/3`). Select targets, then P4 Apply. The same method cells retain or change the method. P2/P3 undo or redo a target choice (`1/3`). | Count layer switches, target hits and replacement answers separately. |
| Assign mode ignores the rest | During To pads, LEFT opens Screens. Two RIGHT presses reach Slice. P10 Loop retains the plan and reports the refusal (`4/6`). | Keyboard Alt+O, Alt+P and Ctrl+G retain the plan. P1 closes the menu before canceling placement. |
| Swap pads | Pads Organize P10 Swap pads (`1/3`). Release PAD BANK and hit any of the 16 pads. | Count page presses and the target separately. |
| Select file, copy and swap targets without a hit sound | Files P10 Take file, Organize P9 Copy pad or P10 Swap pads (`1/3`). Use the playing layer to hit a target. P1/P4 answer (`1/2`). | The target hit stays silent. |
| Controller commands and the next pad hit | Organize P10 Swap pads (`1/3`). With the panel hidden, use LEFT or RIGHT on Pads (`1/1`), then select a target pad. | Check input order and Gate release. |
| MIDI knobs | Screens P9 Settings (`2/4` from Play). With the panel hidden, RIGHT selects the MIDI tab (`1/1` per tab). E1 selects a row and E2 changes a setting. P5 Selected row acts as Enter (`1/3`). | Enter opens the layout review for saved maps with legacy roles. |
| Bind the controller directly on the screen | [MIDI editor](#restore-smc-pad-control): P5, control, release, P4 (`3/3`). P1 cancels. | Shared SMC-PAD map only. |
| Record sound | Hold RECORD for microphone (`1/1`). Pads Play P15 Rec mic or P16 Rec output toggles that source (`1/3`). See [Stop an output recording](#stop-an-output-recording). | Place recorded sounds using the playing layer. |
| Session | Screens Save (`2/4`). Screens Exit (`2/4`). P4 leaves or P1 stays (`1/2`). | Read the save state. |

## Change a Chop bound with a pad cell

1. Turn bank 1 knob 1 to the required point.
2. On Chop Slice, press P5 Cut here to cut at the stationary cursor, also during playback.
3. To trim the sound, use Sample P9 Trim start and P10 Trim end, or turn E5 and E6.
   P12 `trim silence` moves the trim to the first and the last sound.
   P11 Reset trim restores the full range. P8 Clear cuts asks first when hand cuts would go.
4. Return to Slice with RIGHT.
5. To join the selected slice with the slice on its left, press P6 Join left.
   To join it with the slice on its right, press P7 `join right`. A dim cell has no neighbour.

Press P4 to accept a visible question. Press P1 to cancel.

## Target routes

Start on the playing layer with the panel hidden. Select a source before Copy or
Take. In Files, select a file. In Chop, prepare one slice for each test.
Release PAD BANK and hit any of the 16 pads to place the item (change 134).
With a file, copy or swap in hand, P1 cancels, P2 undoes and P3 opens the menu.
During To pads, P1 cancels, P2 undoes, P3 redoes and P4 applies the plan.
P13 selects By hand and P14 selects In order. The selected method keeps its targets.
LEFT opens Screens. P1 or Esc returns to To pads without changing the plan.
With the panel closed, LEFT and RIGHT change the target bank.

The software counts below include PAD BANK switches and one target hit.
Each count gives **detected shortcut / reveal fallback**.
Count any Yes or No answer separately. For multiple targets, count each extra hit.

| Flow | Change 124 | Change 125, target 1–12 | Change 125, target 13–16 | Change 134, any target |
| --- | --- | --- | --- | --- |
| Copy, Take or file in hand | 4 / 5 | 3 / 4 | 4 / 5 | 3 / 4 |
| Assign one target and apply | 7 / 9 | 4 / 5 | 6 / 8 | 4 / 5 |

For the first row, use Pads Copy, Pads Take or Files Take. For Assign on change 124,
More and Commit follow the return to the command layer. From change 125, Apply on
the bottom row applies. Change 127 moves Apply to P4 and keeps the counts.
Change 134 makes all 16 pads targets on the playing layer.
Repeat with an occupied pad. Check the question and count P1 or P4 separately.
Record the actual device sequence. Physical press counts remain open.

### Replace a copy with a file

Start on Pads with a copy in hand and a file selected in Files.
On SMC-PAD, start on the second layer with the target panel visible.

| Input | Steps | Presses |
| --- | --- | --- |
| Keyboard | Press F6. Press Enter. Hit an empty pad. | 3 |
| SMC-PAD | P3 Menu, LEFT, P7 Files, P3 Menu, P10 Take file, PAD BANK, target pad. | 7 |

The badge changes from COPY to IN HAND. The target gets the file.

## Pads Sound strip

| Action | Keyboard | Visible panel / reveal |
| --- | --- | --- |
| Switch Sound and Rhythm | Alt+9 | Pads Play P10 Wave view (`1/3`) |
| Pin or release the selected sample | Alt+0 | Pads Play P11 Pin wave (`1/3`) |

Both controls stay on Play. Each takes one hit with that page visible.

## First A1 recording

The SMC-PAD counts give visible panel / PAD BANK held / reveal.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open the Pattern screen | F5 (1) | Screens P15 Patterns (2 / 3 / 4 from Play) |
| Start count-in | Ctrl+R (1) | Tap RECORD (1) |
| Cancel count-in on A1 | Esc or Ctrl+R (1) | Hold PAD BANK and press P1 (2). With Hold panel off or unavailable, press P1 in the second bank (1). Tap RECORD to cancel from either bank (1). |
| Finish a live pass | Ctrl+R (1) | Tap RECORD (1) |
| Play or reset the loop | Space (1) | PLAY to start, STOP twice while playing to reset (1 / 2) |
| Pause or resume A1 | Alt+Y or Alt+T (1) | STOP or PLAY (1) |
| Restart from the beginning while paused | Space (1) | STOP, then PLAY (2) |
| Set tempo from two taps | Alt+B twice (2) | Record P9 Tap tempo twice (2 after opening) |
| Change bars, record quantize or strength | N, then K to select and J/L to change (2 + presses) | Pattern E3, E6 or E7 (0) |
| Change tempo | Ctrl+Up or Ctrl+Down (1) | On the Pattern screen, turn E4 (0) |
| Select a pad row | Select the pad (1) | Turn knob 2 one detent per row (0) |

While A1 records, use the playing pads. Count those hits separately.

## Select and edit an A1 step

The first two lines show the position, loop length, grid, and recording quantize.
The grid marks the selected time column. Playback has a separate mark.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Move one step | Left/Right or J/L (1) | In Step Edit, turn E1 one detent |
| Move one bar in the overview | Up/Down or I/K (1) | Close the panel, then press LEFT or RIGHT (1 per bar) |
| Enter Step Edit at the selected step | F7 (1) | From Record, PAD BANK, RIGHT, P5 Step edit (3) |
| Select the next hit | K or Down (1) | On Steps, PAD BANK and P16 Next hit (2) |
| Toggle a hit | Press the pad key (1) | Release PAD BANK. Press the playing pad (1) |
| Undo the edit | Ctrl+Z (1) | Hold PAD BANK, press P2 Undo (2) |
| Return to the overview at the same step | Esc (1) | Hold PAD BANK, press P1 Close (2) |

During the same hold, P2 Undo and P1 Close each take one hit.
When the hold shortcut is off, use the second pad bank for commands.
The first command pad press shows a hidden panel. Press the command again.

## Pattern routes (177)

Start on the Pattern screen with a kick on pad 1, a snare on pad 2, a stopped transport and a hidden panel.
Pad hits count apart. A knob turn counts as zero. The SMC-PAD counts are with PAD BANK held.

| Route | Keyboard | SMC-PAD |
|---|---|---|
| Record a beat | Ctrl+R, hit pads, Ctrl+R (2) | RECORD, hit pads, RECORD (2) |
| Write four kicks | Enter, 1 3 Q E, Enter (2) | From Record: PAD BANK, RIGHT, P5 Step edit, release, P13 P15 P9 P11, PAD BANK, P1 (5 commands) |
| Add a ghost snare | 2, Enter, W, Enter (2) | From Record: P14, PAD BANK, RIGHT, P5 Step edit, release, P10 soft, PAD BANK, P1 (5 commands) |
| Erase a hit | Enter, W, Enter (2) | From Record: PAD BANK, RIGHT, P5 Step edit, release, P10, PAD BANK, P1 (5 commands) |
| Change the length | N, L, Esc (3) | Knob 3 (0) |
| Change record quantize during Step Edit | N, Down, Right, Esc (4) | Knob 6 (0) |
| Change strength during Step Edit | N, Down, Down, Right, Esc (5) | Knob 7 (0) |
| Move one time cell in either view | Left or Right (1) | Knob 1 (0) |
| Tap the tempo | Alt+B, Alt+B (2) | Record: PAD BANK, P9 Tap tempo, P9 Tap tempo (3) |

The keyboard writes the ghost snare at the default velocity. The SMC-PAD writes it at the velocity of the hit.
The Pattern knobs work in pairs: 1 step and 2 row, 3 bars and 4 tempo.
Knobs 5 and 6 are the view grid and record quantize. Knobs 7 and 8 are strength and master.
Turn E1 to move one step in either view. Turn E2 to select a row. The physical controller check remains open.

## Stop an output recording

Start with an active output recording. Close the command panel before you press STOP on SMC-PAD.

| Starting state | Keyboard | SMC-PAD |
| --- | --- | --- |
| Preview and A1 are idle | Alt+Y (1) | STOP (1) |
| Preview plays and A1 is idle | Alt+Y twice (2) | STOP twice (2) |
| A1 plays and preview is idle | Alt+Y twice (2) | STOP twice (2) |
| Preview and A1 play | Alt+Y three times (3) | STOP three times (3) |

The first press stops the preview if a preview plays. The next press pauses A1 if A1 plays.
The last press saves the take. A press to save before A1 pauses takes effect after the pause.

## Stop all sound

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Stop all sound | Ctrl+Period (1) | With the panel open, STOP twice (2). From the playing layer with Hold panel, hold PAD BANK, then STOP twice (3). |

With a Chop preview playing, press STOP once to stop the preview. Use two new presses for Panic.
Release PAD BANK to cancel the first Panic press. With the panel closed, use STOP for normal playback.

## Redo

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Redo an edit | Ctrl+Y (1) | P3 Redo (1 with the panel open) |
| Redo an Assign choice | Ctrl+Y (1) | To pads P3 Redo (1) |
| Open Screens during Assign | Left with the panel open (1) | LEFT with the panel open (1) |
| Return from the Assign action menu | Esc returns to To pads (1) | P1 Close returns to To pads (1) |

## Change the click level

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open Audio settings from Pads | F12 (1). Use Tab if needed. | From Play: PAD BANK, LEFT, P9 Settings (3). Release PAD BANK. Use LEFT or RIGHT if needed. |
| Select Click level from the first row | Down four times (4) | E1 turns (0 presses) |
| Change Click level by 5 percent | Left or Right (1 per step) | E2 turns (0 presses) |

## Select a root folder in Settings

Start on Paths with the root row selected.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open the folder picker | Enter (1) | P5 Selected row (1 with the panel visible, 3 with reveal) |
| Move the selection | Up or Down (1 per step) | E1 turn (0 presses) |
| Enter a folder or go to its parent | Right or Left (1) | RIGHT or LEFT (1) |
| Save the current folder or cancel | Enter or Esc (1) | P4 or P1 (1) |

## Open owner checks

Use [Live checks](LIVE-CHECKS.md) for the physical device, terminal composition,
and listening checks. The transport reference is `renders/92-command-panel.wav`.

## Control the shared FX returns

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open shared FX from Pads | F4 (1) | From Play: PAD BANK, LEFT, P16 FX (3) |
| Select the other slot | Tab (1) | LEFT or RIGHT with the panel closed (1) |
| Change Return from the first row | Down three times, then Left or Right (4) | E5 turn (0 presses) |
| Mute or unmute the selected return | M (1) | Hold PAD BANK and press P13 Mute return (2) |
| Return to Pads | F2 (1) | Hold PAD BANK, LEFT, P13 Pads (3) |

## Shape a pad sound

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open SOUND from TONE | Enter, Shift+Tab (2) | From Play: PAD BANK, RIGHT, P14 Sound (3). Release. |
| Set Pan, Fine tune, Velocity or Curve | Up or Down selects a row. Left or Right changes its value (1 per step). | Turn E7, E5, E3 or E6 (0 presses). |
| Tune one cent | Shift+Left or Shift+Right (1 per step) | Hold PAD BANK and turn E5 (1). With the hold shortcut off, turn E5 (0 presses). |
| Set Hold from SOUND | Tab twice to ENV, Down three times, Left or Right (6 for the first step). | On Edit: PAD BANK, P9 Envelope (2). Release. Turn E1. |
| Return to Pads | Esc (1) | Hold PAD BANK and press P1 Close (2). Release. |


## Command panel pages

With PAD BANK active, press LEFT or RIGHT to move one page. The keyboard arrows also move one page while the panel is open. Square brackets mark the current page.

| Screen | From left to right | Route from the first action page |
| --- | --- | --- |
| Chop | Screens, Sample, Slice | RIGHT, then P6 to join left or P7 to join right (2 presses) |
| Pads | Screens, Play, Edit, Organize | RIGHT, then a parameter page (2 presses). Two RIGHT presses reach Organize. |
| Pattern | Screens, Record, Steps | RIGHT, then P9 or P10 to change the grid (2 presses) |
| Files, FX, Settings | Screens, screen actions | LEFT for Screens (1 press) |
