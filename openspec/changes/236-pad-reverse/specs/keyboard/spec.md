## ADDED Requirements

### Requirement: Reverse keyboard toggle

Shipped `Alt+Comma` on Pads SHALL toggle `reverse` for the scope with edit open or closed. Other screens SHALL have no `Alt+Comma` action. It SHALL toggle once per press, not on repeat or release. It SHALL work in English and Russian layouts with extended and legacy keyboard input. One undo SHALL restore the scope. Text, questions, pickers, learning and the pattern setup focus SHALL keep their input priority. Owner keymap entries SHALL win.

#### Scenario: Alt+Comma toggles reverse in both layouts
- **WHEN** the owner presses `Alt+Comma` on Pads with two marked pads in the English layout, then `Alt+Б` in the Russian layout
- **THEN** each press changes reverse once for both pads and one undo restores them

#### Scenario: Alt+Comma does nothing on Chop
- **WHEN** the owner presses `Alt+Comma` on Chop
- **THEN** no pad changes reverse and the chop stays unchanged
