## MODIFIED Requirements

### Requirement: The closed panel names the edit key

At 80x26 and 120x40, the closed pad panel SHALL show one complete effective Pad Edit binding and the word `edit`. The first text row SHALL keep the pad and bank. When the shortcut does not fit beside them, the panel SHALL use the reserved frame row. The panel SHALL omit the hint while the edit, Help or a question is visible. It SHALL also omit the hint when no key is bound.

#### Scenario: The closed panel names the edit key
- **WHEN** the Pads screen is open with the pad edit closed
- **THEN** the panel shows `Enter: edit` with the default map
- **AND** after Enter the panel has a frame and the entry hint goes

#### Scenario: Pad Edit entry shows a complete effective key
- **WHEN** the owner views Pads with the default key, a long replacement, or no Pad Edit key at both supported sizes
- **THEN** the selected pad and bank stay visible
- **AND** the cue shows the complete current key when one exists and is absent otherwise
- **AND** a visible question hides the cue
