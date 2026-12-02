## ADDED Requirements

### Requirement: Every screen has one title row

Each screen badge SHALL be 14 cells wide. A 10-cell state slot SHALL follow it on every screen, blank when idle. The badges SHALL follow the slot. PATTERN SHALL use the same title. Its status text SHALL follow the badges in muted color. Its mode badge SHALL use the pad-mode badge style, without brackets.

#### Scenario: The transport stands in one column
- **WHEN** the owner opens PADS, CHOP, FILES, FX, SETTINGS and PATTERN at 80×26 with the transport stopped
- **THEN** the transport badge «■» stands in the same column on each screen

#### Scenario: PATTERN uses the common title
- **WHEN** the owner opens PATTERN in step edit
- **THEN** the title starts with the inverse badge «F5 PATTERN» and the mode badge has no brackets

### Requirement: An item in hand shows its hint on every screen

A pad copy, a pad swap or a file can be in hand. Then every screen SHALL show the IN HAND help group with the put back control.

#### Scenario: An item in hand shows its hint on every screen
- **WHEN** a pad copy is in hand and the owner opens CHOP, FX and SETTINGS
- **THEN** each screen shows the IN HAND group and «put back»

### Requirement: One selection mark

A selected row of a list or an edit frame SHALL start with `▸` in cyan bold. Other rows SHALL start with a space. This SHALL apply to FILES, the project and folder lists, SETTINGS, the CHOP slice edit, FX and the pad panel.

#### Scenario: A selected row starts with the mark
- **WHEN** the owner selects a row on FILES, SETTINGS, the CHOP slice edit, FX and the pad panel
- **THEN** the selected row starts with «▸» on each of them

### Requirement: Edit frames name EDIT and their pages

The title of each edit frame SHALL start with `EDIT ·` and name its pages, with the open page lit. This SHALL apply to the pad edit, the CHOP slice edit, FX and SETTINGS. A frame that is too narrow for `EDIT ·` and all pages SHALL drop `EDIT ·` first. Then the screen title badge SHALL show EDIT.

#### Scenario: Edit frames name EDIT and their pages
- **WHEN** the owner opens the pad edit, the CHOP slice edit, FX and SETTINGS at 120×40
- **THEN** the CHOP slice edit, FX and SETTINGS frame titles start with «EDIT ·» and their open page is lit
- **AND** the pad edit frame names its six pages with the open page lit, and the screen title shows «EDIT»

### Requirement: Keys are spelled one way

Hints, help groups, mode lines and frame footers SHALL separate alternative controls with a space, not with `/`. A control and its words SHALL have no colon between them. They SHALL name the controls of the last input device only. Question answer rows SHALL keep their form.

#### Scenario: Keys are spelled one way
- **WHEN** the screen catalogue draws every screen and mode
- **THEN** no hint, help group or frame footer has a control pair joined by `/` or a control followed by a colon

### Requirement: The panel line names the panel page and the knob page

The panel line SHALL start with `PANEL`. It SHALL separate the panel pages with ` · ` and mark the open page with brackets. When a knob page applies, the line SHALL end with `knobs` and the knob page name.

#### Scenario: The panel line names the panel page and the knob page
- **WHEN** the owner opens the Edit page of the panel on PADS with the SOURCE knob page
- **THEN** the panel line says «PANEL», «Screens · Pad · [Edit]» and «knobs SOURCE»
