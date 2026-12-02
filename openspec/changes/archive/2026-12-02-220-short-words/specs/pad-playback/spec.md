## MODIFIED Requirements

### Requirement: Source page
Pad edit SHALL have SOURCE after TONE and ENV: source, start and end on knobs 1–3 and value keys.
Source SHALL step through all, slice 1…N, pad.
Moving start/end of an `all` or slice source SHALL first make it a `pad` source with its current bounds.
Status SHALL say it no longer follows cuts and name the undo control, and undo SHALL restore the link.

#### Scenario: Edit only this fragment
- **WHEN** pad 7 plays slice 3 and the owner opens its edit, walks to SOURCE and moves the start right
- **THEN** pad 7 starts later and says `pad`, pads 6 and 8 do not change, and the status says pad E (pad 7) no longer follows the cuts and names `Ctrl+Z`

#### Scenario: Undo links it back
- **WHEN** the owner presses Ctrl+Z after that
- **THEN** pad 7 says `slice 3` again and plays slice 3

#### Scenario: Pick another slice
- **WHEN** a pad plays the whole break and the owner steps its source to `slice 2`
- **THEN** the pad plays slice 2 and follows its cuts
