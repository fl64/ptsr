## ADDED Requirements

### Requirement: Pattern row knobs

Knob 2 SHALL select the next or previous shown pad row without sound on the Pattern screen.
Outside Step Edit, knob 1 SHALL do the same, so the two knobs do not differ there. In Step Edit, knob 1 SHALL move the step.
The shown rows SHALL be the pads with visible hits and the selected pad, in bank order.
A row change SHALL change no hit and make no sound.

#### Scenario: Knob 2 selects the row in Step Edit
- **WHEN** the owner is in Step Edit with pads = steps on a pattern with hits on two pads and turns knob 2
- **THEN** the selected row moves to the other pad without sound and the badge names the new row
- **AND** a pad hit writes into the new row

#### Scenario: Knobs 1 and 2 both select a row outside Step Edit
- **WHEN** the owner turns knob 1 and then knob 2 outside Step Edit
- **THEN** each turn moves the selected row to the next or previous shown row without sound
- **AND** no step moves

### Requirement: Pattern knobs sit in pairs on one row

Bank 1 SHALL have four pairs on the Pattern screen: 1 and 2 are step and row, 3 and 4 are bars and tempo, 5 and 6 are view grid and record quantize, 7 and 8 are strength and master.
Each pair SHALL be neighbors on one physical row, the lower role on the left. The layout check SHALL reject a split or reversed pair.

#### Scenario: Pattern knob pairs share one row
- **WHEN** the layout check reads the shipped SMC-PAD profile
- **THEN** the four pairs of bank 1 are neighbors on one physical row each, in the order 1–2, 3–4, 5–6 and 7–8 from the bottom
- **AND** the check rejects a pair that is split or reversed

#### Scenario: Pattern knobs change their own values
- **WHEN** raw MIDI turns knobs 3 to 8 of bank 1 on the Pattern screen
- **THEN** bars, tempo, the view grid, record quantize, strength and master volume change, each with its own knob
- **AND** a turn of one knob changes no other value

### Requirement: Pattern view grid knob

Knob 5 SHALL change the view grid on the Pattern screen. One step to the right SHALL make the grid one division finer and one step to the left one division coarser, as Y and H do.
The view SHALL stop at 1/64 and 1/4. The turn SHALL change no saved hit, no record quantize and no history entry.

#### Scenario: View grid knob stops at the ends
- **WHEN** the owner turns knob 5 to the right and to the left on the Pattern screen, then past both ends
- **THEN** each step changes the view by one division as Y and H do
- **AND** the view stops at 1/64 and 1/4
- **AND** saved hits, record quantize and history stay unchanged

### Requirement: LEFT and RIGHT move bar pages on the Pattern screen

On the Pattern screen with the panel hidden, LEFT and RIGHT SHALL move to the previous and next bar page, outside and inside Step Edit.
The header SHALL name the new page. The move SHALL stop at the first and the last page. It SHALL change no hit and make no sound.
With the panel visible, LEFT and RIGHT SHALL move the panel views.

#### Scenario: LEFT and RIGHT move bar pages on the Pattern screen
- **WHEN** the owner presses RIGHT and LEFT on a two-bar pattern with the panel hidden, then with the panel visible
- **THEN** each press with the panel hidden moves one bar page and the header names it
- **AND** the page stops at the first and the last page, no hit changes and no pad sounds
- **AND** with the panel visible the presses move the panel views and the bar page stays

### Requirement: Pattern routes have counted presses

`docs/CONTROLLER-PATHS.md` SHALL list six pattern routes with the presses of the keyboard and of the SMC-PAD: record a beat, write four kicks, add a ghost snare, delete a hit, change the length and tap the tempo.
A test SHALL walk each route from the Pattern screen with keyboard events and with raw MIDI.
The presses SHALL not be more than the counts of the route scenario.

#### Scenario: Six pattern routes take the counted presses
- **WHEN** the owner starts on the Pattern screen with a kick on pad 1, a snare on pad 2, a stopped transport and a hidden SMC-PAD panel
- **THEN** the keyboard presses are 2, 2, 2, 2, 3 and 2 for the six routes in the order of the requirement
- **AND** the SMC-PAD presses with PAD BANK held are 2, 4, 4, 4, 0 and 3
- **AND** the pad hits are separate: 4 for the four kicks, 2 for the ghost snare and 1 for the deleted hit
- **AND** `docs/CONTROLLER-PATHS.md` lists each route with these counts

