## MODIFIED Requirements

### Requirement: Panel state and unavailable cells stay visible

The header SHALL show every available page in navigation order, with the current name in square brackets. It SHALL fit at 80x26 and 120x40. Page changes SHALL update labels before the next cell acts. A first reveal SHALL show no action result. Disconnect SHALL remove the panel mark. Redo SHALL stay dim until available. No cell SHALL show Panic.

#### Scenario: Panel feedback follows the active connection and page
- **WHEN** the player reveals the panel, changes its page and disconnects the SMC-PAD
- **THEN** the header and labels follow the current connection and page, then disappear on disconnect
- **AND** Redo stays dim until available and the first reveal runs no cell

#### Scenario: The header names the view and its neighbors
- **WHEN** the panel shows a work page at either supported terminal size
- **THEN** the header shows the full page list, including pages beyond the immediate neighbors
- **AND** the current name has square brackets and the grid keeps its four pad rows

### Requirement: Panel cells show what they can do

Ordinary actions and the control row SHALL use neutral colors. Screens SHALL keep its magenta accent. A destructive action SHALL use orange. An unavailable action SHALL be grey. An empty cell SHALL have no label. Values and words SHALL identify the current state without color. Read-only cells SHALL show their fixed values in dim.

#### Scenario: Grey, orange and empty cells look different
- **WHEN** the panel shows Pads with an empty selection and Chop with cuts at either supported size
- **THEN** unavailable actions are grey, destructive actions are orange and ordinary actions use neutral colors
- **AND** empty cells have no label
