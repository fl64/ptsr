## Why

The SMC-PAD can reach Settings and finish a take. Some hints name a key, an inactive knob or the wrong next STOP action.

## What Changes

- Show only the available value controls on Audio and MIDI settings.
- Show the next STOP action for output recording. Keep the current Panic gesture.
- Correct the documented Pattern knob numbers. Keep the current bindings.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- screen-help: show available settings controls and the current STOP action.

## Owner Test

1. From Settings, select Audio. Select Click level and turn E2. Select a device row with JACK unavailable. E2 has no role in that row.
2. Switch to MIDI and select knob response or hold time. Turn E2. Read the controller hint. Press a key and read the keyboard hint.
3. Start output recording with a preview and A1 running. Press STOP without the panel. See the preview, pause and save cues in order.
4. Open the panel during a new take. Press STOP once. See how to save with Panic or cancel it. Press STOP again to save and stop all sound.
5. Repeat at 80×26 and 120×40. On the keyboard, Ctrl+T still ends an output take.

## Renders

No new WAV is necessary. Control routes and sound stay unchanged.
