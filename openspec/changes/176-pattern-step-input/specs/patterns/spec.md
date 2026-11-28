## ADDED Requirements

### Requirement: Step Edit pads are steps by default

Step Edit SHALL open in pads = steps. The 16 pads SHALL be the steps of the selected row on the visible page, in pad grid order.
A pad hit on an empty step SHALL add one hit with the received velocity. Keyboard Shift SHALL give full velocity.
A new step SHALL play the row's pad once. A hit on a used step SHALL remove one hit without sound.

#### Scenario: Four kicks need four pad hits
- **WHEN** the owner opens Step Edit on the kick row and presses the pads 1, 3, Q and E
- **THEN** the kick row gets hits on steps 1, 3, 5 and 7 and each new hit sounds once
- **AND** no other row changes and the time cursor does not move

#### Scenario: Pads as steps keep the hit velocity
- **WHEN** the owner adds steps with a keyboard pad, Shift and a keyboard pad, and soft and hard SMC-PAD hits
- **THEN** the steps keep the keyboard, full, soft and hard velocities
- **AND** a second hit on each step removes it silently

### Requirement: Pads as steps follow the page cells

The pads SHALL map to the first 16 cells of the visible page. A page with fewer cells SHALL leave the other pads without a step.
Those pads SHALL make no sound and no edit. U/O and SMC-PAD LEFT/RIGHT SHALL move the page.

#### Scenario: Pads as steps follow fine and short pages
- **WHEN** the owner uses pads = steps on a 1/32 page and on a page of one beat
- **THEN** the pads reach the first 16 cells of the 1/32 page, and on the short page only the pads of its cells edit
- **AND** U/O move to the next page and the same pads edit its cells

### Requirement: Tab switches the pads mode in Step Edit

In Step Edit, `pattern.pads_mode` SHALL switch between pads = steps and pads = sounds.
Pads = sounds SHALL keep the cursor edit of change 98a. The mode SHALL stay for the next Step Edit until the project changes.
A switch SHALL change no hit, history or dirty state.

#### Scenario: Pads mode switch keeps the pattern
- **WHEN** the owner switches to pads = sounds, edits a hit, leaves and opens Step Edit again
- **THEN** Step Edit opens in pads = sounds and the edit stays
- **AND** the switch itself adds no Undo step and no dirty mark

### Requirement: Backspace deletes the hit at the cursor

On the Pattern screen, `pad.clear` SHALL delete one hit of the selected row at the cursor. An empty cell SHALL change nothing and say so.
Backspace held with a pad SHALL erase that pad, as `pattern.erase` does. Each delete SHALL be one Undo step.

#### Scenario: Backspace deletes one hit at the cursor
- **WHEN** the owner selects a used step of the snare row and presses Backspace, then presses it on an empty step
- **THEN** the first press removes one snare hit and the second press only shows that the step is empty
- **AND** Ctrl+Z restores the removed hit

### Requirement: Clear the selected row

On the Pattern screen, `pattern.row_delete` SHALL ask before it removes all hits of the selected row. Yes SHALL remove them as one Undo step.
No SHALL keep them. A pass or count-in SHALL refuse the action with its next step.

#### Scenario: Clear a row after a question
- **WHEN** the owner presses Ctrl+Backspace on the hat row, answers No, then repeats and answers Yes
- **THEN** No keeps all hat hits and Yes removes only the hat hits
- **AND** one Ctrl+Z restores the hat row

### Requirement: Pattern screen Undo follows time order

On the Pattern screen, Ctrl+Z and Ctrl+Y SHALL undo and redo the latest owner action in time order.
This SHALL include passes, step edits, deletes, row clears and setup changes.
When a newer structural edit blocks a pattern step, the notice SHALL name that edit.

#### Scenario: One Undo history covers passes and steps
- **WHEN** the owner records a pass, adds a step and clears a row, then presses Ctrl+Z three times and Ctrl+Y once
- **THEN** the row, the step and the pass go back in reverse order, and Ctrl+Y brings the pass back
- **AND** a newer pad swap blocks an older pass and the notice names the swap

### Requirement: Steps written with pads play on their steps

A beat written only in pads = steps SHALL play each hit at the first tick of its step with its stored velocity.
The offline render SHALL have finite samples, no clipping, onsets within one sample and no clicks.

#### Scenario: Pads as steps beat plays on its steps
- **WHEN** the test writes a one-bar beat at 120 BPM only through pads = steps with soft, medium and loud hits
- **THEN** `renders/176-pattern-steps.wav` has each onset within one sample of its step
- **AND** the render has finite samples, no clipping, no clicks and three distinct hit levels

## MODIFIED Requirements

### Requirement: A1 step edit adds one hit at an empty cell

In pads = sounds, a new keyboard or raw MIDI pad press on an empty cell SHALL add one raw A1 hit for that absolute pad. The hit SHALL use the first tick of the cursor cell and keep the received velocity. Shift plus a keyboard pad SHALL give full velocity. A OneShot pad SHALL store zero Gate ticks. A Gate pad SHALL store one current view-cell length. The edit press, repeat, and release SHALL make no immediate pad sound. Only the first press SHALL edit.

#### Scenario: Step input adds at an empty cursor without sound
- **WHEN** the owner presses a keyboard pad normally and with Shift, then a raw MIDI pad at an empty cursor cell in pads = sounds
- **THEN** each accepted press adds one hit at that cell with its source velocity and no immediate sound
- **AND** repeats and releases add nothing, while ordinary pad play works after leaving edit

#### Scenario: Step input keeps Gate length and saved tick
- **WHEN** the owner adds OneShot and Gate pads at a fine view cell while capture quantize uses a coarse grid
- **THEN** both hits play at the selected cell, the OneShot has zero Gate ticks, and the Gate lasts one view cell
- **AND** changing view or quantize later does not move either saved hit

### Requirement: Step pad press shows its row target

In pads = sounds, a pad press SHALL select that pad's row and keep it visible before the system changes its
hit at the selected step. A press on another pad SHALL leave hits on other pad rows
unchanged. The selected row SHALL use a mark separate from the time cursor.

#### Scenario: Step pad press changes only its own row
- **WHEN** the owner selects a step on pad 1 in pads = sounds and presses Q in the same bank
- **THEN** the time column stays on that step and Q becomes the selected row
- **AND** only Q gains or loses a hit while pad 1 keeps its hit

### Requirement: A1 keeps the selected position during correction

Entry to Step Edit SHALL use the selected position of the Pattern screen when the owner selects a cell.
Enter, F7, Esc, and command pad 1 SHALL return to the Pattern screen view with the last edit position.
The existing input owners SHALL retain their priority.
A pad edit result SHALL show the target pad, the global step, and the action.

#### Scenario: A1 keeps the chosen step through edit and Undo
- **WHEN** the owner selects a later step, enters Step Edit, adds a hit, then uses Undo and Back
- **THEN** the pad edit reports its pad, step, and result
- **AND** Undo restores the hit state and the Pattern screen keeps the edited step
