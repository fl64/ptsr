# Plan: cross-cutting work and recommendations (tools, safety, comfort, docs, risks)

Read `README.md` first. This document closes the gaps of the other plans. Some items are tasks
inside existing changes (the change number says where). Two items are new changes: `93a` and
`100a`. The letter keeps the numbers of the other plans valid.

## 1. Tools for the agent (the agent has no SMC-PAD and does not hear sound)

### 1.1 Virtual controller for live UX runs (task in change 91)

`AGENTS.md` lets the agent run the program in `tmux -L ptsr-ux` cut off from the owner's sound,
but the agent cannot press the owner's controller. Add a small dev tool:

- `task midi-replay -- <script>`: opens a virtual ALSA sequencer port named
  `SMC-PAD (virtual)` and sends the bytes of a script with delays. Script lines:
  `wait 200ms`, `cc 1 27 127` (channel, number, value), `note 10 48 100`, `noteoff 10 48`.
- The SMC-PAD profile matches the virtual port only when the run sets `PTSR_DEV_VIRTUAL=1`, so
  the owner's real device and the virtual one never mix.
- Scripts live in `tests/midi/*.txt`: one per user story of the controller paths (93). The agent
  runs them live and reads the screen with `tmux capture-pane -p`.

Check the license and the size of any crate you add for this (`midir` already has virtual ports
on ALSA; prefer it).

### 1.2 Screen catalogue (task in change 87)

`task screens` renders every screen in every mode to text files with ANSI colors:
`renders/screens/<screen>-<mode>.ansi`, at 120×40 and at 80×26. The owner looks at them with
`cat` in the terminal without starting the program. Each visual change refreshes the catalogue,
and its proposal names the files to look at. A test fails if a mode has no catalogue entry.

### 1.3 Owner check lists

Each change adds its hand and ear checks to `docs/LIVE-CHECKS.md` in the existing format, with
"keyboard only" and "SMC-PAD only" as two separate passes where the change touches input.

## 2. Safety on stage

### 2.1 Panic (change 93a)

One action stops all sound at once: transport stop, all voices fade out over the short cut
(`HushPads` exists; add the preview and the FX tails), recording stops and keeps what it has.

- Keyboard: `Ctrl+.` (right half; check clashes).
- SMC-PAD (141): open the command panel, then press STOP twice within 500 ms.
  The first press arms Panic and playback continues. Close the panel to cancel.
  When a Chop preview plays, the first STOP ends the preview. Two new presses run Panic.
  With the panel closed, STOP uses the current playback or recording action.
- Notice: `! all sound stopped` (Warn).

### 2.2 A controller goes away while something is held (task in change 89 and 92)

- Unplug during an optional SHIFT hold: its panel view ends. Unplug while a
  pad is held: the existing gate release happens (spec "75-unplug-gate").
- Disconnect clears the PANEL mark and the held gestures of that port. PAD BANK is
  local to the device; the program learns its layer from the next pad note after reconnect.
  A lost release clears a held gesture on the next press of the same control.
- Notices: `· SMC-PAD connected`, `! SMC-PAD disconnected` (with what was released).

### 2.3 Two controllers at the same time (task in change 92)

