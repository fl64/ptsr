## ADDED Requirements

### Requirement: Loop keyboard toggle

Shipped `Alt+L` on Pads SHALL toggle `loop` for the scope with edit open or closed. It SHALL toggle once per press, not on repeat or release. It SHALL work in English and Russian layouts with extended and legacy keyboard input. One undo SHALL restore the scope. Text, questions, pickers, learning and the pattern setup focus SHALL keep their input priority. Owner keymap entries SHALL win. Other screens SHALL keep their `Alt+L` actions.

#### Scenario: Alt+L toggles loop in both layouts
- **WHEN** the owner presses `Alt+L` on Pads with two marked pads in the English layout, then in the Russian layout
- **THEN** each press changes loop once for both pads and one undo restores them

#### Scenario: Alt+L keeps its Chop role
- **WHEN** the owner presses `Alt+L` on Chop
- **THEN** the slice end moves right and no pad changes loop
