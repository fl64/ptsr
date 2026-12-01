# midi-learn Specification

## Purpose
MIDI learn on the F12 MIDI tab: every action by group (global and per screen), one control per action within a group, saved in the user config over the device profile.

## Requirements

### Requirement: Learn a control for an action
The F12 MIDI tab SHALL let the owner select an action and wait for a moved control.
The row SHALL show that control pending without saving.
`Enter` SHALL assign and save it.
`Esc` SHALL drop it without changes.
Another control moved before `Enter` SHALL replace the pending control.
`Backspace` on an assigned row SHALL ask first, name the control and say «This cannot be undone.». `Enter` SHALL remove the binding and `Esc` SHALL keep it.

#### Scenario: Knob for pad volume
- **WHEN** the owner selects "pad volume", presses Enter, turns a knob, touching a neighbour knob briefly, and presses Enter again
- **THEN** the knob that moved most is assigned, the row shows it, and the knob changes the selected pad volume with soft takeover

#### Scenario: Button for the next bank
- **WHEN** the owner selects "bank next", presses Enter, presses a controller button and presses Enter again
- **THEN** that button switches to the next bank; the control the row had before no longer does

#### Scenario: Cancel and clear
- **WHEN** the owner presses Esc while the program waits for a control, or Backspace on an assigned row and then Enter
- **THEN** waiting stops without changes, or the binding is removed and the action has no
  control, also when it came from the profile

#### Scenario: Forget asks and says that it has no undo
- **WHEN** the owner presses Backspace on an assigned row
- **THEN** a question names the control and says «This cannot be undone.», and Esc keeps the binding

#### Scenario: Clear a profile role
- **WHEN** left Cue (b7) opens pad edit from the X-Session Pro profile, and the owner
  clears the "open pad edit only" row and restarts the program
- **THEN** b7 does nothing on the pads screen, and the row still has no control

### Requirement: MIDI tab pending assignment warnings

The pending row SHALL show the control's current actions.
Within the row's group, the losing action SHALL use the taken colour and a warning.
In other groups, retained actions SHALL appear grey with `stays`, for example `b9 on GLOBAL: bank next · stays`.

#### Scenario: See what the button leaves before it is saved
- **WHEN** b9 switches the pad mode in the PADS group and turns to the next bank in the GLOBAL group, and on the MIDI tab of F12 the owner selects "pad mark" in PADS, presses Enter and presses b9
- **THEN** b9 stands pending on the "pad mark" row, the "pad mode" row lights in the taken colour with a warning that it loses b9, the line names `b9 on GLOBAL: bank next · stays` in grey, and nothing is saved yet

#### Scenario: Esc on F12 keeps all
- **WHEN** b9 stands pending on a row of the MIDI tab and the owner presses Esc
- **THEN** every binding stays as it was and the config file does not change

### Requirement: Every action can be learned
The system SHALL list on the MIDI tab every action a key can do, grouped as GLOBAL (works on every screen), one group per screen and one group per edit layer (PADS · EDIT, CHOP · EDIT: the page knobs 1–3, the previous and the next parameter, leaving the edit), except quitting the program; the list SHALL scroll so the selected row is always visible. Inside an edit mode the learned edit group of the screen goes first, then the device profile's edit layer, then the screen and the global groups.

#### Scenario: Global action
- **WHEN** the owner learns a button for "help" in GLOBAL
- **THEN** the button opens the help on the pads screen and on the settings screen

#### Scenario: Screen group wins
- **WHEN** the same button is learned for "help" in GLOBAL and for "pad mode" in PADS
- **THEN** on the pads screen it switches the pad mode, on the settings screen it opens the help

#### Scenario: Same knob, two layers
- **WHEN** a knob is learned for "pad volume" in PADS and for "knob 1 of the page" in PADS · EDIT, and the owner turns it with the pad edit closed and then open on the ENV page
- **THEN** it turns the volume first and the attack after

#### Scenario: Outside the edit
- **WHEN** a button is learned only for "next parameter" in PADS · EDIT and the owner presses it with no edit mode open
- **THEN** nothing happens

### Requirement: One control, one action

The system SHALL keep each learned control on one immediate action per group. A button with a hold binding MAY have one tap action and one hold action in the same group. Assigning a new action to a gesture slot SHALL remove the old action from that slot only. The control SHALL keep its actions in the other groups. On a screen, the screen group SHALL take priority over the global group.

#### Scenario: Reassign a button
- **WHEN** the owner learns a button for "bank next" in GLOBAL and for "pad mode" in PADS
- **THEN** the button switches the pad mode on the pads screen
- **AND** it changes the bank on other screens
- **AND** learning shows `bank next · stays` before the owner presses Enter

### Requirement: Learned assignments are kept
The system SHALL save the bindings in the user config `~/.config/ptsr/config.toml`
and keep them after a restart; once a device is seeded (input-devices, "Device profiles")
they are its only actions, the profile file is not changed.

#### Scenario: Restart
- **WHEN** the owner learned controls and restarts the program
- **THEN** the controls do the same actions as before the restart

#### Scenario: Cleared stays cleared
- **WHEN** the owner cleared every row of the X-Session Pro and restarts the program
- **THEN** no control of it does anything but name itself on the input debug tab, and the
  profile roles are not copied again

