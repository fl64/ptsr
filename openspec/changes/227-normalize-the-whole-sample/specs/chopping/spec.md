## MODIFIED Requirements

### Requirement: Normalize

Ctrl+G on Chop and `norm` in the slice edit SHALL set one sound gain on every loaded pad that plays a part of the sample. The loudest peak of the sample SHALL sit at -1 dB. When the sample has a Chop region, the region SHALL give the peak. A slice that goes on a pad later SHALL take the gain of the other pads of its sample when they share one gain. The sound gain SHALL be separate from the pad volume and SHALL NOT be limited by the pad volume range. The gain SHALL be at most +30 dB. The status SHALL show the gain and say when the limit stopped it. The file on disk SHALL NOT change.

#### Scenario: Quiet break
- **WHEN** the sample peaks 6 dB below full scale and the owner presses `norm`
- **THEN** each pad of the sample has the sound gain +5 dB and the status shows "+5 dB"
- **AND** the pad volume stays, and the pad plays without clipping

#### Scenario: Very quiet break
- **WHEN** the sample peaks 20 dB below full scale and the owner presses `norm`
- **THEN** the pad sound gain is +19 dB, beyond the +6 dB pad volume limit

#### Scenario: Twice in a row
- **WHEN** the owner presses `norm` a second time
- **THEN** gain is measured again from the sound, so the level does not climb twice

#### Scenario: Chop without a pad
- **WHEN** Chop was opened from Files, no pad plays the selected slice and the owner presses Ctrl+G
- **THEN** the status says there is no pad to normalize

#### Scenario: Normalize keeps the slice levels
- **WHEN** two slices of one sample are on pads, the kick slice peaks at -6 dB and the hi-hat slice at -12 dB
- **AND** the owner presses `norm`
- **THEN** both pads have the sound gain +5 dB, so the hi-hat stays 6 dB quieter than the kick

#### Scenario: A later slice takes the gain
- **WHEN** the pads of a sample share the gain +5 dB and the owner puts one more slice of that sample on an empty pad
- **THEN** the new pad has the sound gain +5 dB
