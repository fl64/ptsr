## MODIFIED Requirements

### Requirement: Panel replaces the pad grid without moving the frame

Outside narrow Pattern, the panel SHALL use the pad-grid area and keep the title, strip, bank row, side column, help and status in place. Target views SHALL show 12 target pads and the control row. Work modes SHALL show four compact bank rows and a PAD BANK caption above the cells. Both layouts SHALL fit at 80x26 and 120x40 with graphics on or off. Questions and text entry SHALL keep priority.

#### Scenario: Panel grid fits both supported sizes
- **WHEN** the panel shows its main and context pages at 80 by 26 and 120 by 40
- **THEN** all 16 cells, page title, fixed bottom row and safety indicators fit inside their existing areas
- **AND** pad-wave images cover no cell and leaving the panel restores the current wave

### Requirement: Panel state and unavailable cells stay visible

The header SHALL show all page names in order, with the current name in square brackets. At 80x26 and 120x40, it SHALL show the active state and available directions. A target header SHALL name the operation and the playing-layer route for pads 1 to 4. A work mode SHALL show its white On cell, grey unavailable cells and specific exit. Disconnect SHALL hide the panel. Reveal SHALL run no cell. Redo SHALL stay dim until available.

#### Scenario: Panel feedback follows the active connection and page
- **WHEN** the player reveals the panel, changes its page and disconnects the SMC-PAD
- **THEN** the header and labels follow the current connection and page, then disappear on disconnect
- **AND** Redo stays dim until available and the first reveal runs no cell

#### Scenario: The header names the view and its neighbors
- **WHEN** the panel shows a work page at either supported terminal size
- **THEN** the header shows the full page list, including pages beyond the immediate neighbors
- **AND** the current name has square brackets and the grid keeps all four action rows and any work-mode pad summary

### Requirement: Panel catalogue includes its states

The offline catalogue SHALL cover normal pages, one-hit targets, manual plans, work modes, questions, grey cells and disconnect at both sizes. Where images meet the panel, it SHALL cover graphics enabled and disabled. Required coverage SHALL fail for a missing entry. Generation SHALL open no audio or MIDI device and change no project.

#### Scenario: Catalogue covers panel pages and safety
- **WHEN** `task screens` generates the catalogue
- **THEN** both sizes include the panel pages, question priority and safety states
- **AND** a missing required entry fails coverage without device access