### Requirement: Jump between action groups
The system SHALL move the selection of the MIDI learn list to the previous or next group row with the bank actions (PgUp/PgDn).

#### Scenario: To the chop group
- **WHEN** the MIDI tab is open and the owner presses PgDn until the CHOP group
- **THEN** the CHOP group row is selected

### Requirement: Groups fold
The system SHALL show every group of the MIDI learn list as a row with its name, the number of its actions and how many are learned, and its actions under it only while it is open. The group of the screen the settings were opened from is open, the others are closed; `→` (`L`) or `Enter` on a group row opens it, `←` (`J`) closes the group of the selected row.

#### Scenario: Closed groups
- **WHEN** the owner opens F12 from the pads screen and goes to the MIDI tab
- **THEN** PADS is open, every other group is one row like "CHOP · 31 actions · 2 learned"

#### Scenario: Open a group
- **WHEN** the CHOP row is selected and the owner presses →
- **THEN** the actions of CHOP show under it; ← on one of them closes CHOP and selects its row

### Requirement: Pads and banks in a row
The MIDI tab SHALL show the count for pads 1–16 and banks 1–8. A hit SHALL select one control. Enter SHALL save it and advance. A control already saved in the run SHALL stay out of the next step. Esc or P1 SHALL stop the run and keep the saved rows. Backspace SHALL ask before it clears the rows.

#### Scenario: Sixteen pads in a row
- **WHEN** the owner selects "pads 1–16", presses Enter and hits 16 controller pads and presses Enter after each
- **THEN** controller pad k plays pad k, and the row says "16 of 16 learned"

#### Scenario: A double hit
- **WHEN** during the run the owner saves a control and hits the same control again
- **THEN** the run ignores the second hit and the run waits for another control

#### Scenario: Stop in the middle
- **WHEN** the owner saves five pads, hits a sixth control and presses Esc
- **THEN** pads 1–5 stay learned and the row says "5 of 16 learned"

### Requirement: Learn on the screen

`F10` SHALL toggle screen learn on Pads, Chop, Files and FX.
A learning block in the fixed three-row help band SHALL name the mode, selected element, control and next step.
It SHALL name action, layer and page, including `cutoff · PADS · EDIT · FILTER`.
Bound elements SHALL carry control labels. Unbound elements SHALL carry none.
The selected element SHALL remain lit and show its control or `none`.

#### Scenario: Pick by the pad key
- **WHEN** the mode is open on the pads screen and the owner presses pad key Q
- **THEN** pad Q is lit and no sound plays
- **AND** the learning block identifies pad Q and asks the owner to move a control

#### Scenario: The binding is shown
- **WHEN** pad Q plays from controller pad 5 and the owner picks pad Q
- **THEN** the label of pad Q and the learning block say `pad 5`
- **AND** a pad with no control says `none`

### Requirement: Screen learn waits for confirmation

A moved control SHALL appear beside the old one in the selected label and learning block, in pending colour (`pad 5 → k3`).
It SHALL NOT bind immediately.
`Enter` SHALL bind it in the selected layer's learned group and advance to the next pad, parameter or command.
Learn SHALL ignore that control until another control moves or a key selects an element.

#### Scenario: A turn waits for Enter
- **WHEN** the owner selects pad Q, which has controller pad 5, and hits controller pad 6
- **THEN** the label says `pad 5 → pad 6` with `pad 6` in the pending colour
- **AND** pad 5 still plays pad Q
- **AND** after `Enter` pad 6 plays pad Q and the program selects pad W
- **AND** another pad 6 hit does not show as pending for pad W

#### Scenario: The panel row shows the pending control
- **WHEN** the owner selects pitch with `I` `K`, with cc 24 bound, and turns cc 26
- **THEN** the pitch row of the pad panel says `◂ cc 24 → cc 26`, with `cc 26` in the pending colour
- **AND** the pitch still follows cc 24

### Requirement: Screen learn recalls the last action

`F10` within 5 s of a key action, pad hit or value step SHALL select that action in its original layer and page.
A value step SHALL select its changed parameter.
The learning block SHALL identify a last-action selection.
After a refused control, it SHALL explain that `I` `K`, pad keys or command keys select another element.

#### Scenario: Do, then F10
- **WHEN** the pad edit is open on FILTER, the owner steps the cutoff with `L`, presses `F10` within 5 s and turns k5
- **THEN** the learning block says `cutoff · PADS · EDIT · FILTER`, and the cutoff row says `none → k5`
- **AND** after `Enter` k5 turns the cutoff in the edit, but keeps its previous action with the edit closed

#### Scenario: The line says where the pick came from
- **WHEN** the owner presses `F10`, then `Enter` to pick `edit pad`, and turns a knob
- **THEN** the learning block explains that `edit pad` needs a button and that `I` `K` select a parameter
- **WHEN** the owner presses `PgDn`, then `F10` at once
- **THEN** the learning block identifies `next bank` as the last action

#### Scenario: Too late for the last action
- **WHEN** the owner presses `PgDn` and presses `F10` 10 s later
- **THEN** the mode opens with nothing picked, as without an action

### Requirement: Screen learn checks control types

