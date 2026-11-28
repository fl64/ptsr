## MODIFIED Requirements

### Requirement: A1 controls use the shipped pattern encoder context

On the Pattern screen, the shipped pattern encoder context SHALL apply, also without the setup focus.
Outside Step Edit, knob 1 SHALL select the next or previous shown pad row without sound. The shown rows are the pads with visible hits and the selected pad, in bank order. In Step Edit, knob 1 SHALL move the selected step. The knob strip SHALL name the knob 1 role `row` or `step`. Knob 2 SHALL change tempo. Knobs 3, 4 and 5 SHALL change quantize, strength and bars.
Leaving the Pattern screen SHALL restore the screen roles.
Master volume, held releases, panel cells and overlays SHALL retain priority.
The Controller tab and the knob strip SHALL show the current roles.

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

#### Scenario: A1 encoder bindings survive profile seeding and owner changes
- **WHEN** a new or already seeded SMC-PAD profile loads, and the owner replaces or removes a pattern-group binding
- **THEN** the program adds the shipped pattern group only if no saved pattern group exists
- **AND** the owner's binding or removal wins on the Pattern screen
- **AND** the underlying screen bindings, other devices and saved owner bindings stay unchanged

#### Scenario: A1 encoder context preserves input owners and held pads
- **WHEN** a question, picker, text line or learning mode opens over the Pattern screen, or a held Gate pad crosses the end of the setup focus
- **THEN** the active input owner keeps priority, no pattern setting changes behind it, and the Gate release stops its original pad

### Requirement: Pattern transport supplies the shipped tempo knob

The Pattern screen SHALL provide tempo, bars, quantize and strength on its knobs.
Each tempo step SHALL change 1 BPM, or 0.1 BPM while the owner holds fine mode.
The shipped SMC-PAD map SHALL have no tempo knob or step cell outside the Pattern screen.
The keyboard and learned tempo actions SHALL retain their routes.

#### Scenario: Tempo turns act only on the Pattern transport page
- **WHEN** the owner turns the tempo knob on the Pattern screen and on another screen
- **THEN** the turn changes tempo only on the Pattern screen
- **AND** each step uses the same value as the 1 BPM keyboard step
