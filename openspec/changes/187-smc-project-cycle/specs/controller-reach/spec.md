## ADDED Requirements

### Requirement: The first project has a complete controller route

With a ready SMC-PAD and an empty projects root, the owner SHALL be able to create a dated project and load a sound. The controller SHALL be able to cut and place a slice, edit a pad and FX, record A1, save, and exit. On the next start, the owner SHALL be able to open the saved project with the second pad layer when Hold panel is off.

#### Scenario: The first project survives a controller-only cycle
- **WHEN** the owner creates the dated project and loads a file from the controller
- **AND** the owner assigns a slice, edits a pad and FX, and records A1
- **THEN** Save and Exit keep the project on disk
- **AND** a fresh run opens it through the SMC-PAD with the saved values, slice and A1 hits
