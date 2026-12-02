## MODIFIED Requirements

### Requirement: Roll is a play toggle

Roll SHALL NOT be a work mode. P7 `roll` on the Pad and Pattern pages SHALL show on or off, and a press SHALL toggle Roll.
P1 SHALL keep `screens`, and the screens view SHALL stay available.
Roll SHALL stay on between Pads and Pattern and keep its rate. Another screen SHALL end Roll with the notice `roll off`.
The owner selected this on 2026-12-01: a roll is recorded on the Pattern screen.
Marking SHALL pause Roll, as "Marking pauses Roll" in pad-performance tells. The other pad modes SHALL wait for Roll off.

#### Scenario: Roll stays on between Pads and Pattern
- **WHEN** Roll is on with rate 1/32 on Pads and the owner opens the screens view and selects Pattern
- **THEN** Roll stays on with rate 1/32 and P7 shows roll on
- **AND** selecting Chop ends Roll with the notice `roll off`

#### Scenario: Pad modes wait for Roll off
- **WHEN** Roll is on and the owner presses `copy pad`, `swap pads`, `place hits` or `erase hits`, or uses their keys
- **THEN** the mode does not start and the notice names P7 as the way out