Parameters SHALL accept knobs/faders that drive them directly.
Commands SHALL accept buttons/controller pads.
Wrong control types SHALL NOT become pending.
The learning block SHALL explain why: parameters have values to turn, buttons only press, and knobs repeat commands on every tick.

#### Scenario: A button for a parameter
- **WHEN** the owner selects cutoff and presses controller button b6
- **THEN** nothing is pending, and the learning block explains that cutoff needs a knob or fader instead of a button

### Requirement: Screen learn preserves layer scope

An element selected in edit SHALL bind to that screen's edit group and work while edit is open.
Otherwise, it SHALL bind to the screen group.
A control's losing element in the same layer SHALL light in taken colour with a warning in the learning block.
`Enter` SHALL move it.
Other-layer assignments SHALL appear grey in that block without warning, because layers act at different times.

#### Scenario: Taken in this layer
- **WHEN** k5 turns resonance in pad edit and the owner learns k5 for cutoff in the same edit
- **THEN** resonance lights in taken colour, and the learning block warns that resonance loses k5
- **AND** `Esc` keeps k5 on resonance, while `Enter` moves it to cutoff

#### Scenario: Bound in another layer
- **WHEN** k5 turns pad volume and the owner learns k5 for cutoff in pad edit
- **THEN** the learning block names `k5 on PADS: volume` in grey without a warning
- **AND** after `Enter` k5 turns volume outside the edit and cutoff inside the edit

### Requirement: Screen learn pending control replacement

`Esc` SHALL drop a pending control while keeping the old binding and selected element.
Another moved control SHALL replace the pending control.
`F10` SHALL leave learn and drop pending input.

#### Scenario: Esc keeps the old one
- **WHEN** a control stands pending for cutoff and the owner presses `Esc`
- **THEN** cutoff keeps its old control and stays selected, without a pending colour

#### Scenario: Another control takes its place
- **WHEN** k3 stands pending for cutoff and the owner turns k4
- **THEN** k4 stands pending in place of k3

#### Scenario: A knob is not a button
- **WHEN** the owner selects `next bank` and turns a knob
- **THEN** nothing is pending
- **AND** the learning block explains that this action needs a button because a knob would repeat the action

#### Scenario: A taken control
- **WHEN** k5 turns volume and the owner selects cutoff with `I` `K` and turns k5
- **THEN** volume lights, and the learning block says k5 leaves volume
- **AND** `Esc` keeps k5 on volume, while `Enter` moves it to cutoff

### Requirement: Screen learn key selection is silent

Each element's own key SHALL select it: pad keys select pads, command keys select commands, and `PgUp`/`PgDn` select bank switches.
`I`/`K` SHALL walk pad-panel parameters.
While learn is open, no pad SHALL sound and no command SHALL execute.
Outside learn, keys SHALL keep their existing behavior.

#### Scenario: A command by its key
- **WHEN** the mode is open on the chop screen and the owner presses `M`
- **THEN** "cut" is picked and lit, and no cut is made

#### Scenario: Silent while learning
- **WHEN** the mode is open and the owner presses a pad key and the pad mode key `H`
- **THEN** no pad sounds, the mode of no pad changes, and `H` picks "pad mode"

### Requirement: Screen learn clearing needs confirmation

`Backspace` SHALL make "none" pending and SHALL say «This cannot be undone.».
`Enter` SHALL clear the selected element's control, and `Esc` SHALL keep it.

#### Scenario: Clear waits for Enter
- **WHEN** the cutoff, bound to k5, is picked and the owner presses `Backspace`
- **THEN** the label says `k5 → none` in the pending colour and the block says «This cannot be undone.»; after `Enter` the cutoff has
  no control and its label is gone, after `Esc` it keeps k5

### Requirement: Every pad parameter can be learned
The system SHALL let a control be learned for each pad parameter on its own: volume,
pitch, attack, decay, release, filter, cutoff, reso, start, end. A knob bound to one turns
that parameter of the selected pad on the pads screen, with the edit open or closed, with
the soft takeover, and for the change scope as the keys do.

#### Scenario: The cutoff on a knob
- **WHEN** k5 is learned for the cutoff and the owner turns it with the pad edit closed and then open on the ENV page
- **THEN** both times the cutoff of the selected pad moves, the decay does not

### Requirement: Edit parameters on the MIDI tab
The system SHALL list on the MIDI tab of F12, in PADS · EDIT, the pad parameters (volume,
pitch, attack, decay, release, filter, cutoff, reso, start, end) as knob rows, and in
CHOP · EDIT the chop parameters, so a knob bound to a parameter in the edit layer (by F10)
shows on its row there and can be relearned or cleared with `Backspace`, as every row.

#### Scenario: The cutoff in the edit on F12
- **WHEN** k5 was bound to the cutoff with the pad edit open and the owner opens F12, the
  MIDI tab, the PADS · EDIT group
- **THEN** the "pad cutoff" row of the group says k5, and `Backspace` on it leaves k5
  turning nothing in the edit

### Requirement: Reset to profile
The system SHALL offer on the MIDI tab, per connected device, an action that replaces the
device's bindings with the roles of its profile; it asks first and says «This cannot be
undone.», `Enter` resets, `Esc` keeps.

#### Scenario: Reset to profile
- **WHEN** the owner clears b7 and learns b3 for "next bank", then selects "reset to
  profile" for the X-Session Pro and confirms the question with Enter
