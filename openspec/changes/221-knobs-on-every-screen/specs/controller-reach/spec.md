## ADDED Requirements

### Requirement: The second knob bank repeats the first

On each screen and in each mode, SMC-PAD bank 2 knobs 1 to 7 SHALL do the same as bank 1 knobs 1 to 7. Bank 2 knob 8 SHALL keep the master volume. The knob strip SHALL show the same names for both banks.

#### Scenario: A knob does the same with the panel open
- **WHEN** the owner turns knob 1 with the PAD BANK lamp off and then on
- **AND** does this on Pads, Chop, Pattern, FX, Settings and Files
- **THEN** both turns do the same on each screen, and the strip shows the same name

#### Scenario: Knob 1 selects the slice in hand with the panel open
- **WHEN** a placement by hand is on, the panel is open and the owner turns bank 2 knob 1
- **THEN** the selection moves to the next slice and it plays, as with bank 1 knob 1

### Requirement: Every bound knob changes a visible item

On each screen and in each mode, each knob with a role SHALL change an item that the screen shows. The strip name SHALL name that item. A turn SHALL change the value or the selection that the screen shows. A knob SHALL have no role only when the screen has no other item for a knob.

#### Scenario: Every bound knob changes a visible item
- **WHEN** the owner turns each knob with a role on each screen and mode at 80x26 and 120x40
- **THEN** the strip names an item that the screen shows, and the shown value or selection changes

### Requirement: FX knobs follow the screen rows

On FX, knobs 7, 5, 3 and 6 SHALL change rows 1 to 4 of the selected slot from top to bottom. This is the same order as in pad edit. Knob 2 SHALL select the slot. Knob 1 SHALL keep its role.

#### Scenario: FX knobs follow the screen rows
- **WHEN** the owner turns knobs 7, 5, 3 and 6 on FX and then turns knob 2
- **THEN** the knobs change rows 1 to 4 from top to bottom, and knob 2 selects the other slot

### Requirement: Settings knob 3 selects the tab

On Settings, knob 3 SHALL select the next or the previous tab, as LEFT and RIGHT do.

#### Scenario: Settings knob 3 selects the tab
- **WHEN** the owner turns knob 3 on Settings
- **THEN** the next tab opens, and the strip names `tab`

## MODIFIED Requirements

### Requirement: Pad edit knobs follow the screen rows

Outside Roll mode, the following knob roles SHALL apply.
On Pads and in pad edit, bank 1 knob 1 SHALL select the next or previous pad of the open bank without sound. It SHALL stop at the first and the last pad.
A pad edit page SHALL have at most four values. On Pads and in pad edit, bank 1 knobs 7, 5, 3 and 6 SHALL change the first to fourth value of the current page.
Knob 2 SHALL select the edit page that the page line names. Knob 4 SHALL select the bank that the bank row shows. A knob without a value on the current page SHALL have no role. LEFT and RIGHT SHALL select the page in pad edit.

#### Scenario: Pad knobs act only in pad edit
- **WHEN** the owner turns bank 1 knobs 7, 5, 3 and 6 on Pads without pad edit
- **THEN** the knobs change the values of the current page of the selected pad
- **AND** knob 2 selects the next page and knob 4 selects the next bank

#### Scenario: Pad edit knobs follow the screen rows
- **WHEN** the owner opens pad edit, selects each page with LEFT or RIGHT and turns knobs 7, 5, 3 and 6
- **THEN** the knobs change the page values in screen order from top to bottom
- **AND** a knob without a value on the page changes nothing

#### Scenario: Knob 1 selects a pad without sound
- **WHEN** the owner turns bank 1 knob 1 on Pads and in pad edit
- **THEN** the next or previous pad of the open bank becomes the selected pad and no pad plays
- **AND** the selection stops at pad 1 and pad 16

### Requirement: SMC-PAD knob pairs share a physical row

The device layout SHALL mark its symmetric knob pairs.
Each pair SHALL use adjacent knobs in one physical row.
The lower, earlier or first role SHALL be on the left.
Pad edit values and FX rows SHALL follow the screen column, not pairs.

#### Scenario: Layout rejects a split or reversed knob pair
- **WHEN** a shipped pair moves apart or reverses its roles
- **THEN** the layout check reports the pair and its positions

## REMOVED Requirements

### Requirement: Bank 2 has only the master role
**Reason**: The owner decided on 2026-12-02 that bank 2 knobs 1 to 7 repeat bank 1. Then the PAD BANK lamp does not change what a knob does. This reverses the decision of change 126.
**Migration**: The requirement "The second knob bank repeats the first" replaces it. A saved map gets the bank 2 roles through the SMC-PAD layout review in F12 MIDI.