## MODIFIED Requirements

### Requirement: A1 controls use the shipped pattern encoder context

On the Pattern screen, the shipped pattern encoder context SHALL apply, also without the setup focus.
Outside Step Edit, knob 1 SHALL select the next or previous shown pad row without sound. In Step Edit, it SHALL move the selected step.
Knob 2 SHALL select the row. Knobs 3 to 7 SHALL change bars, tempo, the view grid, record quantize and strength.
Leaving the Pattern screen SHALL restore the screen roles.
Master volume, held releases, panel cells and overlays SHALL retain priority.

#### Scenario: A1 encoders follow the open controls on every screen
- **WHEN** separate keyboard and raw MIDI runs change bars, quantize or strength on the Pattern screen
- **THEN** both runs reach the same values and bounds, and the MIDI run needs no setup cell
- **AND** leaving the Pattern screen restores the screen roles

#### Scenario: Knob 1 selects a row outside Step Edit
- **WHEN** raw MIDI turns knob 1 on the Pattern screen with hits on pads of two banks, then in Step Edit
- **THEN** outside Step Edit the selected pad moves to the next shown row, also into the other bank, with no sound
- **AND** in Step Edit the same turn moves the selected step, and the knob strip names `row`, then `step`

### Requirement: A1 encoder bindings survive profile seeding

The pattern roles SHALL have a separate learned group. The owner's pattern bindings SHALL take priority over the shipped roles. A new SMC-PAD profile SHALL seed the group. For an already seeded profile, the program SHALL add the shipped group only if the group is absent. It SHALL leave an existing group unchanged, including an empty group after owner removals.
The layout review SHALL offer the earlier shipped pattern roles as changes to the new roles.

#### Scenario: A1 encoder bindings survive profile seeding and owner changes
- **WHEN** a new or already seeded SMC-PAD profile loads, and the owner replaces or removes a pattern-group binding
- **THEN** the program adds the shipped pattern group only if no saved pattern group exists
- **AND** the owner's binding or removal wins on the Pattern screen
- **AND** the underlying screen bindings, other devices and saved owner bindings stay unchanged

#### Scenario: A1 encoder context preserves input owners and held pads
- **WHEN** a question, picker, text line or learning mode opens over the Pattern screen, or a held Gate pad crosses the end of the setup focus
- **THEN** the active input owner keeps priority, no pattern setting changes behind it, and the Gate release stops its original pad

#### Scenario: Saved pattern roles change only after a review
- **WHEN** a saved SMC-PAD map holds the earlier shipped pattern roles and the owner cancels the layout review once, then accepts it
- **THEN** the cancel keeps the earlier roles
- **AND** the accept gives knobs 3 to 7 the roles of the Pattern screen
- **AND** an owner binding on a pattern knob stays

### Requirement: Some controller routes use a shared path

Pad banks MAY use the Pads list. Tempo MAY use only Pattern transport. Pad and A1 commands MAY use their screen actions. Assign order MAY use the Chop menu. A Chop trim clear MAY use knobs 5 and 6 turned to the ends. An A1 pass undo MAY use the undo cell. The setup line values MAY use the Pattern knobs. A row clear MAY use `erase` and a hit on the pad of that row. Binding changes SHALL have no controller route.

#### Scenario: Trim clear and A1 pass undo have controller routes
- **WHEN** the reach test checks `chop.region_clear` and `pattern.undo` without their panel cells
- **THEN** knobs 5 and 6 turned to the ends clear the trim, and the undo cell undoes the A1 pass

#### Scenario: Setup values and a row clear have controller routes
- **WHEN** the reach test checks `pattern.controls` and `pattern.row_delete` without a panel cell for either
- **THEN** knobs 3 to 7 change the setup values as the setup focus keys do
- **AND** `erase` with a hit on the pad of the selected row removes the hits of that row as one Undo step