- **THEN** left Cue (b7) opens pad edit again and right Headphone (b3) opens FX

#### Scenario: The reset question says that it has no undo
- **WHEN** the owner selects "reset to profile" for a device
- **THEN** the question says «This cannot be undone.»

### Requirement: Learn the keymap cleanup actions

F12 MIDI SHALL list `pad.copy` in PADS and `chop.assign_order`/`chop.hits_back` in CHOP.
F10 SHALL select them with Ctrl+C on Pads, Tab/Shift+H on Chop, or effective owner keys, without executing them.
They SHALL accept controller buttons/pads, not absolute knobs.

#### Scenario: Cleanup actions appear in their learn groups
- **WHEN** the owner opens the F12 MIDI tab
- **THEN** PADS lists `pad.copy` and CHOP lists `chop.assign_order` and `chop.hits_back`

#### Scenario: Pick pad copy in screen learn
- **WHEN** F10 learn is open on Pads and the owner presses Ctrl+C
- **THEN** `pad.copy` is selected, no copy is taken and no pad sounds

#### Scenario: Pick assign order in screen learn
- **WHEN** F10 learn is open on Chop and the owner presses Tab
- **THEN** `chop.assign_order` is selected and no plan or slice changes

#### Scenario: Pick hits back in screen learn
- **WHEN** F10 learn is open on Chop and the owner presses Shift+H
- **THEN** `chop.hits_back` is selected and no cuts or threshold change

### Requirement: Learned cleanup command behavior

Learned copy SHALL take the selected pad in hand and accept keyboard/controller pads as targets.
Assign-order and hits-back SHALL keep their Chop mode guards.
Old `edit.param_next` bindings SHALL keep switching assignment order.

#### Scenario: Learn a button for pad copy
- **WHEN** a button is bound to `pad.copy`, the owner presses it on Pads and hits a target pad
- **THEN** it takes and places the same copy as Ctrl+C and a keyboard target
- **AND** the button release does not take another copy or play a pad

#### Scenario: Learn a button for assign order
- **WHEN** a button bound to `chop.assign_order` is pressed while a plan is open
- **THEN** it switches by-hand and in-order exactly once and does not apply the plan
- **AND** outside assignment it does nothing

#### Scenario: Learn a button for hits back
- **WHEN** a button bound to `chop.hits_back` is pressed in Chop listen mode
- **THEN** it raises the threshold one step with the same cuts and undo rules as Shift+H
- **AND** it stays ignored during assignment

### Requirement: Cleanup bindings keep saved assignments

Saved cleanup-command bindings SHALL survive restart.
The cleanup SHALL NOT reset or reassign existing owner bindings or X-Session defaults.

#### Scenario: Cleanup learned bindings survive restart
- **WHEN** the owner saves bindings for all three new actions and restarts
- **THEN** they keep their assigned controls and all previous learned bindings stay unchanged

#### Scenario: Cleanup does not reset X Session controls
- **WHEN** the cleanup is installed with an initialized or owner-modified X-Session profile
- **THEN** all its controls keep their roles without a reset or new unsafe direct command

### Requirement: Learning preserves the common status

Screen learning SHALL keep the shared status row and its safety indicators visible.
Its learning block SHALL stay inside the existing three-row help band without moving the title, grid or notice row.
The block SHALL distinguish selected context, pending or refusal detail, and working next-step controls.
Long labels SHALL shorten before next-step controls disappear.
Learning input, silence, confirmation and saved assignments SHALL remain unchanged.

#### Scenario: Learning keeps safety and next steps visible
- **WHEN** keyboard or raw MIDI opens screen learning while save state, recording or audio warnings are present
- **THEN** the status retains its applicable safety indicators at 80×26 and 120×40
- **AND** the learning block shows its selected context and working next steps without moving the grid

### Requirement: Learn transport controls

F12 MIDI SHALL list `transport.toggle`, `metronome.toggle`, `transport.tempo_up`, `transport.tempo_down` and their `_fine` forms as GLOBAL button actions. It SHALL list `transport.tempo` as a GLOBAL knob parameter. Existing confirmation, clear, layer precedence, input ordering and saved-binding rules SHALL apply. Press actions SHALL execute once, not again on release.

#### Scenario: Raw MIDI buttons control transport and metronome
- **WHEN** raw MIDI presses and releases reach learned transport and metronome buttons through the production profile and dispatch
- **THEN** their actions match the keyboard path and releases do not repeat them

#### Scenario: Raw MIDI tempo buttons match keyboard steps
- **WHEN** raw MIDI uses learned coarse or fine tempo buttons
- **THEN** each press changes tempo by 1 or 0.1 BPM with the same bounds as keyboard input

#### Scenario: Transport learn selects without playing
- **WHEN** the owner selects new transport controls in F12 MIDI or screen learn and moves a control
- **THEN** the binding remains pending until confirmation and selection does not execute the transport command
- **AND** a knob cannot bind to a button command through screen learn

### Requirement: Absolute tempo knob

A learned tempo knob SHALL map MIDI values 0–127 to 40.0–300.0 BPM, rounded to 0.1 BPM. Existing jump, pickup and scale takeover SHALL apply separately per device and control. A keyboard tempo change or project switch SHALL use the current tempo for takeover. Successful changes SHALL show the existing value popup with BPM and its range.

