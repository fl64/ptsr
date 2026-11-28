## MODIFIED Requirements

### Requirement: Pattern help names the current next step

Count-in help SHALL name cancellation and state that pad hits are not recorded yet. With A1 and no active pass, help SHALL name recording and pass Undo. Recording help SHALL name end, erasure and pass Undo. Erasure help SHALL name silent pad targets and the return to playing. The setup focus SHALL name field selection, value changes and the end of the focus. F1 SHALL include actions omitted from compact help. Existing effective-key, modifier and fixed three-row rules SHALL remain.

#### Scenario: Recording help changes with the accepted phase
- **WHEN** count-in, recording, erasure and the setup focus appear in separate fixtures
- **THEN** help names the working next step and effective keys for that phase
- **AND** the end of the setup focus or erasure returns to the applicable previous help without moving screen rows

#### Scenario: Count-in and idle help name hidden rules
- **WHEN** count-in runs, then the pass ends and A1 stays without an active pass
- **THEN** count-in help says that pad hits are not recorded yet, and idle help names recording and pass Undo with effective keys
- **AND** a `none` binding for pass Undo removes that item without a fallback

### Requirement: Pattern help names its action

The Pads help group for the pattern SHALL say `PATTERN`. The action that moves the setup focus SHALL use the visible text `pattern setup` with its effective binding. On the Pattern screen with the default bindings, it SHALL name `N`. A missing or disabled binding SHALL NOT show a false key. MIDI learn SHALL show `pattern` for the existing pattern screen action without changing its saved action ID or group.

#### Scenario: Pattern keys follow the effective binding
- **WHEN** the owner opens the Pattern screen and F1 with the default, moved, or disabled setup binding
- **THEN** the help group says `PATTERN` and names only the effective key for `pattern setup`
- **AND** MIDI learn shows `pattern` while old saved assignments still work

### Requirement: A1 Setup shows the controls that apply

The Pattern screen SHALL show the setup route when the pattern is absent and Step Edit when the pattern exists with no hits. While the setup focus is on, the footer SHALL show the select, change and close controls, also with Help open. On the Pattern screen and with the setup focus, Full Help SHALL cover the command panel at both sizes. Full Help SHALL show the setup keys first and omit blocked edit actions. When Enter is bound, the selected field SHALL determine its action.

#### Scenario: Absent A1 offers Setup
- **WHEN** the owner opens the Pattern screen before the pattern exists
- **THEN** the screen says how to record and names the setup route
- **AND** if the pattern exists with no hits, Step Edit remains available

#### Scenario: A1 Setup shows only applicable edit actions
- **WHEN** the owner moves the setup focus and reads the footer or F1
- **THEN** the instructions show the setup controls and omit blocked pad editing actions
- **AND** the setup controls appear at the start of Full Help and stay in the footer
- **AND** the command panel leaves Full Help readable when the panel is active
