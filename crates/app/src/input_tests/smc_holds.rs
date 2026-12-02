//! Change 219: the PLAY and RECORD holds of the shipped SMC-PAD profile, with recorded raw MIDI.

use super::*;
use std::time::Duration;

/// A raw button edge at `at`, as the controller sends it: 127 down, 0 up.
fn edge(drive: &mut Drive, cc: u8, down: bool, at: Instant) {
    drive.midi().recorded_bytes_at(
        SMC,
        &[0xB0, cc, if down { 127 } else { 0 }],
        &drive.project,
        at,
    );
    drive.frame();
}

/// Holds a button for the configured hold time and lets go.
fn hold_button(drive: &mut Drive, cc: u8) {
    let start = Instant::now();
    let time = Duration::from_millis(drive.app.midi_gestures.hold_time_ms.into());
    edge(drive, cc, true, start);
    drive.midi().recorded_tick(start + time);
    drive.frame();
    edge(drive, cc, false, start + time + Duration::from_millis(50));
}

fn tap_button(drive: &mut Drive, cc: u8) {
    let start = Instant::now();
    edge(drive, cc, true, start);
    edge(drive, cc, false, start + Duration::from_millis(40));
}

fn settle(drive: &mut Drive) {
    for _ in 0..8 {
        drive.app.flush_audio();
        drive.render_blocks(1);
        drive.frame();
    }
}

/// Scenario "PLAY hold toggles the metronome through the shipped profile" (controller-reach).
#[test]
fn play_hold_toggles_the_metronome_through_the_shipped_profile() {
    let mut drive = hold_drive();
    assert!(!drive.app.transport_state().metronome);
    hold_button(&mut drive, 27);
    settle(&mut drive);
    let after_hold = drive.app.transport_state();
    assert!(after_hold.metronome, "the hold turns the metronome on");
    assert!(!after_hold.playing, "the hold does not start the transport");
    hold_button(&mut drive, 27);
    settle(&mut drive);
    assert!(
        !drive.app.transport_state().metronome,
        "the next hold turns it off"
    );

    tap_button(&mut drive, 27);
    settle(&mut drive);
    let after_tap = drive.app.transport_state();
    assert!(after_tap.playing, "a tap runs the play action");
    assert!(!after_tap.metronome, "a tap leaves the metronome alone");
}

/// Scenario "RECORD hold records the microphone through the shipped profile" (controller-reach).
#[test]
fn record_hold_records_the_microphone_through_the_shipped_profile() {
    let files = TransitionFiles::new();
    let mut drive = hold_drive();
    drive.app.routed.input = Some("offline microphone".into());
    drive.app.paths.samples = files.0.join("samples");
    let start = Instant::now();
    let time = Duration::from_millis(drive.app.midi_gestures.hold_time_ms.into());
    edge(&mut drive, 29, true, start);
    assert!(
        drive.app.recording.is_none(),
        "a press alone records nothing"
    );
    drive.midi().recorded_tick(start + time);
    drive.frame();
    let (source, _) = drive.app.recording.expect("the hold starts the take");
    assert_eq!(source, audio::SOURCE_MIC);
    edge(
        &mut drive,
        29,
        false,
        start + time + Duration::from_millis(500),
    );
    assert!(drive.app.recording.is_none(), "the release ends the take");
}
