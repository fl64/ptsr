## MODIFIED Requirements

### Requirement: Help line fits the terminal

Every screen SHALL reserve a fixed 3-row bottom help band. The content above it SHALL keep its position when help changes. Screen groups SHALL come first with the main step, then BANK, REC and screens. Groups SHALL drop whole from the end when space is short. At 80x26 and 120x40, keep one complete effective Help key if its group drops. Full Help SHALL show all groups.

#### Scenario: Narrow terminal
- **WHEN** the terminal supports the kitty protocol, it is 140 columns wide and the Chop screen is open
- **THEN** every group of the screen and BANK are visible, with the P cap for `to pads` among the first items
- **AND** the screens group drops, and full Help shows it

#### Scenario: One row on the pads screen
- **WHEN** the terminal supports the kitty protocol, it is 140 columns wide and the Pads screen is open
- **THEN** the default help has no key with a modifier
- **AND** the columns use as many rows as their longest group needs

#### Scenario: The Help entry survives a dropped group
- **WHEN** normal keyboard help shows at 80x26 or 120x40 and the group for Help does not fit
- **THEN** the footer shows one complete effective Help key
- **AND** a replacement key appears in place of the old key, and no shortcut appears when Help has no key
- **AND** the keyboard cue fits the rows beside the connected SMC-PAD strip
