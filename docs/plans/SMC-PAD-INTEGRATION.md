# Plan: SMC-PAD integration and the command panel (changes 91–94)

Read `README.md`, `KEYMAP-CLEANUP.md` and `REFACTOR-INPUT.md` first. This track needs
keymap cleanup 83a and changes 84–90 done: one route
for pads, `Focus` / `Mode`, `ui.confirm`, tap / hold buttons, relative encoders.

## 1. What the SMC-PAD gives the computer

The change 91 design lists reference maps. Change 91 read the active preset on
the owner's Linux machine and captured a small MIDI sample. The physical position of every
control still needs physical checks. A one-record USB write and exact restore passed.
The application also wrote all 16 encoder records. A USB script restored the original preset.

Sources retained in the change 91 design:

- Manufacturer manual: https://manualf.oss-cn-hongkong.aliyuncs.com/manual/MIDI-KEYBOARD/SMC-PAD_ZE.pdf
- Reported MIDI measurements: https://github.com/SDR3078/mvave-home-assistant/blob/main/docs/HARDWARE-BLE.md
- Independent preset map: https://github.com/zhrepot/SMC-PAD-for-VirtualDJ/blob/main/README.md

| Control | Sends | Note |
|---|---|---|
| 16 pads, layer 1 | notes 36–51, channel 10, velocity, real note-off | note 36 is the bottom-left pad |
| 16 pads, layer 2 (PAD BANK) | notes 52–67 | PAD BANK itself sends nothing. On Note banks the layer acts only during the hold. |
| 8 encoders, bank 1 | CC 30–37, channel 1 | factory: absolute 0–127 counter kept in the device, it stops at the ends |
| 8 encoders, bank 2 (KNOB BANK) | CC 38–45 | KNOB BANK itself sends nothing |
| LEFT, RIGHT, PLAY, STOP, RECORD | CC 25–29, channel 1, 127 on press, 0 on release | |
| SHIFT, PAD BANK, KNOB BANK, Note Repeat, BT | nothing | local to the device |
| aftertouch | channel pressure after hits, amount is a device setting | ignore it |
| pad lights | only when the pad's Led field equals a note; velocity is the color index | on USB, only seen on the third port with MCP pads; Linux not tested |
| ports | Linux: `SINCO SMC-PAD-Private`, `SINCO SMC-PAD-Master`, `SINCO` | Private and Master mirrored the captured note and CC. Use Master for performance. |

Consequences:

- Reports say SHIFT sends no MIDI message. Its physical Linux check is still open.
  Only a measured SHIFT message can enable the optional quick panel view.
- PAD BANK and KNOB BANK are useful: ptsr knows the layer from the note or CC number.
- On 2026-11-18 a read of all 8 presets showed Note pads in banks 3 and 8 of each preset
  except preset 2 (DAW, MCP pads). On preset 5, PAD BANK acts only during the hold. On preset 3 the owner verified that the bank stays active after release. Both pad banks on preset 3 send strike velocity.
  The USB status shows the hold. Change 131 uses it for the panel.
- The active preset has 16 absolute encoder records. Change 91 tries a guarded USB setup:
  save the records, change only those records to relative mode, and read them back. A failed
  check leaves encoder actions off and reports the failure. The write and restore path
  passed on this unit. Physical encoder output still needs a check.
- A match by the text `SMC-PAD` can match both inputs. Give Master the performance profile
  and Private an empty profile so mirrored messages do not double actions.

## 2. The layout

This section describes the factory layout of change 216. Physical checks remain open.
The [layout table](PANEL-LAYOUT.md) gives every cell. The [route table](../CONTROLLER-PATHS.md) gives controls and press counts.
Section 3 retains the historical changes 91 to 94.

### 2.1 Buttons and selection

Hit a pad to select a pad, pattern row or slice. Turn knob 1 to move within the selection.
Use LEFT and RIGHT for the main list of the current screen or mode.
The knob strip and one-row help name the list that the buttons move.

| Screen or mode | LEFT and RIGHT | Bank 1 knob 1 |
|---|---|---|
| Pads | Pad banks | Neighboring pad without sound |
| Pad edit | TONE, ENV, PLAY, FILTER, FX, HIT and SOURCE pages | Neighboring pad without sound |
| Pattern | Previous and next bar page | Step in the selected row |
| Chop and Chop edit | Pad banks | Cursor and the slice under it |
| Files | Parent folder and enter the selected folder | File or folder in the list |
| Settings | Tabs | Row on Audio, MIDI or Paths |
| FX | Effect slots | Parameter in the slot |