The X-Session Pro and the SMC-PAD can be connected together (spec "Several MIDI devices at
once"). Rules:

- A panel belongs to the device whose layer 2 note or optional shortcut showed it.
  Pads of another device keep sounding. The badge names the device: `PANEL · SMC`.
- The X-Session has no pads, so it has no panel. Its current physical map (change 82) must not
  change. Run its existing tests in every change of these plans; they are the regression guard.

### 2.4 Destructive actions

For the SMC-PAD, clear pad, clear pattern, reset pad, apply a plan over
occupied pads and delete a slot open a question (`ASK`) through every panel path.
A panel cell acts on one hit during a PAD BANK hold, so the panel alone is not a safety guard.
Only physical P8 or another explicit Yes path confirms. Physical P7 cancels.
Both act on the first press when a question is visible, even from a hidden panel.
PLAY and STOP never answer a question. Keep the X-Session direct safe defaults
unchanged. Change 92 records this choice before code. Existing keyboard behavior
stays as specified.

## 3. Comfort (change 93a `93a-controller-comfort`, after 93)

### 3.1 Redo (142)

There is undo (`Ctrl+Z`) but no redo. VISION asks for both. Add `edit.redo` for every step that
undo covers.

- Keyboard: `Ctrl+Y`, reserved by keymap cleanup 83a. After 83a, Chop hits use H and
  Shift+H. Check `config/keymap.toml`, owner overrides and the supported terminals before
  binding redo. The earlier Ctrl+U candidate is superseded.
- SMC-PAD: the fixed Undo and Redo panel cells. LEFT and RIGHT keep their
  previous and next roles while the panel is visible.
- A new edit after an undo drops the redo steps. Notice: `✓ undo: <what>`, `✓ redo: <what>`.

### 3.2 A new project without typing

The owner wants to start work from the controller. A new project needs a name, and names need
the keyboard. Add: the project picker has a row `+ new` that makes a project named by the date
(`2026-11-03-1`, then `-2`, ...). The owner renames it later from the keyboard, or never. The
same idea for pad names: they already come from the file name and the slice number.

### 3.3 Pad velocity curve (setting in F12 → MIDI)

SMC-PAD pads are small; a light hit can be too quiet. Settings per device: `linear`, `soft`
(more level for light hits), `hard`, `fixed 100`, `fixed 127`. Applied in the MIDI thread
before the hit goes to the engine. Render test: the same hits through each curve.

### 3.4 Controller settings in one place (F12 → MIDI)

F12 MIDI groups the hold time (89), timed action echo (93a), encoder acceleration
(on/off and strength, 90), velocity curve (3.3), and knob response.
Each setting has a knob path.

### 3.5 First connect and the cheat sheet

- The first time the SMC-PAD connects, one Info notice: `SMC-PAD: PAD BANK opens panel`.
  F1 explains that the first layer 2 hit only shows the panel. Keep the notice
  state in the config so it shows once.
- Controller map (owner decision, 2026-11-12). A separate change after 98b.
  - F1 gets a page `Controller`: a drawing of each connected device, with the action of each
    control on the current screen and mode. Layer 2 pads show panel cells after
    the first layer 2 hit reveals the panel.
    Both knob banks show, and the active bank is bright. Free and device-local controls are dim.
  - F12 MIDI shows the same drawing live: a press or a turn on the device lights its control.
    Arrows select a control, Enter learns it, Backspace clears it.
  - The drawing is data, not code. A device profile gets a `[layout]` section: rows of control
    names from the same profile, in the order of the device top. The program draws each kind:
    pad, knob, button, fader, crossfader. A new device needs only a profile. Without `[layout]`,
    the page shows a list of control and action.
  - Several devices: each connected device has its own help page. Alt+PgUp and Alt+PgDn
    change the page. A top line names all connected devices and marks the current one. F1 opens
    on the device that sent the last event. In F12, a press on another device changes the
    page to it. Two devices of one profile show as `SMC-PAD 1` and `SMC-PAD 2`. Without a
    connected device, the page says so and lists the known profiles. One page shows one device:
    two drawings do not fit 80x26.
  - Labels are 6 cells or less. The line under the drawing names the selected control in full.
    Each new glyph has East Asian Width N or Na.
  - Do X-Session Pro first: its profile has measured controls, and its faders and crossfader prove a second
    kind of layout. The owner gives a photo of its top. Add SMC-PAD in 91 after the measurement.
  - SMC-PAD top, from the owner's photo. The knobs are in two columns on the left: 1–2 at the
    bottom, 7–8 at the top. The pads are 4×4 in the middle: PAD1 bottom left, PAD16 top right.
    One column of buttons is on the right. From the top: BT, PAD BANK, KNOB BANK, LEFT, RIGHT,
    PLAY, STOP (pause icon), RECORD, SHIFT, NOTE REPEAT. The printed device labels (TEMPO, SWING, Transpose) are not ptsr actions.
  - X-Session Pro top, from the owner's photo (2026-11-12). Two mirrored decks. Deck A is on
    the left. It has two knob columns: knobs 1, 2, 3 on the outer side and HIGH, MID, LOW on
    the inner side. A headphone button is under them. Deck B is the mirror. Under the knobs
    are four faders: PITCH A, VOLUME A, VOLUME B, PITCH B. At the bottom, each deck has four
    buttons: LEFT and RIGHT on top, PLAY/PAUSE and LOAD under them. The crossfader is in the
    middle between the two button groups.
  - The places of `k1`–`k12` and `b1`–`b10` were recorded on 2026-11-12 with `aseqdump`
    while the owner pressed each control. Change 98j has the record and the layout.
  - Change 98j adds the F1 `Controller` tab, the `[layout]` section and the X-Session layout.
    The live F12 map, the SMC-PAD layout, its knob banks and the layer 2 panel cells are still open.
- `docs/SMC-PAD.md`: the same as a printable page for the owner, regenerated by
  `task controller-doc` (a test fails when it is out of date). The setup guide
  and `ptsr doctor` ask for a distinct layer 2 pad color in MIDI Suite.
  The screen mark still works when the owner has only Linux.

## 4. Additions to the sequencer plan

These are tasks inside the changes of `PATTERNS.md`:

- **95 transport:** metronome level uses a setting and a knob path. A project switch
  stops transport and recording first. Change 125 gives Tap Tempo (`transport.tap`)
  to Pattern. It uses up to four taps and starts a new sequence after two seconds.
- **96 pattern play:** what a length change does: shorter — hits after the end are kept but not
  played (they come back when the length grows); show their count in the badge `2 hidden`.
- **97 pattern record:** a recording pass while the transport stops by itself (panic, project
  switch) is closed and kept as one undo step.
- **98 pattern screen:** step edits are undo steps (one per toggle; a quick series of toggles on
  one row within 2 s is one step). Redo from 93a works here too. The selected row can be a pad
  of another bank: `I` / `K` walk the rows of the pattern; LEFT / RIGHT on the bank row change
  the bank of the pad grid only.

### Change 100a — `100a-pad-mute` (after 100)

Pad mute while a pattern plays (VISION §12): a muted pad does not play its pattern hits; live
hits still sound. Keyboard: on the Pattern screen `Ctrl+M`? (Check the kitty protocol: Ctrl+M is
Enter in legacy terminals; pick another key if it clashes.) SMC-PAD: a Pattern panel latch cell
`Mute`: then pad hits toggle the mute of each pad. Visual: `MUTE` badge, a crossed pad glyph,
muted rows dim on the grid. Engine: a mute mask (`u128`) in the sequencer; a change acts at the
next block, no click (a voice already sounding is not cut).

## 5. Code structure (tasks inside the refactor)

`crates/app/src/main.rs` has about 20 600 lines. The refactor is the cheap moment to split it,
without behavior change:

- 85: move the input dispatch (`run`, `apply`, `midi_event`, `pad_hit`, `focus`) into
  `app/src/dispatch.rs`.
- 87: move the view model (what `App` gives to `tui`: status, badges, notices, hints) into
  `app/src/view.rs`.
- Later changes put new code in new modules (`pattern.rs`, `transport` state, `panel.rs`), not
  in `main.rs`.

Each move is its own commit with only the move in it.

## 6. Visual details that are easy to miss (add to change 87 and 92)

- **Kitty images and overlays.** The strip and the pad waves can be kitty graphics (F12 →
  Wave). A text drawn over an image (the value pop-up, the panel grid over the pad waves) may stay
  under the picture. Before an overlay is drawn on an area with an image, delete or hide the image
  there, and draw it again after. Test with kitty graphics on and off.
- **Small terminals.** The panel grid must fit where the pad grid fits (the 26-row rule of
  `screen-layout`). Cell labels have a short form of not more than 6 characters.
- **Blinks.** A queued slot and a count-in blink at 2 Hz, synced to the beat when the transport
  plays. Nothing else blinks.
- **Redraw.** Badges and the status line redraw only on a change, not every frame, to keep the
  UI thread light.

## 7. Documents to keep up to date in every change

`docs/USER-STORIES.md` (keyboard and SMC-PAD ways), `docs/CONTROLLER-PATHS.md` (from 93),
`docs/LIVE-CHECKS.md`, `docs/BACKLOG.md` (update rows 7 and 8 as their parts ship; do not
close sample BPM detection or pad loop mode when only transport and patterns ship),
`README.md` of the repository (the controller section), `config/keymap.toml` comments,
`docs/ui/STYLE.md` (87), `openspec/untested.md` for what needs the device.

## 8. Risks and what to do

| Risk | Sign | Plan |
|---|---|---|
| The SMC-PAD on Linux sends other bytes, or splits pads and knobs on different ports | step 0 of 91 | do step 0 now, in parallel with 84, without code; the owner needs 15 minutes |
| The encoders cannot be set to relative | step 0 of 91 | stop and ask; a weak fallback is "absolute as steps" (the difference of two values), which stops at the ends |
| The pad lights do not work on Linux | 94 step 0 | drop 94; the screen carries all state (VISUAL.md) |
| The refactor 85 changes behavior by accident | parity tests | small commits; the parity harness of 84 runs on each |
| Live hits feel late when recording | owner in 97 | change 101 |
| The UI thread is too slow with the new drawing | CPU of the UI, frame time | redraw on change only (§6); measure the frame time in the debug status |
| The audio callback gets slower with the sequencer | `task check` benchmark | add the sequencer with a full pattern (4096 hits) and 32 voices to the benchmark in 96; the limit stays 50 % of the buffer |
