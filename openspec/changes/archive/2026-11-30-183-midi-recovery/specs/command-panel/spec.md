## MODIFIED Requirements

### Requirement: SMC-PAD second bank opens a command panel

With PAD BANK hold off, Master SHALL map 16 second-bank notes to physical panel cells. An owner binding MAY replace a cell outside a question, except for the fixed P4 recovery entry on an idle work screen. The first bound press SHALL reveal the hidden panel. P1 during A1 count-in SHALL cancel count-in before reveal. Later presses SHALL run one visible cell. Releases SHALL run no cell. A first-bank press SHALL hide the panel and keep its pad action and release. With the shortcut on, the hold SHALL control the panel.

#### Scenario: First second-bank hit only reveals the panel
- **WHEN** the owner starts transport and sends a second-bank press and release of a non-recovery cell while the panel is hidden
- **THEN** the panel appears in the pad-grid area and no cell action runs
- **AND** transport and sounding voices continue without a new hit or stop

#### Scenario: Two second-bank presses keep input order
- **WHEN** two second-bank presses reach the MIDI dispatcher before one UI redraw
- **THEN** the first reveals the panel without action and the second runs its visible cell once
- **AND** either release runs no cell

#### Scenario: First-bank hit leaves the panel and keeps its Gate
- **WHEN** the panel is visible and the owner presses a first-bank Gate pad, then releases it after a bank or screen change
- **THEN** the press hides the panel and sounds once at its normal physical position
- **AND** the original release ends that Gate once without releasing another pad

#### Scenario: P1 cancels count-in before panel reveal
- **WHEN** command P1 reaches the A1 overview during count-in with a hidden panel and the PAD BANK hold is off or unavailable
- **THEN** the first press cancels count-in, the overview stays open and the panel stays hidden
- **AND** a P1 press in the playing layer still plays its pad

### Requirement: Visible questions answer with pads 1 and 4

Device P1 cancels and P4 confirms a visible question, except for normal MIDI binding edits. Those edits SHALL accept only keyboard confirmation. SMC-PAD recovery SHALL accept answers only from its Master or the keyboard. Pad answers SHALL work from either layer without a hold and with owner bindings. A release, another pad, PLAY or STOP SHALL NOT answer. Other pads SHALL stay silent. PLAY and STOP MAY keep their transport roles. Keyboard answers SHALL keep their rules.

#### Scenario: Pad 1 and pad 4 answer a visible question on the first hit
- **WHEN** a question accepts controller confirmation and the owner presses pad 1 or 4 from a hidden panel in separate runs
- **THEN** pad 1 cancels and pad 4 confirms through the normal question action
- **AND** neither press first reveals the panel or acts as an ordinary cell

#### Scenario: A question takes pads 1 and 4 without a hold
- **WHEN** a question that accepts controller confirmation is visible, the hold shortcut is on and PAD BANK is not held
- **THEN** device pads 1 and 4 from either note bank answer the question
- **AND** a hit on another pad stays silent and the question stays

#### Scenario: A panel action followed by pad 4 confirms only the question
- **WHEN** a destructive panel cell opens a question that accepts controller confirmation and device pad 4 arrives before the next redraw
- **THEN** pad 4 confirms only that visible question once
- **AND** no earlier cell action repeats and no second target changes

#### Scenario: PLAY and STOP do not answer a pad 1 and pad 4 question
- **WHEN** a question is visible and PLAY or STOP sends a tap
- **THEN** the context playback action runs where available
- **AND** the question and its target stay unchanged

#### Scenario: A held pad 4 release does not answer
- **WHEN** the owner holds device pad 4 as a Gate pad, a question opens and the owner releases the pad
- **THEN** the Gate sound ends once and the question stays open