On Files, RIGHT acts only on a folder. Turn knob 1 to select a file. Use the existing
Take or Load action to use it. Pickers keep their own selection and confirmation routes.
Knob 1 moves projects only while the project picker is open.

| Button | Tap | Hold |
|---|---|---|
| PLAY | Start or continue transport. On Files and Chop, start the screen preview. | Toggle the metronome. |
| STOP | Pause transport or stop a preview. A second tap while paused returns to the start. | No action. |
| RECORD | Record a pattern where available. | Record the microphone. |
| LEFT / RIGHT | Move in the current list. | Repeat the same move. |

Use the keyboard and MIDI learn paths for the existing actions. P1 declines a question and P4 accepts it.
PLAY and STOP never answer a question. With the panel open, two STOP presses run Panic.
On Chop, stop the preview first, then use two new STOP presses for Panic.

### 2.2 The command panel

On preset 3, the panel follows the PAD BANK lamp. A tap opens it and the next tap returns to play.
The application reads the bank at startup and after each tap.

On preset 5, Hold panel shows the panel while PAD BANK is held.
The physical pad position follows the hold, independent of the note bank.
With Off, the first command-layer hit reveals a hidden panel without running its action.
A playing-layer hit closes that panel. The status line shows PANEL while it is open.

A reveal opens the first action page. Each screen has one page, except Pads with Pad and Edit.
Screens is the leftmost page. LEFT and RIGHT browse adjacent pages without wrapping.
The screen title stays visible. The panel header names every available page and brackets the current page.
Read the screens rows from top to bottom and left to right.

1. Pads · Chop · Pattern · FX.
2. Files · Project · Save · empty.
3. Settings · Help · empty · Exit.
4. P1 · Undo · Redo · P4.

The current screen cell is white. Project opens the project picker. Help opens Controller Help.
There is no Mixer cell. F1 keeps its Help action.

P1 names the result at the top level: No for a question, Close for Help or a list, Cancel for pending work.
Work modes use Mark off, Place off or Erase off. Action pages use Screens. P1 is empty on Screens.
Leaving a work mode keeps its changes. P2 and P3 keep Undo and Redo.
P4 is empty unless the operation needs an accept or method control.

Keep related actions on one physical row. The [layout table](PANEL-LAYOUT.md) defines the groups and allowed labels.
Clear pad, Clear cuts, Clear pattern and Exit are orange. Other usable cells are bright, unavailable cells grey, and empty cells inert.
A grey-cell press explains the refusal and the next step. A destructive operation keeps its existing question and Undo.

A copy, swap, file, saved recording or To pads operation shows targets on command pads 5 to 16.
A hit places the item without sound, then the action page returns. Playing-layer pads 1 to 4 also remain targets.
LEFT and RIGHT change the target bank. The bottom row is Cancel, Undo, Redo and an operation-specific P4.
To pads starts placement in order from one target hit. P4 By hand opens a manual plan before the first hit.
In a manual or keyboard Assign plan, P4 Apply accepts the targets. No target view has a Menu cell.

Mark pads, Place hits and Erase hits keep their action page. Their active cell is white with on.
Other permitted cells stay usable. The rest are grey and name the way out.
The framed cells keep their rows at both supported sizes. The owner rejected the compact pad rows on 2026-12-01.
Work-mode pad hits use the playing layer. LEFT and RIGHT stay on that screen's action pages.

