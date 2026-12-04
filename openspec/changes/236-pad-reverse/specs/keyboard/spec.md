## ADDED Requirements

### Requirement: Reverse keyboard toggle

Shipped `Alt+J` on Pads SHALL toggle `reverse` for the scope with edit open or closed. It SHALL toggle once per press, not on repeat or release. It SHALL work in English and Russian layouts with extended and legacy keyboard input. One undo SHALL restore the scope. Text, questions, pickers, learning and the pattern setup focus SHALL keep their input priority. Owner keymap entries SHALL win. Other screens SHALL keep their `Alt+J` actions.

#### Scenario: Alt+J toggles reverse in both layouts
- **WHEN** the owner presses `Alt+J` on Pads with two marked pads in the English layout, then in the Russian layout
- **THEN** each press changes reverse once for both pads and one undo restores them

#### Scenario: Alt+J keeps its Chop role
- **WHEN** the owner presses `Alt+J` on Chop
- **THEN** the slice end moves left and no pad changes reverse
