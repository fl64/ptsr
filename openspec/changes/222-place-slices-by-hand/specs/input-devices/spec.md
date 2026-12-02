## MODIFIED Requirements

### Requirement: Chop MIDI and keyboard assignment parity

In assignment, controller and keyboard pad hits SHALL do the same. By hand, a hit SHALL put the selected slice on the hit target at once and preview it. All in order, a hit SHALL plan from the hit target, and an overwrite SHALL ask first.
Questions and screen learn SHALL keep pads silent and prevent plan changes as for keys.

#### Scenario: Chop parity in by-hand assignment
- **WHEN** a placement by hand is open and the owner hits the same targets in two banks from
  the keyboard and controller in separate runs
- **THEN** the pads and selected slices match after each hit, each placed slice is
  previewed once, and each hit puts its slice on its pad

#### Scenario: Chop parity while a question is open
- **WHEN** an overwrite question is open on Chop and keyboard or controller pads are hit
- **THEN** no pad or preview sounds, the plan stays unchanged and the question stays open

#### Scenario: Chop parity while learning
- **WHEN** screen learn is open on Chop and keyboard or controller pads are hit
- **THEN** no pad or preview sounds and no assign plan changes