#### Scenario: Tempo knob maps its full range
- **WHEN** a learned absolute tempo knob sends raw MIDI values 0, 64 and 127 through production dispatch
- **THEN** tempo becomes 40.0, 171.0 and 300.0 BPM in jump mode
- **AND** the value popup identifies tempo in BPM

#### Scenario: Tempo pickup remains separate per controller
- **WHEN** two learned tempo knobs use pickup and the keyboard changes tempo between their movements
- **THEN** each knob must reach the current tempo under the existing per-control takeover rules
- **AND** moving one control does not unlock the other

### Requirement: Transport bindings preserve controller roles

Adding transport SHALL NOT reset, seed again, reassign or rewrite existing X-Session roles or owner bindings. Saved transport bindings SHALL survive restart. Transport commands from a previous project SHALL NOT change the new project's clock. The incomplete SMC-PAD template SHALL remain unverified.

#### Scenario: New transport bindings survive restart without a profile reset
- **WHEN** the owner saves transport bindings and restarts with existing X-Session assignments
- **THEN** the new bindings and all unchanged assignments retain their roles without reseeding

#### Scenario: Late transport commands stay in their original project
- **WHEN** a queued transport or tempo command belongs to the old project and a new project opens
- **THEN** that command does not start, stop or change the new project's clock

### Requirement: Learn the Pitch Gate command

F12 MIDI SHALL list `pad.pitch_gate_toggle` as a PADS button action. F10 SHALL select it by its effective key without changing a pad. Existing pending confirmation, cancellation, clear and layer precedence SHALL apply. Screen learn SHALL refuse knobs or faders for this command. A learned press SHALL act once, with no action on release.

#### Scenario: Raw MIDI Pitch Gate button matches the keyboard
- **WHEN** learned note buttons and CC buttons send raw presses and releases through the production profile and dispatch on Pads
- **THEN** each press applies the same scope toggle and undo result as the keyboard
- **AND** release does not toggle again, while a PADS-only assignment does not execute on another screen

#### Scenario: Pitch Gate learning retains confirmation and control types
- **WHEN** F10 or F12 selects Pitch Gate and the owner moves, replaces, confirms, cancels or clears its pending control
- **THEN** existing learn rules retain their pending and saved states without executing Pitch Gate
- **AND** screen learn rejects an absolute knob or fader for the button command

### Requirement: Pitch Gate bindings preserve controller state

New bindings SHALL survive restart without reseeding devices or changing existing owner and factory roles. Playback and the toggle SHALL use current learned transport and PADS routes. The unfinished SMC-PAD example SHALL remain unverified. This change SHALL NOT require a hold, relative encoder or command panel.

#### Scenario: Pitch Gate binding survives restart without a controller reset
- **WHEN** the owner saves a learned Pitch Gate button alongside transport and existing X-Session assignments, then restarts
- **THEN** all those assignments keep their saved roles without profile reset or reseeding
- **AND** the SMC-PAD example gains no claimed factory mapping or physical acceptance

### Requirement: Learn pattern recording commands

F12 MIDI SHALL list `pattern.record`, `pattern.controls`, `pattern.erase` and `pattern.undo` as GLOBAL button actions. It SHALL list `pattern.param_prev`, `pattern.param_next`, `pattern.value_dec` and `pattern.value_inc` as buttons. Existing confirmation, clearing, persistence and layer precedence SHALL apply. Presses SHALL execute once. Releases SHALL NOT toggle commands or trigger pad sound.

#### Scenario: Learn and retain recording command buttons
- **WHEN** separate note or CC buttons are learned for all new pattern commands, confirmed and the program restarts
- **THEN** those commands retain their controls without changing existing owner or X-Session bindings
- **AND** pending assignments, Esc cancellation and Backspace clearing keep their existing rules

#### Scenario: Pattern recording buttons work on every screen
- **WHEN** learned pattern buttons send raw MIDI through production profiles and dispatch on every current screen
- **THEN** they match keyboard recording, controls, erasure and pass Undo behavior without changing screens
- **AND** each release produces no second command or extra hit

### Requirement: Learn absolute pattern parameters

F12 MIDI SHALL list `pattern.bars`, `pattern.quantize` and `pattern.strength` as GLOBAL knob parameters. Values 0–127 SHALL map to each permitted value list by nearest index, with ties later. Existing jump, pickup and scale response SHALL apply separately per device and control. Phase restrictions SHALL match keyboard controls.

#### Scenario: Absolute pattern knobs use their complete ranges
- **WHEN** learned knobs send 0, 64 and 127 in jump mode
- **THEN** bars become 1, 33 and 64, quantize becomes Off, 1/32 and 1/32T, and strength becomes 0, 50 and 100
- **AND** changes show the applied pattern parameter without changing raw timing

#### Scenario: Pattern takeover follows the current value and device
- **WHEN** two controllers use pickup or scale and the keyboard changes a pattern setting between their movements
- **THEN** each control follows its own current takeover state and parameter value
- **AND** pickup waiting and phase refusal do not report an unapplied value

### Requirement: Pattern controller input retains causal order

