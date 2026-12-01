## MODIFIED Requirements

### Requirement: Help explains current SMC-PAD panel roles

With an SMC-PAD connected, F1 SHALL show the current view and physical cell labels. It SHALL explain the active PAD BANK preference, PLAY, STOP and Panic. It SHALL name grey cells as unavailable, and distinguish target hits from action cells. It SHALL show the current P1 result. Keyboard and X-Session help SHALL keep their routes. SHIFT SHALL have no unmeasured shortcut.

#### Scenario: Help names panel entry and current cells

- **WHEN** the owner opens F1 before and after the panel shows the screens view
- **THEN** F1 explains how PAD BANK shows the panel and lists the visible cells in physical order
- **AND** it names the current Redo state, gives the Panic gesture, and keeps keyboard commands visible

### Requirement: A1 mode help follows the active SMC panel

Pattern mode help SHALL name the active exit. Step Edit SHALL use place off. Erasure SHALL use erase off. Other modes SHALL retain their close or cancel action. The cue SHALL follow the Hold panel preference, panel visibility and verified lamp state. At 80x26 it SHALL use the full status line and leave the pad role visible. Idle help SHALL name E1 navigation.

#### Scenario: A1 tells the owner how to close the current mode
- **WHEN** the owner uses an SMC-PAD in A1 Setup or Step Edit
- **THEN** the close cue follows the hold and panel state
- **AND** at 80x26 it leaves space for the pad action in Step Edit
