# SMC-PAD paths for current stories

This table covers the headings in [User stories](USER-STORIES.md).
It describes the factory panel from change 216, Roll from change 217 and the current SMC-PAD profile.
Raw MIDI checks use the shipped profile. Physical press counts remain open.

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

A reveal shows the first action page of the current screen. Screens is the leftmost page.
Pads has Pad and Edit. Each other screen has one action page. P1 or LEFT opens Screens from an idle action page.
A screen hit opens that screen and its actions. The open screen cell is white.
P1 names the top result: No, Close, Cancel, Mark off, Place off, Erase off or Screens. Roll ends on P7.
On Screens, P1 is empty. P2 and P3 keep Undo and Redo. P4 accepts only when needed.

A work mode keeps the page and the edits. LEFT and RIGHT stay on that screen's action pages.
A target view shows pads 5 to 16. LEFT and RIGHT change their bank. The targets take silent hits on the command layer.
Pads 1 to 4 need the playing layer. P1 cancels the pending operation. No target view has a Menu cell.

The counts below start on the named action page. From the Pad page, RIGHT opens Edit.
Count page presses and KNOB BANK separately. Count target hits separately unless the table includes them.
A visible question takes P1 No or P4 Yes from either layer, without a reveal hit.
After keyboard input, hints name keys. After SMC-PAD input, they name device controls.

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
| Chop the sound of a pad | Select a pad. Pad P13 Chop pad (`1/3`). E1 moves the cursor. Chop P5 Cut here (`1/3`). PLAY previews (`1/1`). | Count targets and answers separately. |
| Edit a pad | On Edit, use P13 Tone, P14 Envelope, P15 Play, P16 Filter, P9 Pad FX, P10 Hit or P11 Source (`1/3`). Turn knobs 7, 5, 3 and 6 (`0/0`). | A page cell changes the knob page without opening keyboard pad edit. |
| Read modes and operation results | Pad P11 Copy (`1/3`). P1 names the top exit. Screens P6 Help (`2/4`). Help uses LEFT/RIGHT for tabs and P5/P6 for rows. | Read badges, results and knob roles. |
| Read pad playback | Hit a playing pad. Read PLAY (`0/0`). | Pad hits and releases are separate. |
| Your own keys | Edit `~/.config/ptsr/keymap.toml`. | Keyboard-only document edit. |
| The splash screen | Open a screen from the screens view (`2/4`). Play a pad in the playing layer. | Splash text is an observation. A silent hit keeps it open. |
| Play a beat | Hit playing pads. PLAY and STOP control transport (`1/1`). Hold PLAY for the metronome (`1/1`). On Pattern, E4 sets tempo (`0/0`). | A Gate release belongs to its original pad. |
| Name a pad | Press `Ctrl+N` and type a name. | Keyboard-only text entry. |
| Copy a pad without a growing name | Pad P11 Copy (`1/3`), then a target. Pad P8 Clear and P4 Yes (`2/4`). Screens P11 Save (`2/4`). P2 Undo (`1/3`). | Read the generated name. |
| A project for a track | Screens P10 Project (`2/4`). Turn E1. P4 opens the project (`1/2`). P13 New project creates a date-named project (`1/2`). | A typed name needs keyboard text. |
| Load a sound onto a pad | Screens P9 Files (`2/4`). E1 selects an entry, E2 jumps to the next first letter. E3 and E4 select the target pad (0). Files P13 Folder up or P14 Open folder (`1/3`). P5 Load or P6 Take file (`1/3`). | The filter needs keyboard text. Count the target separately. |
| Set up a pad | Select a parameter page on Edit (`1/3`). Turn E7, E5, E3 and E6. Pad has Play mode, Pitch gate, Copy and Clear. | P1 Screens keeps values. P1/P4 answer a question. |
| Mute groups: the closed hat stops the open hat | Pads Edit P10 Hit (`1/3`). Turn E3 for the mute group (`0/0`). | Listen to the pad hits. |
| The pad panel in a small window | With the panel hidden, LEFT or RIGHT selects the edit page (`1/1`). Knobs 7, 5, 3 and 6 change values, also with the edit closed (`0/0`). | Read bank 1 and the master line at the bottom. |
| Effects: drive, reverb, delay | Screens P16 FX (`2/4`). P13 Prev slot or P14 Next slot (`1/3`), or turn E2. E7, E5, E3 and E6 change rows 1 to 4. Edit P9 Pad FX opens sends (`1/3`). | Listen to each send. |
| Undo a change to the pads | Fixed Undo (`1/3`). The notice says what came back. | Undo is grey with nothing to undo, and a press says «nothing to undo». |
| What is set on a pad | Screens P13 Pads (`2/4`). Select a pad. Pad P9 Play mode (`1/3`). | Read the mode and values. |
| Waves on the pads | Edit P11 Source (`1/3`). Turn E5 and E3 for pad region start and end (`0/0`). | Wave drawing is an observation. |
| One look for the screens | Screens Pads, Files, or Chop (`2/4` each). | Read the current page and list in the knob strip. |
| Hide the pads | Edit P5 Pad grid (`1/3`). From another action page: P1, P13 Pads, RIGHT, P5 (`4/6`). | The cell shows the grid state. |
| Set up a pad with the X-Session Pro | Use the X-Session profile and its controls. | Other-device story. |
| Chop a break | Screens P14 Chop (`2/4`). E1/E2 move cursor and zoom. E3/E4 move slice bounds, E5/E6 trim. P13 Auto cut selects the method. E7 changes its amount. P5 Cut, P6 Join left and P7 Join right each take `1/3`. | Replacing hand cuts asks first. |
| Keyboard and controller pads on Chop | Hit playing pads to select or assign. With the panel hidden, LEFT and RIGHT turn the slice page until a slice lies on a pad (`1/1`). Then they select a pad bank (`1/1`). | Pad hits and releases are separate. |
| Select what plays | Chop P11 Play range, P12 Loop or P15 Hear as pad (`1/3` each). PLAY and STOP control preview (`1/1`). | The cells show their states. |
| Move the bounds of a slice | Turn knobs 3 and 4 for slice start and end (`0/0`). | Steps follow the wave view. |
| Bounds in edit mode | Chop E3/E4 keep slice bounds and E5/E6 keep trim. Edit P11 Peak -1 dB adjusts the selected slice pads (`1/3`). | Ctrl+G keeps the Chop action. Marks do not expand its target scope. |
| Assign the slices to the pads | Chop P8 To pads (`1/3`), then one target hit. By hand, press P4 By hand before targets. Each target hit places one slice at once. P1 Place off ends. | Count target hits, layer switches and replacement answers separately. |
| Assign mode ignores the rest | To pads shows only targets and controls. LEFT/RIGHT change the target bank (`1/1`). P1 cancels (`1/3`). | Keyboard Alt+O, Alt+P and Ctrl+G retain a keyboard Assign plan. |
| Swap pads | Pad P12 Swap (`1/3`), then a target. Command pads 5 to 16 work without a layer change. | Playing-layer pads 1 to 4 remain targets. |
| Select file, copy and swap targets without a hit sound | Files P6 Take file, Pad P11 Copy or P12 Swap (`1/3`), then a target. P1/P4 answer (`1/2`). | The target hit stays silent on either route. |
| Controller commands and the next pad hit | Pad P12 Swap (`1/3`). LEFT or RIGHT changes the target bank (`1/1`), then hit a target. | Check input order and Gate release. |
| MIDI knobs | Screens P5 Settings (`2/4`). P13 Prev tab or P14 Next tab (`1/3`). E1 selects a row and E2 changes a value. P5 Choose acts on safe rows (`1/3`). | Binding changes use keyboard confirmation or the fixed editor. |
| Bind the controller directly on the screen | [MIDI editor](#restore-smc-pad-control): P5, control, release, P4 (`3/3`). P1 cancels. | Shared SMC-PAD map only. |
| Record sound | Hold RECORD for microphone (`1/1`). Pad P15 Rec mic or P16 Rec output toggles capture (`1/3`). See [Stop an output recording](#stop-an-output-recording). | A saved take uses the same silent targets. |
| Session | Screens P11 Save or P8 Exit (`2/4`). P4 leaves or P1 stays (`1/2`). | Read the save state. |

## Change a Chop bound with a pad cell

1. Turn bank 1 knob 1 to the required point. P9 Cursor step changes how the cursor moves.
2. Press Chop P5 Cut here. It cuts at the stationary cursor, including during playback.
3. Turn E5 and E6 for trim. P14 Trim silence trims to the first and last sound.
4. Press P6 Join left or P7 Join right. A grey join has no neighbor.
5. Press P16 Clear cuts. Hand cuts ask first.

P4 accepts a question. P1 declines it. Knobs 3 and 4 retain the selected slice bounds.

## Target routes

Start with the panel hidden and a prepared source. These software counts include target hits and panel entry.
A reveal fallback adds the first hit that only shows the panel. Count replacement answers separately.

| Flow | Preset 3 | Hold panel | Reveal fallback |
| --- | --- | --- | --- |
| Copy, swap or file, target 5 to 16 | PAD BANK, pickup cell, target (3) | PAD BANK, pickup cell, target (3) | PAD BANK, reveal, pickup cell, target (4) |
| Copy, swap or file, target 1 to 4 | PAD BANK, pickup cell, PAD BANK, target (4) | PAD BANK, pickup cell, release, target (3) | PAD BANK, reveal, pickup cell, release, target (4) |
| To pads from target 5 to 16 | PAD BANK, P8, target (3) | PAD BANK, P8, target (3) | PAD BANK, reveal, P8, target (4) |
| Place two slices by hand | PAD BANK, P8, P4, two targets (5) | PAD BANK, P8, P4, two targets (5) | PAD BANK, reveal, P8, P4, two targets (6) |

P1 cancels the operation. P2 and P3 keep Undo and Redo. P4 reads By hand for a new To pads operation.
In a manual or keyboard Assign plan, P4 reads Apply. It stays grey until a target is selected.
The target view has no Menu cell. LEFT and RIGHT select the target bank.
Repeat with an occupied target and count P1 or P4 separately. Physical press counts remain open.

### Place a file on the next bank

Start on Files with the sound selected and the panel hidden.

| Input | Steps | Presses |
| --- | --- | --- |
| Keyboard | Enter, Right, target pad. | 3 |
| SMC-PAD, preset 3 | PAD BANK, P6 Take file, PAD BANK, RIGHT, target pad. | 5 |
| SMC-PAD, hold panel | Hold PAD BANK, P6 Take file, release, RIGHT, target pad. | 4 |

While the file is in hand, E1 and E3 select the target pad and E4 its bank. Up and Down select a pad row. The file list stays until the owner places the file or puts it back (232).

### Replace a copy with a file

Start on Pads with a copy in hand and a file selected in Files.
On SMC-PAD, start with the target panel visible. Cancel the copy to reach the normal pages.

| Input | Steps | Presses |
| --- | --- | --- |
| Keyboard | F6, Enter, target pad. | 3 |
| SMC-PAD | P1 Cancel, P1 Screens, P9 Files, P6 Take file, target P14. | 5 |

The badge changes from COPY to IN HAND. The target gets the file.

### Retry a swap after a load

Start with a swap source in hand and a target that loads. Hit the target once. The source and the selection stay (233). After the load, hit the same pad again.

| Action after the refusal | Keyboard | SMC-PAD, preset 3 | SMC-PAD, hold panel |
| --- | --- | --- | --- |
| Retry on the ready target | Hit the target pad (1) | Hit the target pad (1) | Hit the target pad (1) |
| Cancel | Esc (1) | PAD BANK, P1 Cancel, PAD BANK (3) | Hold PAD BANK, P1 Cancel (2) |

## Pads Sound strip

| Action | Keyboard | Visible panel / reveal |
| --- | --- | --- |
| Switch Sound and Rhythm | Alt+9 | Pads Edit P6 Wave / rhythm (`1/3`) |
| Pin or release the selected sample | Alt+0 | Pads Edit P7 Pin wave (`1/3`) |

Both controls stay on Edit. Each takes one hit with that page visible.

## Loop and reverse pads

| Action | Keyboard | Visible panel / reveal |
| --- | --- | --- |
| Turn loop on or off for the scope | Alt+O (1) | Pads Edit P15 Play (`1/3`), then turn knob 1 (0) |
| Turn reverse on or off for the scope | Alt+Comma (1) | Pads Edit P15 Play (`1/3`), then turn knob 3 (0) |
| Change the loop crossfade | Enter, Tab to PLAY, K, J/L (4 + presses) | Pads Edit P15 Play (`1/3`), then turn knob 2 (0) |
| Stop a one-shot loop | Hit the pad again (1) | Hit the pad again (1) |

The PLAY page stays on the knobs after the panel closes. Knob 1, 2 and 3 are the shown rows.

## First A1 recording

An A1 recording can run during Roll. Each roll hit becomes an ordinary A1 hit.

The SMC-PAD counts give visible panel / PAD BANK held / reveal.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open the Pattern screen | F5 (1) | Screens P15 Pattern (2 / 3 / 4 from Pad) |
| Start count-in | Ctrl+R (1) | Tap RECORD (1) |
| Cancel count-in on A1 | Esc or Ctrl+R (1) | Hold PAD BANK and press P1 (2). With Hold panel off or unavailable, press P1 in the second bank (1). Tap RECORD to cancel from either bank (1). |
| Finish a live pass | Ctrl+R (1) | Tap RECORD (1) |
| Play or reset the loop | Space (1) | PLAY to start, STOP twice while playing to reset (1 / 2) |
| Pause or resume A1 | Alt+Y or Alt+T (1) | STOP or PLAY (1) |
| Restart from the beginning while paused | Space (1) | STOP, then PLAY (2) |
| Set tempo from two taps | Alt+B twice (2) | Turn Pattern E4 to set tempo (0), or tap Pattern P14 Tap tempo twice (2). |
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
| Enter Step Edit at the selected step | F7 (1) | PAD BANK, P5 Place hits (2 with Hold panel) |
| Select the next hit | K or Down (1) | PAD BANK and P10 Next hit (2 with Hold panel) |
| Toggle a hit | Press the pad key (1) | Release PAD BANK. Press the playing pad (1) |
| Undo the edit | Ctrl+Z (1) | Hold PAD BANK, press P2 Undo (2) |
| Return to the overview at the same step | Esc (1) | Hold PAD BANK, press P1 Place off (2) |

During the same hold, P2 Undo and P1 Place off each take one hit.
When the hold shortcut is off, use the second pad bank for commands.
The first command pad press shows a hidden panel. Press the command again.

## Pattern routes (216)

Start on the Pattern screen with a kick on pad 1, a snare on pad 2, a stopped transport and a hidden panel.
Pad hits count apart. A knob turn counts as zero. The SMC-PAD counts are with PAD BANK held.

| Route | Keyboard | SMC-PAD |
|---|---|---|
| Record a beat | Ctrl+R, hit pads, Ctrl+R (2) | RECORD, hit pads, RECORD (2) |
| Write four kicks | Enter, 1 3 Q E, Enter (2) | PAD BANK, P5 Place hits, release, P13 P15 P9 P11, PAD BANK, P1 Place off (4 commands) |
| Add a ghost snare | 2, Enter, W, Enter (2) | P14, PAD BANK, P5 Place hits, release, P10 soft, PAD BANK, P1 Place off (4 commands) |
| Erase a hit | Enter, W, Enter (2) | PAD BANK, P5 Place hits, release, P10, PAD BANK, P1 Place off (4 commands) |
| Change the length | N, L, Esc (3) | Knob 3 (0) |
| Change record quantize during Step Edit | N, Down, Right, Esc (4) | Knob 6 (0) |
| Change strength during Step Edit | N, Down, Down, Right, Esc (5) | Knob 7 (0) |
| Move one time cell in either view | Left or Right (1) | Knob 1 (0) |
| Set the tempo | Alt+B, Alt+B (2) | Turn knob 4 (0) |

The keyboard writes the ghost snare at the default velocity. The SMC-PAD writes it at the velocity of the hit.
The Pattern knobs work in pairs: 1 step and 2 row, 3 bars and 4 tempo.
Knobs 5 and 6 are the view grid and record quantize. Knobs 7 and 8 are strength and master.
Turn E1 to move one step in either view. Turn E2 to select a row. The physical controller check remains open.

The ordinary Pattern knob roles apply with Roll off. Roll temporarily replaces bank 1 knob 7.

## Roll (217)

Start on the Pad or Pattern action page, with the panel hidden and bank 1 knobs active.
The SMC-PAD counts use preset 3 or Hold panel. Pad hits count separately. Knob turns count as zero.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Enter Roll | Shift+N (1) | PAD BANK, P7 Roll (2), then return to the playing layer |
| Choose 1/32 from the initial 1/16 | Right twice (2) | Turn knob 7 right twice (0) |
| Hold two sources | Hold two pad keys (2 pad hits) | Hold two playing pads (2 pad hits) |
| Record the roll into A1 | Ctrl+R before and after the gesture (2) | RECORD before and after the gesture (2) |
| Go to Pattern with Roll on | F5 (1) | PAD BANK, P1 Screens, Pattern (3) |
| Leave Roll | Esc or Shift+N (1) | PAD BANK, P7 Roll (2) |

A roll gesture takes 2 keyboard commands or 4 SMC-PAD commands, plus its pad hits.
Release ends each source independently. Saved pad bounds, cuts and sounds stay unchanged.
Without keyboard releases, each key has a one-bar limit. MIDI holds keep their releases.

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
| Change the target bank | PageUp/PageDown (1) | LEFT/RIGHT with targets visible (1) |
| Cancel the Assign plan | Esc (1) | P1 Cancel (1 with the panel visible) |

## Change the click level

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open Audio settings from Pads | F12 (1). Use Tab if needed. | From Pad: PAD BANK, P1 Screens, P5 Settings (3). Release PAD BANK. Use LEFT or RIGHT if needed. |
| Select Click level from the first row | Down four times (4) | E1 turns (0 presses) |
| Change Click level by 5 percent | Left or Right (1 per step) | E2 turns (0 presses) |

## Select a root folder in Settings

Start on Paths with the root row selected.

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open the folder picker | Enter (1) | P5 Choose (1 with the panel visible, 3 with reveal) |
| Move the selection | Up or Down (1 per step) | E1 turn (0 presses) |
| Enter a folder or go to its parent | Right or Left (1) | RIGHT or LEFT (1) |
| Save the current folder or cancel | Enter or Esc (1) | P4 or P1 (1) |

## Open owner checks

Use [Live checks](LIVE-CHECKS.md) for the physical device, terminal composition,
and listening checks. The transport reference is `renders/92-command-panel.wav`.

## Control the shared FX returns

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Open shared FX from Pads | F4 (1) | From Pad: PAD BANK, P1 Screens, P16 FX (3) |
| Select the other slot | Tab (1) | LEFT or RIGHT with the panel closed (1) |
| Change Return from the first row | Down three times, then Left or Right (4) | E6 turn (0 presses) |
| Mute or unmute the selected return | M (1) | Hold PAD BANK and press P5 Mute return (2) |
| Return to Pads | F2 (1) | Hold PAD BANK, LEFT, P13 Pads (3) |

## Shape a pad sound

| Action | Keyboard | SMC-PAD |
| --- | --- | --- |
| Set Pan or Fine tune | Enter, Down to the row. Left or Right changes its value (1 per step). | On TONE, turn E3 or E6 (0 presses). |
| Open HIT from TONE | Enter, Shift+Tab twice (3) | From Pad: PAD BANK, RIGHT, P10 Hit (3). Release. |
| Set Velocity, Curve or Mute group | Up or Down selects a row. Left or Right changes its value (1 per step). | Turn E7, E5 or E3 (0 presses). |
| Tune one cent | Shift+Left or Shift+Right (1 per step) | Hold PAD BANK and turn E6 (1). With the hold shortcut off, turn E6 (0 presses). |
| Set Hold from HIT | Tab three times to ENV, Down three times, Left or Right (7 for the first step). | On Edit: PAD BANK, P14 Envelope (2). Release. Turn E6. |
| Keep the pad values | Esc closes keyboard edit (1) | The page cells keep keyboard edit closed. P1 opens Screens from an idle action page (1). |


## Command panel pages

With PAD BANK active, press LEFT or RIGHT to move one page. The keyboard arrows also move one page while the panel is open. Square brackets mark the current page.

| Screen | From left to right | Route from the first action page |
| --- | --- | --- |
| Chop | Screens, Chop | P6 Join left or P7 Join right (1 press). P9 Cursor step (1). |
| Pads | Screens, Pad, Edit | RIGHT, then a parameter page (2 presses). Work modes exclude Screens. |
| Pattern | Screens, Pattern | P5 Place hits (1 press). Knob 5 changes the grid (0). |
| Files, FX, Settings | Screens, screen actions | LEFT for Screens (1 press) |
