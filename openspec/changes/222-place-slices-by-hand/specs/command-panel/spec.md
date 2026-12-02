## ADDED Requirements

### Requirement: By hand places each slice at once

In a placement by hand, a pad hit SHALL put the selected slice on that pad at once and play it. All playing pads and command pads 5 to 16 SHALL accept targets. Each hit SHALL be one undo step. A hit on a pad with a sound SHALL replace it without a question, because one Undo restores it. Before the hit, the pad SHALL show its target mark. P4 SHALL be empty. P1 SHALL read `place off` and SHALL end the placement. The slices that are on pads SHALL stay.

#### Scenario: P4 opens the placement by hand
- **WHEN** the owner presses `to pads` and then P4 `by hand` before a pad hit
- **THEN** the header says «by hand» and P1 reads `place off`
- **AND** hits on device pads 13 and 10 put slices 1 and 2 on those pads at once without a layer change

#### Scenario: Each hit is one undo step
- **WHEN** slices 1 and 2 are on pads 13 and 10 by hand and pad 10 held «kick» before
- **THEN** one Undo gives «kick» back to pad 10 and selects slice 2, and a second Undo makes pad 13 empty

#### Scenario: Place off keeps the slices
- **WHEN** slices 1 and 2 are on pads by hand and the owner presses P1 `place off`
- **THEN** the placement ends, both pads keep their slices and the panel shows the Chop page

## MODIFIED Requirements

### Requirement: Placement targets use the playing layer

A one-hit operation is a copy, a swap, a file or a recorded take in hand, or `to pads`. During it, a first-layer pad hit SHALL place the item, and all 16 pads of the bank SHALL be targets. With the panel open, device pads 5 to 16 SHALL also place the item without sound. The panel SHALL then show the action page again. The existing results, questions, connection ownership and held releases SHALL apply. A placement by hand SHALL accept the same targets, and each hit SHALL place one slice.

#### Scenario: All sixteen pads take an item in hand
- **WHEN** the owner takes a file and hits playing-layer device pad 1
- **AND** the owner takes another file and hits playing-layer device pad 16
- **THEN** each pad gets its file with the existing placement result and no layer change

#### Scenario: Command layer pads 5 to 16 take a copy
- **WHEN** the owner presses `copy pad` on the open panel and then device pad 14 without a layer change
- **THEN** pad 14 gets the copy with the existing placement result and no sound
- **AND** the panel shows the Pad page again

#### Scenario: Pads 1 to 4 need the playing layer
- **WHEN** a copy is in hand, the panel is open and the owner presses device pad 1
- **THEN** the copy is cancelled and no pad changes
- **AND** in a separate run, PAD BANK and device pad 1 place the copy on pad 1

#### Scenario: Assign places slices on the playing layer and applies on a hold
- **WHEN** the owner opens a keyboard placement by hand
- **AND** hits playing-layer device pads 1 and 16
- **THEN** the next two slices are on those pads at once, and the panel shows no apply cell
- **AND** pad 1 on the open panel reads `place off` and ends the placement

#### Scenario: LEFT and RIGHT change the Assign bank
- **WHEN** the owner presses `to pads` and then RIGHT
- **THEN** the next bank shows and a pad hit places the slices from that bank

#### Scenario: Target pads keep their connection and release
- **WHEN** another SMC-PAD sends a panel cancel or a held first-layer pad releases during target choice
- **THEN** the item stays in hand and the original held pad releases
- **AND** a later pad hit places the item as before

## REMOVED Requirements

### Requirement: By hand keeps a plan until apply
**Reason**: The owner wants each slice on its pad at once and wants to hear it, without a separate apply (council of 2026-12-02).
**Migration**: "By hand places each slice at once". Undo takes back one hit.