A recording or erasure command SHALL take effect before a following pad event from the same ordered production input stream. Deferred hits SHALL keep their original velocity, source, project and release. Commands or capture from an old project SHALL NOT change the new project's recording. Invalid shared focus SHALL reject new actions without losing old releases.

#### Scenario: Raw recording command precedes its following hit
- **WHEN** raw MIDI starts recording during playback and sends a pad press and release before the next UI update
- **THEN** the accepted hit belongs to that recording pass with its actual velocity and duration
- **AND** ending recording before another hit keeps that later hit out of the pass

#### Scenario: Raw erasure command precedes its target hold
- **WHEN** raw MIDI enables erasure and sends a target press, release and erasure-off command before a redraw
- **THEN** the target remains silent and erases only its accepted interval
- **AND** delayed notifications cannot convert it into a sounding or recorded pad

#### Scenario: Stale controller work cannot enter another recording pass
- **WHEN** old-project commands, capture or deferred notifications arrive after another project or pass becomes current
- **THEN** they cannot add rows, change phase or erase the new pattern
- **AND** releases still complete their original permitted sound ownership

### Requirement: Pattern learning does not imply factory support

New pattern actions SHALL use existing MIDI learning without resetting device bindings. The incomplete SMC-PAD example SHALL remain unverified. Pattern recording SHALL NOT silently select microphone capture by screen or transport state. This change SHALL NOT introduce factory RECORD holds, STOP layers or a tap-and-hold dispatcher.

#### Scenario: Learned pattern recording never changes into microphone capture
- **WHEN** a learned record button is used while stopped or playing on Pads, Files, Chop, FX and Settings
- **THEN** it always addresses A1 recording and never the microphone
- **AND** existing microphone controls remain separate without an invented SMC-PAD factory assignment

### Requirement: Learn pattern view commands

F12 MIDI SHALL list `pattern.view_prev` and `pattern.view_next` as GLOBAL button actions. A learned button SHALL change the view through the same App action as the keyboard keys. It SHALL use existing confirmation, clearing, persistence and layer precedence. No factory device binding SHALL be introduced.

#### Scenario: Learned pattern view buttons change only the view
- **WHEN** a learned CC button for `pattern.view_next` arrives through raw MIDI profile routing on Pads
- **THEN** the view becomes finer, as with Alt+Up
- **AND** raw rows, history and dirty state stay unchanged, and a following MIDI pad note still plays its pad

### Requirement: Learn pattern tidy commands

F12 MIDI SHALL list `pattern.clear` as a GLOBAL button action. A learned button SHALL run the same App action as the keyboard path and SHALL still ask first. A learned `pattern.erase` button SHALL toggle whole-pad erasure on Pads outside a pass, as Alt+E does. In that mode, MIDI pad notes SHALL erase whole pads as keyboard pads do. No factory device binding SHALL be introduced.

#### Scenario: Learned erase and clear buttons match the keys
- **WHEN** learned CC buttons toggle erasure on Pads and run Clear A1 through raw MIDI profile routing
- **AND** a MIDI pad note arrives in erasure
- **THEN** the note erases its whole pad without sound, as a keyboard pad does
- **AND** Clear A1 asks before it clears, and each result is one Undo step

### Requirement: Knobs turn pattern controls while they are open

While the setup focus is on, edit knobs 1, 2 and 3 SHALL turn bars, quantize and strength. Other learned knobs that change a pad, a slice or an effect SHALL change nothing. Master volume, tempo and the learned pattern knobs SHALL keep their roles. MIDI pad notes SHALL still play pads.

#### Scenario: Knobs turn A1 while pattern controls are open
- **WHEN** the setup focus is on and raw MIDI turns edit knobs 1–3 and a learned pad volume knob
- **THEN** bars, quantize and strength change, and the pad volume stays unchanged
- **AND** a MIDI pad note plays its pad

### Requirement: Learn the A1 overview screen action

F12 MIDI SHALL list `screen.pattern` as a GLOBAL button action. A learned note or CC button SHALL open the same Pattern screen as F5. Existing confirmation, clearing, persistence and layer precedence SHALL apply. Learning SHALL NOT open the Pattern screen or make a pad sound. No factory profile binding SHALL be added.

#### Scenario: Learned overview button follows screen and learning rules
- **WHEN** the owner learns `screen.pattern` through a raw MIDI note or CC, confirms it, saves and reloads
- **THEN** a button press opens the Pattern screen as F5 does, without changing existing bindings
- **AND** selection, cancellation and release during learning do not open the Pattern screen or play a pad

### Requirement: Learn the empty-bank switch

F12 MIDI SHALL list `pattern.overview_empty_toggle` as a button action. A learned note or CC button SHALL add or remove the empty rows of the selected bank only while the Pattern screen is open. The action SHALL keep the ordinary confirmation, clearing and persistence rules. No factory profile binding SHALL be added.

#### Scenario: Learned empty-bank button changes only visibility
- **WHEN** the owner learns the empty-bank action and sends a raw MIDI button press on and off the Pattern screen
- **THEN** only the press on the Pattern screen changes the shown rows
- **AND** the pattern, pad modes and the current bank stay unchanged

### Requirement: A1 correction actions can be learned

