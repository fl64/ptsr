## MODIFIED Requirements

### Requirement: An existing SMC-PAD map can adopt the reviewed layout

New SMC-PAD profiles SHALL use the shipped roles.
An existing map SHALL show old and proposed roles before it changes.
The review SHALL know the roles of change 124, the FX return knob of change 111 and the knob roles of change 221. It SHALL propose a shipped role that the map lacks. A notice on connection SHALL name a review with changes.
Owner bindings, removals and empty knobs SHALL stay unless the owner accepts a role. Cancel or save failure SHALL keep the old map. Other devices and USB presets SHALL keep their state.

#### Scenario: Saved SMC-PAD roles survive the layout review
- **WHEN** the owner reviews a saved map with a personal, removed or ambiguous assignment
- **THEN** the review shows which roles can change
- **AND** the program keeps personal and removed assignments
- **AND** only the approved changes persist after restart

#### Scenario: Canceled or refused layout updates are safe to retry
- **WHEN** the owner cancels the review or the program cannot save the approved map
- **THEN** the old bindings still act and the other device keeps its own bindings
- **AND** a later successful retry applies the approved changes once

#### Scenario: Removed SMC-PAD knob stays unassigned on a saved map
- **WHEN** a saved map omits a knob role that the owner removed
- **THEN** a turn uses no factory fallback for that role
- **AND** the layout review does not restore the removed assignment

#### Scenario: A change 124 map removes the bank 2 pad roles
- **WHEN** the owner reviews a saved map with the change 124 bank 2 roles and applies all changes
- **THEN** bank 2 knob 1 has the same role as bank 1 knob 1 after restart
- **AND** bank 2 knob 2 does the same as bank 1 knob 2 on Pads
- **AND** bank 2 knob 8 still changes master volume

#### Scenario: The layout review offers a missing shipped role
- **WHEN** the owner connects the SMC-PAD with a saved map that has no FX return knob
- **THEN** a notice names the SMC-PAD layout review
- **AND** the review proposes the FX return role for knob 6 on FX

#### Scenario: A new role waits for the owner
- **WHEN** the owner keeps the old map in the review
- **THEN** the FX return knob stays without a role after restart
- **AND** accepting the role makes knob 6 change the FX return