Owner bindings stay. Normal F10 and F12 binding changes keep keyboard confirmation.
The fixed recovery entry and editor remain available (183 to 185).
See [Restore SMC-PAD control](../CONTROLLER-PATHS.md#restore-smc-pad-control).

### 2.3 Knobs

KNOB BANK sends no event on its own. The last knob CC shows which bank sent it.
The owner reports that the encoders have no detents. Use buttons for page,
bank and tab moves. The right hand plays the pads. The left hand can reach the
bottom row first and find knob 8 in the top-right corner.

#### Bank 1 (CC 30–37)

Knob 1 moves position. Knobs 2–7 change up to six values on the current page.
Knob 8 always controls master volume. Change 126 removes acceleration: each detent
is one step. Check that a slow zoom turn gives a small change.

Change 179: on Pads and in pad edit, knob 1 selects a pad without sound, and the
page knobs act with the edit closed too. In pad edit, LEFT and RIGHT select the page. Knobs 7, 5, 3 and 6 change up to four page values in screen order, from top
to bottom. Give Pattern, FX and Chop their own value pages.
Remove the global roles for project scroll, tempo and bank selection from knobs 1,
7 and 8. Use knob 1 for project scroll only in the picker.

Pattern knob 4 sets tempo. Change 223 adds the Pattern `tap tempo` cell (P14). Alt+B keeps keyboard Tap Tempo.
The bare B key stays a playing pad (176).
Files, Chop and Settings have no tempo knob.
While ptsr Note Repeat is on, bank 1 knobs 1–4 use RATE, SWING, TEMPO and LATCH.
These roles follow the printed labels. Keep this override tied to change 100.
Change 221 makes bank 2 knobs 1–7 repeat bank 1, so the KNOB BANK lamp does not change a knob.
On Files (223), knob 2 jumps to the next first letter, knob 3 selects the target pad and knob 4 its bank.

#### Pairs and page examples

The rows, from bottom to top, are 1–2, 3–4, 5–6 and 7–8.
Use the bottom row for position and zoom or the main value. Use rows 3–4 and 5–6
for two pairs. Put a single value beside master on the top row. Keep the start or
lower value on the left. Give each pair a name and an order in the page table or
panel data. Test that the members are neighbors on the same row and in order.
Also test the allowed cell labels and their fit at 80x26 and 120x40.

| Page | Knobs 1–2 | Knobs 3–4 | Knobs 5–6 | Knobs 7–8 |
|---|---|---|---|---|
| Chop | Cursor · zoom | Slice start · slice end | Region start · region end | Auto cut amount · master |
| Pad edit TONE | Pad · — | Mute group · — | Pitch · — | Volume · master |
| Pad edit ENV | Pad · — | Release · — | Decay · Hold | Attack · master |
| Pad edit FILTER | Pad · — | Resonance · — | Cutoff · — | Filter · master |
| Pad edit SOURCE | Pad · — | End · — | Start · — | Source · master |

Change 126 replaced the pad page pairs. A page lists its values in one column, so
the left knob column follows that column from top to bottom.

#### Bank 2 (CC 38–45)

Change 126 removed these pad roles. Change 221 then made knobs 1–7 repeat bank 1.
Knob 8 stays master. The table records the old layout of change 124.

| Physical row | Left knob | Right knob |
|---|---|---|
| Top | 7 Pan | 8 Master |
| Second | 5 Send FX 1 | 6 Send FX 2 |
| Third | 3 Pitch | 4 Decay |
| Bottom | 1 Volume | 2 Cutoff |

Bind pan when `pad-sound` adds it. Dim pan until then. Use the same rule for a send
or page value that has no available action. Show the proposed changes before an existing saved profile uses the new roles.
Keep explicit owner bindings and removals. Ask about saved roles with unknown origin.

#### The knob strip

Show both banks side by side. Draw each bank as the physical grid in this order:
7–8, 5–6, 3–4, 1–2. Highlight the bank of the last turned knob. Label it as the
last input. Name the current page and the list that LEFT and RIGHT move. Check the
strip and one-row help at 80 by 26 and 120 by 40.

### 2.4 Routes, preset checks and owner decisions

The [route table](../CONTROLLER-PATHS.md) keeps the shipped paths and lists the new goals.
Aim for two presses for a screen change, three for a context command and zero for a
value turn. Count the fallback reveal and each additional context page separately.
Check the complete target flows on the physical SMC-PAD during owner review.

Use the numbers printed on the controller when explaining SHIFT. Printed PAD1–8
select presets. PAD9–12 set velocity curves. PAD13–16 set transpose and octave.
The swing labels refer to the separate device Note Repeat mode.
See the [manufacturer manual](https://fccid.io/m/db5542b15b2598e8c9dd9db080d605408b44fc685456f1f797e95e1da99ab5b8.pdf).
Panel P numbers are the physical numbers printed on the device.

- An unassigned note outside the supported pad ranges on channel 10 gives one
  warning per Master connection. Use `SMC-PAD pads are shifted (SHIFT +
  PAD13–16 changes octave or transpose). Reset it on the device.` The warning
  cannot identify a shifted note that still matches the profile. Do not infer a
  different pad map.
- Read the active preset slot with the existing USB check. If it differs from the
  supported slot, show the preset number in a warning. Disable knob actions as in
  the encoder record check.
- Explain the device Note Repeat clock in the setup guide and the F1 SMC-PAD page.
  Use ptsr Note Repeat from change 100 for the supported repeat path.

[Change 124](../../openspec/changes/124-smc-knob-pages/) covers the buttons, both
knob banks and their labels. To update a saved old map, open F12 MIDI and select
`SMC-PAD layout review`. Compare the current and proposed roles. Accept one change
or all listed changes. Use Esc or P7 to cancel.
[Change 125](../../openspec/changes/125-smc-panel-polish/) adds target selection and device warnings.

| Before | Owner decision | Proposed default |
|---|---|---|
| `smc-knob-pages` | LEFT and RIGHT move the main list on each screen or mode. | Yes. On Files use parent and enter folder. |
| `smc-knob-pages` | Bank 1 uses K1 for position and K2–K7 for current values. | Yes. |
| `smc-knob-pages` | K8 always changes master in both banks. | Yes. |
| `smc-knob-pages` | Put tempo on the Pattern transport page and Tap Tempo on a context cell. | Yes. Keep the printed Note Repeat roles. |
| `smc-knob-pages` | Use RATE, SWING, TEMPO and LATCH on K1–K4 in ptsr Note Repeat. | Yes, in bank 1 when change 100 is available. |
| `smc-knob-pages` | Place each pair on one row with the lower or earlier value on the left. | Yes. Test each pair. |
| `smc-knob-pages` | Use the bank 2 order in §2.3 for the selected pad. | Yes. Dim unavailable actions. |
| `smc-knob-pages` | Apply new roles to an existing profile after review. | Keep conflicts for the owner to resolve. |
| `smc-panel-polish` | Enable PAD BANK detection on supported USB. | Yes, after its status-read check passes. |
| `smc-panel-polish` | Use direct targets on the command layer for P1–P12. | Test the full layout and count presses during review. |
| `smc-panel-polish` | Move Help from the main page to More. | Yes. |

### 2.5 The pattern screen (`pattern-smc`)

This section gives the SMC-PAD part of
[the pattern track](PATTERNS.md#pattern-track-owner-review-2026-11-27).
Change `pattern-setup-line` puts the setup knobs on F5. Change `pattern-smc` does the rest.
It uses the same model as the keyboard.

- **Pads:** the pads play sounds. In Step Edit, they are steps or sounds, as on the keyboard.
  Place hits starts that work mode. P1 Place off ends it and keeps the edits.
- **Actions:** one page with Metro, Pads are, Next hit, Empty rows, Place hits, Erase hits and Clear pattern.
  Pads are and Next hit stay grey outside Step Edit. Next hit selects a hit in the current cell.
  The setup values have no cell, because the knobs change them.
- **LEFT / RIGHT:** bar pages with the panel closed. With the panel open, they browse its pages.
  Work modes exclude Screens.
- **Knobs, bank 1, in pairs on one row:**

| Row | Left knob | Right knob |
|---|---|---|
| Top | 7 Strength | 8 Master |
| Third | 5 View grid | 6 Record quantize |
| Second | 3 Bars | 4 Tempo |
| Bottom | 1 Step position | 2 Row |

In both views, knob 1 moves time and knob 2 selects the row. Knobs 3, 6 and 7 change recording settings during Step Edit.

Count-in stays at one bar (owner decision, 2026-11-28). The recording status line shows it. There is no Count-in cell.

Write six full routes in `docs/CONTROLLER-PATHS.md` for the keyboard and the SMC-PAD.
The routes are: record a beat, write four kicks, add a ghost snare, delete a hit,
change the length and set the tempo. Count the presses of each route.
Keep the physical results unverified until the owner checks the device.

## 3. The changes

### Change 91 — `91-smc-pad-profile`

Goal: the SMC-PAD works as a set of pads, knobs and buttons with the current actions. It
replaces the deferred change 83.

Step 0: record the results in `design.md` before code.

1. Read the active preset over USB and save the original encoder records before any write.
   Test one reversible record, then set all 16 relative records only if read-back matches it.
   Keep the rest of the preset and every other slot unchanged.
2. Read Linux port names and capture MIDI from all three inputs with `aconnect -l` and
   `aseqdump -p <port>`, or F12 input debug. Record the port names.
   Record pad bytes on both PAD BANK layers. Record slow and fast encoder bytes
   on both KNOB BANK banks in both directions. Record press and release bytes
   for each of the five buttons. Check whether SHIFT changes any message.
   Record aftertouch.
3. If the bytes differ from section 1, the measured bytes win. Update section 1 here.

Tasks:

1. `config/devices/smc-pad.toml`: a complete profile. Pads: layer 1 notes 36–51 as `p1..p16`
   with the physical order of design 83 (notes 48–51 are screen pads 1–4, top row; 36–39 are
   13–16). Layer 2 notes 52–67 as buttons `c1..c16` (the panel uses them in 92; in 91 they are
   unassigned). Encoders `e1..e8` CC 30–37 and `f1..f8` CC 38–45, `type = "relative"` with the
   measured encoding. Buttons `left right play stop record` CC 25–29.
2. Port match: use Master for performance. Give the mirrored Private input an empty profile.
   Do not match the generic third port.
3. The profile has a `channel` filter for the whole device, but the pads are on channel 10 and
   the rest on channel 1. Keep the filter off for this profile (design 83 decided this). Test
   both channels.
4. Ignore channel pressure (aftertouch) in the parser path for this profile; test that it
   triggers nothing.
5. Roles before the panel exists: LEFT / RIGHT use existing selection actions where
   available. RECORD hold uses `record.mic`. PLAY and STOP stay unassigned until
   change 92 adds their start-only and stop-only context actions. Existing toggle
   actions cannot meet the agreed PLAY and STOP behavior. The keyboard keeps Esc
   for back until change 92.
6. Raw-byte tests through the shipped TOML, profile seeding, dispatch and `App` (the harness of
   84): pads with velocity, both note-off forms, relative steps, buttons 127 / 0, two devices
   (X-Session + SMC-PAD) at the same time, unplug during a held pad.
7. The change 91 design retains the source links, pad orientation and raw-route tests.
   Change 91 removed the superseded deferred draft during the archive.
8. The virtual controller tool `task midi-replay` and the first scripts in `tests/midi/`
   (`CROSS-CUTTING.md` §1.1).

How to verify (owner): hit every pad on both layers; turn every knob on both banks; press every
button; check F12 input debug and the default roles.

### Change 92 — 92-command-panel

Goal: implement the first latched pad-layer panel and the context buttons.
See the archive of change 92 for the initial roles. STOP has no panel hold in 92.

Spec deltas: command-panel, input-devices, keyboard, transport, screen-layout
and screen-help. State the button roles, the first-hit rule, the panel cells,
the status mark and the P7/P8 question paths before code. Keep keyboard and
X-Session paths.

Tasks:

1. Route layer 2 notes to panel state. The first
   layer 2 hit when the panel is hidden only reveals it. A later hit runs its
   cell through the normal action path. A layer 1 hit hides it and uses the
   normal pad route. PAD BANK itself has no event.
2. Read and validate config/panel.toml. Define the fixed Back and Undo cells.
   Reserve dim Redo and Panic cells for 93a. Define main and context pages.
   Show the cell labels in the physical 4×4 order.
3. Give PLAY, STOP, RECORD, LEFT and RIGHT their screen roles. STOP has no
   default hold binding. Its first tap pauses transport. A second tap while
   paused returns to the start. Space keeps its stop-and-reset path.
4. Add the PANEL status mark while the last pad note came from layer 2.
   Keep the knob strip active. Draw the panel in the pad-grid space.
5. Keep SHIFT local. A visible question takes P7/P8 before the first-hit reveal
   rule. PLAY and STOP
   never answer a question.
6. Make existing performance tools available through the panel where their
   actions exist. A destructive cell always asks a visible question.
7. Test raw bytes through the shipped profile and dispatch. Enter and
   leave the panel while the transport plays. Check that sound and transport
   do not change. Check that the first layer 2 hit runs no cell, later hits
   do, and STOP pauses or stops without starting. Check that a layer 1 hit
   leaves the panel and follows its normal route.
8. Test two controllers and disconnects. The panel belongs to its device.
   A disconnect clears a held shortcut. The X-Session tests stay green.
9. Add catalogue views at both sizes for the panel, layer mark, question,
   and existing performance modes.

How to verify (owner): start playback. Press PAD BANK and hit a layer 2 pad
once. The panel appears and no command runs. Hit a screen cell and use its
commands. Turn both knob banks while music plays. Hit Back, then a layer 1
pad. Check that the music never stops on panel entry or exit. Tap STOP:
playback pauses at its position. Tap it again: the position returns to the
start. Check Undo in a disposable project. Redo and Panic remain dim until 93a.

### Change 93 — `93-controller-reach`

Goal: prove the goal of the owner and close the gaps.

Tasks:

1. `docs/CONTROLLER-PATHS.md`: for every story in `docs/USER-STORIES.md`, the controller path
   and the count of presses, as in §2.4.
2. Mark `pad.rename` and `browser.filter` as text entry in `ActionInfo`. A typed new-project
   name and keymap edits are text operations outside that list. Keep `app.quit` outside
   `ACTIONS` and MIDI learn. Give the SMC-PAD an explicit Exit context cell with a visible
   question. P8 confirms it. P7 or Back cancels it. Ctrl+Q keeps its direct exit behavior.
   No other exception may enter the reach inventory without the owner's approval.
3. The reach test checks both directions. For each screen and mode, find a
   controller path for each non-text keyboard action. Use the SMC-PAD profile
   and `panel.toml`:
   direct button, pad hit, panel cell, or knob. Count a visible panel cell as one
   press. Count first panel entry separately, with and without the extra reveal hit.
   Report any action without a path or any repeated path above two presses.
   Keyboard side: every sampler action has a key or key path. PAD BANK selection,
   its status mark, panel page navigation and an optional measured SHIFT quick look
   are controller interface steps, not sampler actions.
   Bind Alt+U to transport toggle on every screen. Keep Space preview on Files and Chop.
   On Pads and Pads edit, bind Alt+Left and Alt+Right to silent pad selection.
   Keep the existing Alt-arrow slice-bound keys on Chop.
   On Chop and Chop edit, bind Ctrl+Alt+Up and Ctrl+Alt+Down to exact 1 dB
   threshold steps. Compare them with encoder 3, including bounds and Undo.
   The test also checks that every mode has its badge
   (`VISUAL.md` §2.1).
4. Close the gaps that the production-route test shows. Expected gaps include project
   selection by encoder 1 and P8, Paths folder selection, and Settings values by encoder 2.
   Help needs navigation after the existing panel cell opens it. Keep the accepted rule
   that sound ends the splash. A silent controller action does not close it. PLAY hold
   keeps its metronome role. Test Exit while a recording or save is pending.
5. `AGENTS.md` already requires a controller path in the spec for each new action. Add the
   reach test that enforces the rule for later changes.

Owner steps without the keyboard:

1. Load a sound and chop it.
2. Assign slices to pads, shape the sound and add effects.
3. Save the project and switch projects.
4. Select Exit and press P8.

Keyboard check: on Files and Chop, use Alt+U for transport and Space for preview.
Repeat Alt+U in the Russian layout. Check the same transport result from page 2
`trnspt` on the SMC-PAD. On Pads and Pads edit, compare Alt+Left and Alt+Right
with the SMC-PAD LEFT and RIGHT buttons. A pad selection must not play sound.
On Chop and Chop edit, compare Ctrl+Alt+Up and Ctrl+Alt+Down with encoder 3.
Check the threshold, cuts, linked pads, -40 and 0 dB bounds, and Undo.

### Change 93a — `93a-controller-comfort`

Panic, redo, a new project with a date name, the pad velocity curve, the controller settings in
F12, the first-connect notice, the F1 SMC-PAD page and `docs/SMC-PAD.md`. The full list is in
`CROSS-CUTTING.md` §2.1 and §3.

### Change 94 — `94-pad-lights` (optional experiment)

Goal: the SMC-PAD pads show state with color. Do this only if a short experiment works.

Step 0: on Linux, send note-on to each SMC-PAD output port with the Led field set (MidiSuite)
and see if a pad lights. If nothing lights in one hour of tries, stop: write the result into the
design and close the change as "not possible now".

If it works:

1. A MIDI output thread with a queue from the UI (no MIDI output from the audio thread).
2. A light model: per pad a color from the state: empty, loaded, playing, selected, marked,
   panel cell, step on / off (later), the playhead step (later).
3. Send only changes, not 30 times a second; resend all after a reconnect.
4. Lights are a help, not a need: everything works without them.