F12 MIDI SHALL list `pattern.step_edit`, `pattern.step_prev`, `pattern.step_next`, `pattern.event_prev` and `pattern.event_next` as button actions. Existing view, bank and Undo actions SHALL keep their learned routes. Learning SHALL keep confirmation, clearing, persistence and layer priority. No factory mapping SHALL be added.

#### Scenario: Learned correction buttons persist
- **WHEN** the owner learns note or CC buttons for correction, step and event actions, then saves and reloads
- **THEN** the actions remain available without replacing other assignments or factory defaults
- **AND** learning selection, cancellation and release do not execute an edit action

#### Scenario: Keyboard and raw MIDI correct the same hit
- **WHEN** keyboard and learned raw MIDI routes remove the same event from separate copies of A1
- **THEN** both runs keep identical raw rows, settings, Undo order and silent edit behavior
- **AND** later ordinary pad presses keep Shift velocity and actual MIDI velocity

### Requirement: Learn one shared confirm button

F12 MIDI SHALL list `ui.confirm` as a GLOBAL button action. The owner SHALL be able to learn a note or CC button for it. Learning SHALL keep the existing pending, save, cancel, clear, and restart rules. No factory profile SHALL gain a confirm binding in this change.

#### Scenario: Confirmation learning stays pending
- **WHEN** the owner selects `ui.confirm` in MIDI learning, moves a button, cancels or saves the pending binding
- **THEN** the learning steps do not answer an open question or change the underlying screen
- **AND** only a saved binding can confirm after learning closes

### Requirement: Learned confirmation uses the current input owner

While a picker or a question that accepts MIDI confirmation is open, a learned confirm press SHALL reach it before a screen or edit binding. A release, repeated press, or disconnect SHALL NOT add another confirmation. Target limits and input order SHALL stay. Earlier pad releases SHALL reach their original pads.

#### Scenario: Learned confirm answers every current question
- **WHEN** a learned note or CC button sends raw MIDI for each current question type through the shipped profile and dispatch
- **THEN** each press answers the applicable question once when the target permits it, or leaves a binding question open
- **AND** the button release does not answer again or play a pad

#### Scenario: Learned confirm selects in both pickers
- **WHEN** a learned confirm button sends raw MIDI while the path picker or project picker has a selected item
- **THEN** the picker uses only its current target and existing refusal rules
- **AND** no screen action below the picker runs

#### Scenario: Question confirmation wins over a screen binding
- **WHEN** the same controller button has GLOBAL `ui.confirm` and a screen or edit action, then a question opens
- **THEN** its press answers the question without running the screen or edit action
- **AND** outside the question the existing screen or edit action keeps its priority

#### Scenario: Confirm cannot consume an earlier pad release
- **WHEN** a Gate pad starts before a question, a learned confirm button answers it, and the original pad control releases
- **THEN** the original voice receives its release and no new pad or second confirmation starts

### Requirement: Learn tap and hold on one button

On a button action row, F12 MIDI SHALL let the owner choose tap or hold with J and L before moving a control. Tap SHALL be the default. The pending line SHALL name the selected gesture, the control, and any action that would lose the selected slot. Enter SHALL save only that slot. Esc SHALL keep both existing slots. The other slot on the same control SHALL remain. Pad and bank runs SHALL also wait for Enter.

#### Scenario: Learn two actions on one button
- **WHEN** the owner learns `transport.toggle` as tap and `metronome.toggle` as hold on the same button in GLOBAL
- **THEN** a short press changes transport on release and a hold changes the metronome once
- **AND** both assignments remain after a restart

#### Scenario: Cancel a pending hold
- **WHEN** a button already has a tap, the owner selects a hold action, moves that button, and presses Esc
- **THEN** neither slot changes and the config file stays unchanged

#### Scenario: Reassign one gesture slot
- **WHEN** a button has a tap and a hold, and the owner learns a different hold action on that button
- **THEN** the new action replaces only its hold action
- **AND** the pending warning names the old hold action and the tap remains

#### Scenario: Clear one gesture slot
- **WHEN** a button has a tap and a hold, and the owner clears the row for its hold action
- **THEN** its tap remains and acts on press again
- **AND** no hold action remains after a restart

### Requirement: Saved button actions keep their old timing

The user config SHALL accept an existing action string as an immediate press binding. A new tap and hold binding SHALL use one table on the control with `tap` and `hold` keys. The new binding format SHALL NOT by itself rewrite an old string. The existing FX binding migration MAY save the user config. Adding a hold to that control SHALL preserve its old action as tap, which then acts on release.

#### Scenario: Old saved action stays immediate
- **WHEN** the program loads an existing user config that binds a button to one action string
- **THEN** that action runs on press, the MIDI row shows the binding, and a save for another reason keeps the binding as a string

#### Scenario: Add a hold to an old binding
- **WHEN** the owner learns a hold on a button whose saved string action already runs on press
- **THEN** the old action becomes its tap and runs on release
- **AND** the new hold runs at the threshold or when the owner uses another control

### Requirement: Learned button slots stay visible and valid

The MIDI list and profile seeding SHALL show and save both gesture slots. The program SHALL remove an invalid action name with the existing warning. It SHALL keep a valid action in the other slot.

