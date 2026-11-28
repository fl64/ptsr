## Owner decisions

- The owner accepted 174 on 2026-11-27 and runs 174–178 as one batch, without acceptance between the changes.
- The owner approved one PR for 175–178 on 2026-11-27.
- The owner checks batches later (2026-11-28).
- Outside Step Edit, SMC-PAD knob 1 selects the pad row on the Pattern screen. The owner found the step
  role unclear without Step Edit (2026-11-27). In Step Edit, knob 1 still moves the step.
- `N` on the Pattern screen moves the focus to the setup line. `Alt+N` stays for one release and opens the
  Pattern screen with the focus. Change 176 adds the moved-key notices for all old Alt chords.

## Decisions

- The focus reuses the existing setup state and its four rows: bars, record quantize, strength and clear.
  The existing value, bound and phase rules stay. Only the place of the drawing changes.
- Tempo, view grid and metronome keep their current keys and knobs. They are on the line but have no focus.
  Change 177 sets the final knob pairs. Count-in stays `count-in 1 bar` and only shows.
- `N` is in `[screens.pads]`, because the Pattern screen is a Pads mode inside the program (174 design).
  On Pads without the Pattern screen, `N` opens the Pattern screen with the focus. It changes no pad.
- The SMC-PAD pattern encoder context applies on the whole Pattern screen. The `A1 setup` cell and learned
  `pattern.controls` move the setup focus. The knob strip and mode line name the roles on the Pattern screen.
- No screen draws the setup side panel. Its data model stays, because the setup line uses its rows and restrictions.
- Knob 1 outside Step Edit moves through the shown rows: the pads with visible hits and the selected pad,
  in bank order, across banks. It selects without sound. The knob strip names the role `row` or `step`.

## Open questions

- Does the focus need tempo, view grid and metronome fields? Default: no, they keep their keys until 177.
