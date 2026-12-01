## ADDED Requirements

### Requirement: Auto cut selects the method and knob 7 sets the amount

`auto cut` SHALL be the only Chop cell for program cuts. Its state SHALL be `off`, `hand cuts`, or the method (`by hits` or `equal`) and the slice count. With program cuts, a press SHALL select the other method and cut with its last amount. Otherwise a press SHALL cut with the current method, after the existing question for hand cuts. SMC-PAD knob 7 SHALL change the amount of the current method in the two directions. H, Shift+H and Y SHALL keep their actions and set the method.

#### Scenario: Auto cut switches the method
- **WHEN** the chop is cut by hits into 9 slices and the owner presses `auto cut`
- **THEN** the chop is cut into equal parts and the cell reads «equal» with the new count
- **AND** one more press cuts by hits again with the threshold used before

#### Scenario: Knob 7 changes the number of equal parts
- **WHEN** the chop is cut into 8 equal parts and the owner turns knob 7 one step up and then two steps down
- **THEN** the chop has 16 parts and then 4 parts, and the cell follows

#### Scenario: Knob 7 keeps the hit threshold in by hits
- **WHEN** the chop is cut by hits and the owner turns knob 7 one step down
- **THEN** the chop is cut by hits at the next higher threshold with fewer slices, as Shift+H does

#### Scenario: Auto cut shows hand cuts
- **WHEN** the owner adds a cut with `cut here` to a chop cut by hits
- **THEN** the cell reads «hand cuts»
- **AND** a press asks before it replaces the cuts

#### Scenario: An amount event waits behind Help or a question
- **WHEN** an amount event is in the MIDI queue and Help, a question or a placement plan opens before it acts
- **THEN** the event changes neither the cuts nor the amount
- **AND** the open view stays unchanged

## REMOVED Requirements

### Requirement: Fewer hits acts on Chop

**Reason**: Knob 7 and Undo give the step back. The cell repeated them.

**Migration**: Turn knob 7 down or press P2 undo on the SMC-PAD. Shift+H stays on the keyboard and keeps its −6 dB limit.
