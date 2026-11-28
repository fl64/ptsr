## Decisions

- The owner approved one PR for 175–179 (2026-11-27, extended to 179 on 2026-11-28). The owner checks batches later (2026-11-28).
- One rule on every screen: knob 1 selects, knobs 2–7 change values in screen order, knob 8 is master. Chop, Chop Assign, Files, FX, Settings and the pickers already follow it and stay unchanged. The Pattern screen roles belong to changes 175 and 177.
- Pads without pad edit use the pad edit value knobs. Reason: J and L already change the selected pad values without pad edit, so the knobs follow the keyboard.
- Knob 1 on Pads and in pad edit moves the selection through the 16 pads of the open bank in pad order. It stops at the first and last pad. It plays no sound, as Alt+Left and Alt+Right.
- Pad edit values use knobs 7, 5, 3 and 6. The fourth value (hold on ENV, curve on SOUND) moves from knob 1 to knob 6 because knob 1 now selects.
- Missing shipped roles in a saved map: the program cannot tell an owner removal from a role that a later change added. Both leave the key out of the map. So the program does not add roles by itself. The layout review lists them and the owner accepts or keeps each one. The review now knows the FX return knob (CC 34) of change 111. On connection, a notice names the review when it has changes.
- While Help shows, a knob turn changes nothing behind Help. Knob 1 selects a recipe (change 178) and knob 8 changes master volume.
- A knob without a role shows `-`. The pattern setup strip loses its `swing` label.
- Bank 2 knobs 1–7 keep no role (change 126).

## Open questions

- Should knob 1 cross into the next bank after pad 16? Default: no, it stops at the last pad. LEFT and RIGHT turn banks.
