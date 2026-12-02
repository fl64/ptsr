## ADDED Requirements

### Requirement: New project with projects in the list

The project picker SHALL show a `new project` cell on panel cell 1 (P13) when projects are in the list. A tap SHALL make and open a project with the date name, as with an empty list. The other picker cells SHALL keep their roles.

#### Scenario: New project with projects in the list
- **WHEN** the projects root has the project `beats` on 2026-12-02 and the owner taps `new project` in the picker
- **THEN** ptsr makes and opens the project `2026-12-02-1`