#### Scenario: Seed a profile with two actions
- **WHEN** a new device profile gives one button tap and hold actions and the owner connects the device for the first time
- **THEN** the program copies both actions to the user config once
- **AND** later owner edits to either slot win on restart

### Requirement: Binding changes are keyboard only

Outside the fixed SMC-PAD editor, F10 Learn and normal binding changes in F12 MIDI SHALL start and save from the keyboard. The controller SHALL select a control or cancel with P1. The fixed editor SHALL support SMC-PAD map edits. Recovery SHALL also offer profile reset. Other settings SHALL keep their routes.

#### Scenario: The MIDI tab names the keyboard path
- **WHEN** the owner opens the normal F12 MIDI tab at 80×26 and at 120×40
- **THEN** the tab names F10 and Enter for the keyboard path

#### Scenario: The controller can cancel a binding but cannot save it
- **WHEN** a pending keyboard binding, normal reset, layout update or forget question is open outside the SMC-PAD editor
- **THEN** P4 cannot change the map and the screen shows the key to use
- **AND** P1 cancels the pending change
- **AND** Enter saves a new binding when the owner confirms it

### Requirement: The Setup choose cell changes no binding

The Settings page SHALL show choose on P5. It SHALL act as Enter only on rows that change no binding: groups, knob response, hold time, PAD BANK preference and the Paths picker. On action, set, reset or layout rows, it SHALL change no binding and say Bindings: keyboard only (F10, Enter). The fixed SMC-PAD editor and recovery routes SHALL remain available.

#### Scenario: Choose opens a group but starts no learning
- **WHEN** the owner selects a group row on the F12 MIDI tab and presses `choose` from the SMC-PAD, and then selects an action row and presses `choose`
- **THEN** the group opens, and on the action row no learning starts and a notice says «Bindings: keyboard only (F10, Enter)»

### Requirement: Save explicit MIDI binding edits before use

The app SHALL save an explicit MIDI binding edit before it changes the active bindings. This rule applies to learn, each step of a run, clear, reset and layout review. An error SHALL keep the old file and active bindings. The app SHALL report the error and let the owner retry or cancel. A failed run step SHALL keep its position and earlier saved steps. The editor SHALL NOT write to the controller.

#### Scenario: Failed binding save keeps the active map
- **WHEN** the owner confirms a MIDI binding edit and the user file cannot be replaced
- **THEN** the file and the active map stay the same and the app reports a save failure
- **AND** the owner can retry after the problem is gone or cancel without a map change
- **AND** a successful retry takes effect without a restart and stays saved

### Requirement: Save profile reset in one file update

The app SHALL save the reset map and its device record in one update to the user file.

#### Scenario: Failed reset keeps the map and device record
- **WHEN** the owner confirms a reset and the user file cannot be replaced
- **THEN** the old file, active bindings and seeded device list stay the same
- **AND** a successful retry saves both sections and replaces the selected profile only

### Requirement: The fixed editor learns an SMC-PAD assignment

On an action or run row, P5 SHALL start Learn. P7 SHALL select tap or hold for a button action before Learn. Only a physical control of the originating Master SHALL enter the candidate. Capture SHALL not play a pad or run its old action. P1 and P4 SHALL remain available as candidates. The screen SHALL show the action, the candidate, what it replaces, and the next controls.

#### Scenario: A captured answer pad needs a second press
- **WHEN** the owner starts Learn and presses P4 as the control
- **THEN** the editor shows a candidate and does not save
- **AND** after release, a new P4 press saves it and a separate run with P1 cancels it
- **AND** a held repeat or another device does not answer

### Requirement: The editor saves before it activates learned bindings

P4 SHALL confirm the pending binding, and P1 SHALL cancel it. P5 SHALL discard the candidate and wait for another control. A save failure SHALL keep the old map, the candidate and the current run step. Cancel or disconnect SHALL keep the saved run steps only.

#### Scenario: Failed controller save keeps the active binding
- **WHEN** a controller confirmation fails to save
- **THEN** the active map stays the same and the editor shows Save and Cancel
- **AND** a successful retry activates the binding once

### Requirement: The fixed editor changes only the SMC-PAD map

P6 SHALL ask before the editor forgets an assignment on the selected row. P5 SHALL ask before it resets the profile or applies a layout change. P4 SHALL apply a successful save and P1 SHALL cancel. Only the SMC-PAD profile SHALL change. On failure the question SHALL stay. The screen SHALL name the edit and its scope.

#### Scenario: Controller map maintenance keeps other profiles
- **WHEN** the owner confirms Forget, Reset or a layout change in separate runs
- **THEN** only the SMC-PAD map changes after a successful save
- **AND** P1 leaves the file unchanged

### Requirement: The automatic cut amount waits for layout review

The saved Chop knob 7 role `chop.threshold` SHALL remain until the owner accepts the layout review. The review SHALL offer `chop.auto_amount` for that previous factory role. It SHALL keep a different owner role. The existing keyboard confirmation and save checks SHALL apply.

#### Scenario: The old hit threshold role waits for review
- **WHEN** the owner has the previous factory Chop knob 7 role and opens the layout review
- **THEN** the review offers the automatic cut amount, and Cancel keeps the saved threshold role
- **AND** accepting that slot saves the new amount role for the next start
- **AND** a different owner role on knob 7 is absent from the offer
