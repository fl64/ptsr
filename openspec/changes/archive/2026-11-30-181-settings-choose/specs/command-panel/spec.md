## ADDED Requirements

### Requirement: Settings Choose shows its availability

The Settings action panel and Controller Help SHALL dim P5 Choose on Audio and Input. On these tabs, a press of Choose SHALL explain why there is no choice without changing the tab, row or value. The Choose actions on MIDI and Paths SHALL stay the same.

#### Scenario: Settings Choose is dim on Audio and Input
- **WHEN** the owner opens the action panel on Audio and Input and presses P5 on each tab
- **THEN** Choose is dim in the action panel and in Controller Help
- **AND** each press shows why there is no choice and leaves the tab, row and value unchanged
- **AND** P5 still opens the selected folder picker on Paths
