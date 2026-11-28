## MODIFIED Requirements

### Requirement: Knobs turn pattern controls while they are open

While the setup focus is on, edit knobs 1, 2 and 3 SHALL turn bars, quantize and strength. Other learned knobs that change a pad, a slice or an effect SHALL change nothing. Master volume, tempo and the learned pattern knobs SHALL keep their roles. MIDI pad notes SHALL still play pads.

#### Scenario: Knobs turn A1 while pattern controls are open
- **WHEN** the setup focus is on and raw MIDI turns edit knobs 1–3 and a learned pad volume knob
- **THEN** bars, quantize and strength change, and the pad volume stays unchanged
- **AND** a MIDI pad note plays its pad
