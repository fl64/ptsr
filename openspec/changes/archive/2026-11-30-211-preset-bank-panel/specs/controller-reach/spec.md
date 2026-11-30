## ADDED Requirements

### Requirement: Preset 3 follows the latched pad bank

On verified USB preset 3, the enabled PAD BANK shortcut SHALL show the panel in bank B and return to play in bank A. The first valid report SHALL apply even at startup. A pad note SHALL use its own bank if it arrives before a status reply. An old reply SHALL NOT undo a later hit. Questions, Help and existing releases SHALL keep their input priority. Off SHALL keep the existing reveal route.

#### Scenario: Preset three keeps the panel open until the second tap
- **WHEN** the owner selects bank B, releases PAD BANK and hits a command pad
- **THEN** the panel stays visible and the command runs once
- **AND** the next tap returns to play with the original pad velocity

#### Scenario: Preset three opens on connection in bank B
- **WHEN** the controller connects with bank B active
- **THEN** the panel opens before a pad hit and disconnect closes it

#### Scenario: Preset three routes a hit before the bank reply
- **WHEN** the first hit of a new bank arrives before a bank reply
- **THEN** a command hit runs the selected cell and a playing hit keeps its velocity
- **AND** an earlier bank reply cannot reverse the route of that hit
