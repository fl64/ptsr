## ADDED Requirements

### Requirement: Loop keyboard toggle

Shipped `Alt+O` on Pads SHALL toggle `loop` for the scope with edit open or closed. On Chop, `Alt+O` SHALL keep its loop toggle for the preview, so the chord has one role. It SHALL toggle once per press, not on repeat or release. It SHALL work in English and Russian layouts with extended and legacy keyboard input. One undo SHALL restore the scope. Text, questions, pickers, learning and the pattern setup focus SHALL keep their input priority. Owner keymap entries SHALL win.

#### Scenario: Alt+O toggles loop in both layouts
- **WHEN** the owner presses `Alt+O` on Pads with two marked pads in the English layout, then in the Russian layout
- **THEN** each press changes loop once for both pads and one undo restores them

#### Scenario: Alt+O loops on Pads and on Chop
- **WHEN** the owner presses `Alt+O` on Chop
- **THEN** the preview loop toggles and no pad changes loop
