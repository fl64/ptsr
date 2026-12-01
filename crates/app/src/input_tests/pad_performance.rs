//! Repeat through recorded keys, raw MIDI, real profiles and the audio callback.

use super::*;
use engine::checks::peak;
use engine::performance::Method;

const SMC: &str = "SINCO SMC-PAD-Master 28:1";

fn settle(drive: &mut Drive) {
    for _ in 0..8 {
        drive.app.flush_audio();
        drive.render_blocks(1);
        drive.app.finish_audio_feedback();
        drive.frame();
    }
}

fn prepared() -> Drive {
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    drive.frame();
    for (pad, frames) in [(0, 1200), (1, 2400), (16, 3600)] {
        drive.load_pad(pad, Arc::new(Sample::mono(vec![0.05; frames])), "held drum");
        drive.app.pads.pitch[pad] = 0;
        let snapshot = drive.app.pads.snapshot(pad);
        let commands = drive.app.pads.put_back(pad, &snapshot);
        for command in commands {
            drive.app.send(command);
        }
    }
    settle(&mut drive);
    drive
}

fn start_free(drive: &mut Drive) {
    drive.tap(KeyCode::Char('n'), M::SHIFT);
    assert!(drive.app.performance_active());
    drive.tap(KeyCode::Left, M::NONE);
    drive.tap(KeyCode::Left, M::NONE);
    settle(drive);
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::Free
    );
}

/// Scenarios "Enter adjust and leave the performance", "Saved owner roles survive the performance"
/// and "Repeat knobs restore the owner map": keyboard and raw SMC knobs.
#[test]
fn keyboard_entry_and_raw_knobs_drive_the_real_held_sound() {
    let mut drive = prepared();
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Pads,
        input::midi::Key::Cc(32),
        "pad.pitch",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Pads);
    drive.midi().recorded_fence();
    let saved = drive.app.learned.clone();
    let original = drive.app.pads.snapshot(0);
    start_free(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    assert!(drive.app.performance_snapshot().contains(0));
    assert!(peak(&drive.render_blocks(30).0) > 0.04);
    drive.bytes(SMC, &[0xb0, 32, 65]);
    drive.bytes(SMC, &[0xb0, 33, 63]);
    drive.frame();
    settle(&mut drive);
    let window = drive.app.performance_snapshot().settings.window;
    assert!((window.start - 0.001).abs() < 1e-6);
    assert!((window.end - 0.999).abs() < 1e-6);
    drive.bytes(SMC, &[0xb0, 36, 65]);
    drive.frame();
    settle(&mut drive);
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::Eighth
    );
    drive.tap(KeyCode::Esc, M::NONE);
    settle(&mut drive);
    assert!(!drive.app.performance_active());
    assert_eq!(drive.app.pads.snapshot(0), original);
    assert_eq!(drive.app.learned, saved);
    assert_eq!(peak(&drive.render_blocks(8).0), 0.0);
    let pitch = drive.app.pads.pitch[0];
    drive.bytes(SMC, &[0xb0, 32, 65]);
    drive.frame();
    assert_eq!(drive.app.pads.pitch[0], pitch + 1);
}

/// Scenarios "A bank change preserves held targets" and "Overlays keep the release".
#[test]
fn bank_changes_and_help_preserve_the_original_keyboard_release() {
    let mut drive = prepared();
    start_free(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    drive.app.apply(Action::BankNext);
    drive.tap(KeyCode::F(1), M::NONE);
    assert!(drive.app.help_open);
    drive.key(KeyCode::Char('1'), M::CONTROL, KeyEventKind::Release);
    settle(&mut drive);
    assert!(drive.app.help_open);
    assert_eq!(peak(&drive.render_blocks(8).0), 0.0);
    assert!(!drive.app.performance_snapshot().contains(0));
    assert!(!drive.app.performance_snapshot().contains(16));
}

/// Scenario "A paused interface cannot hold a MIDI performance open".
#[test]
fn direct_midi_releases_without_interface_frames_or_keyboard_interference() {
    let mut drive = prepared();
    start_free(&mut drive);
    drive.bytes(SMC, &[0x99, 48, 127]);
    drive.midi().recorded_fence();
    assert!(peak(&drive.render_blocks(40).0) > 0.04);
    drive.bytes(SMC, &[0x89, 48, 0]);
    drive.midi().recorded_fence();
    assert_eq!(peak(&drive.render_blocks(8).0[512..]), 0.0);
    drive.frame();
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    drive.bytes(SMC, &[0x99, 48, 127]);
    drive.midi().recorded_fence();
    drive.render_blocks(8);
    drive.bytes(SMC, &[0x89, 48, 0]);
    drive.midi().recorded_fence();
    assert!(
        peak(&drive.render_blocks(8).0) > 0.04,
        "keyboard retains its separate hold"
    );
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Release);
    settle(&mut drive);
    assert_eq!(peak(&drive.render_blocks(8).0), 0.0);
}

/// Scenario "Refuse incompatible pattern recording" through the production action.
#[test]
fn pattern_recording_refuses_repeat_without_changing_the_project() {
    let mut drive = prepared();
    start_free(&mut drive);
    let before = drive.app.pads.pattern.clone();
    drive.app.apply(Action::PatternRecord);
    assert!(drive.last_notice().text.contains("Repeat is active"));
    assert!(drive.app.performance_active());
    assert_eq!(drive.app.pads.pattern, before);
    assert!(
        !drive
            .app
            .sent
            .iter()
            .any(|cmd| matches!(cmd, Command::PatternRecordStart { .. }))
    );
}

/// Scenario "The Repeat panel keeps the live gesture visible".
/// The real controller enters and leaves from both applicable pages.
#[test]
fn repeat_cell_and_p1_keep_both_screens_and_the_running_clock() {
    for overview in [false, true] {
        let mut drive = prepared();
        drive.app.pattern_view.overview = overview;
        drive.app.send(Command::TransportPlay);
        settle(&mut drive);
        let view = if overview {
            panel::View::Pattern
        } else {
            panel::View::Pads
        };
        labelled_cell(&mut drive, view, "repeat");
        settle(&mut drive);
        assert!(drive.app.performance_active());
        hold(&mut drive, true);
        let panel = drive.app.panel_snapshot().unwrap();
        assert_eq!(panel.labels[10].as_deref(), Some("repeat"));
        assert_eq!(panel.states[10].as_deref(), Some("on"));
        assert_eq!(panel.labels[12].as_deref(), Some("repeat off"));
        assert!(
            panel
                .pad_rows
                .as_ref()
                .unwrap()
                .caption
                .contains("PAD BANK")
        );
        hold(&mut drive, false);
        drive.tap(KeyCode::F(1), M::NONE);
        assert_eq!(exit_by_hold(&mut drive).as_deref(), Some("close"));
        assert!(drive.app.performance_active());
        assert_eq!(exit_by_hold(&mut drive).as_deref(), Some("repeat off"));
        settle(&mut drive);
        assert!(!drive.app.performance_active());
        assert_eq!(drive.app.pattern_view.overview, overview);
        assert!(drive.app.transport_state().playing);
    }
}

/// Scenario "Repeat hints follow keyboard and controller input".
#[test]
fn repeat_hints_and_values_fit_both_sizes_after_each_input() {
    let mut drive = prepared();
    start_free(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    for controller in [false, true] {
        if controller {
            drive.bytes(SMC, &[0xb0, 32, 65]);
            drive.frame();
            settle(&mut drive);
        } else {
            drive.tap(KeyCode::Char('l'), M::CONTROL);
            settle(&mut drive);
        }
        for (width, height) in [(80, 26), (120, 40)] {
            drive.app.help_overlay.size = (width, height);
            let rows = mode_lines::strip_rows(&mut drive, width, height).join("\n");
            assert!(
                rows.contains("REPEAT") || rows.contains("RPT FREE"),
                "{rows}"
            );
            assert!(rows.contains("[==========]"), "{rows}");
            if width == 120 {
                assert!(rows.contains("100.00%"), "{rows}");
            }
            assert!(rows.contains("held drum"), "{rows}");
            assert!(rows.contains("repeat off"), "{rows}");
            if controller {
                assert!(
                    rows.contains("start") && rows.contains("end") && rows.contains("repeat"),
                    "{rows}"
                );
                assert!(rows.contains("PAD BANK"), "{rows}");
            } else {
                assert!(rows.contains("Ctrl+J") && rows.contains("Alt+J"), "{rows}");
                assert!(rows.contains("←/→"), "{rows}");
            }
        }
    }
}

/// Scenario "Repeat controls retain their source ownership".
#[test]
fn two_raw_sources_keep_their_original_pads_beneath_help_and_a_question() {
    for question in [false, true] {
        let mut drive = prepared();
        start_free(&mut drive);
        drive.bytes(SMC, &[0x99, 48, 127]);
        drive.bytes(PAD_PORT, &[0x90, 37, 127]);
        drive.midi().recorded_fence();
        drive.frame();
        settle(&mut drive);
        assert!(drive.app.performance_snapshot().contains(0));
        assert!(drive.app.performance_snapshot().contains(1));
        drive.app.apply(Action::BankNext);
        if question {
            drive.app.session_dirty = Some(Instant::now());
            drive.tap(KeyCode::Char('q'), M::CONTROL);
            assert!(drive.app.ask.is_some());
        } else {
            drive.tap(KeyCode::F(1), M::NONE);
        }
        drive.bytes(SMC, &[0x89, 48, 0]);
        drive.midi().recorded_fence();
        drive.frame();
        settle(&mut drive);
        assert!(!drive.app.performance_snapshot().contains(0));
        assert!(drive.app.performance_snapshot().contains(1));
        assert!(!drive.app.performance_snapshot().contains(16));
        assert_eq!(drive.app.ask.is_some(), question);
        assert_eq!(drive.app.help_open, !question);
        drive.bytes(PAD_PORT, &[0x80, 37, 0]);
        drive.midi().recorded_fence();
        assert_eq!(peak(&drive.render_blocks(8).0[512..]), 0.0);
    }
}

/// Scenario "Refuse incompatible pattern recording": the reverse entry order.
#[test]
fn an_active_pattern_pass_refuses_repeat_entry() {
    let mut drive = prepared();
    drive.tap(KeyCode::Char('r'), M::CONTROL);
    settle(&mut drive);
    let before = drive.app.pattern_record_state().unwrap();
    assert_ne!(before.phase, engine::capture::Phase::Idle);
    drive.tap(KeyCode::Char('n'), M::SHIFT);
    settle(&mut drive);
    assert!(!drive.app.performance_active());
    assert!(
        drive
            .last_notice()
            .text
            .contains("pattern recording is active")
    );
    assert_eq!(drive.app.pattern_record_state().unwrap().pass, before.pass);
}

/// Scenario "A keyboard without releases ends its gesture": real legacy key events.
#[test]
fn keyboard_fallback_shows_its_limit_and_accepts_the_next_gesture() {
    let mut drive = prepared();
    start_free(&mut drive);
    for _ in 0..2 {
        assert!(!drive.app.keyboard_event(
            &drive.keymap,
            &KeyEvent::new(KeyCode::Char('1'), M::SHIFT),
            false,
            &mut drive.down,
            &mut drive.held,
            &mut drive.mods,
        ));
        settle(&mut drive);
        assert!(drive.app.performance_snapshot().contains(0));
        for (width, height) in [(80, 26), (120, 40)] {
            let rows = mode_lines::strip_rows(&mut drive, width, height).join("\n");
            assert!(rows.contains("KB 1 bar"), "{rows}");
        }
        drive.render_blocks(2000);
        settle(&mut drive);
        assert!(!drive.app.performance_snapshot().contains(0));
        assert_eq!(peak(&drive.render_blocks(8).0), 0.0);
    }
}

/// Scenario "Enter adjust and leave the performance": the documented button counts.
#[test]
fn the_grid_route_uses_two_keyboard_or_four_controller_commands() {
    for controller in [false, true] {
        let mut drive = prepared();
        let mut presses = 0;
        if controller {
            hold(&mut drive, true);
            presses += 1;
            assert_eq!(
                drive.app.panel_snapshot().unwrap().labels[10].as_deref(),
                Some("repeat")
            );
            cell(&mut drive, 58);
            presses += 1;
            hold(&mut drive, false);
        } else {
            drive.tap(KeyCode::Char('n'), M::SHIFT);
            presses += 1;
        }
        settle(&mut drive);
        assert!(drive.app.performance_active());
        assert_eq!(
            drive.app.performance_snapshot().settings.method,
            Method::Sixteenth
        );
        if controller {
            drive.bytes(SMC, &[0x99, 48, 127]);
            drive.bytes(SMC, &[0x99, 49, 127]);
        } else {
            drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
            drive.key(KeyCode::Char('2'), M::SHIFT, KeyEventKind::Press);
        }
        drive.midi().recorded_fence();
        settle(&mut drive);
        let held = drive.app.performance_snapshot();
        assert!(held.contains(0) && held.contains(1));
        if controller {
            hold(&mut drive, true);
            presses += 1;
            assert_eq!(
                drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
                Some("repeat off")
            );
            cell(&mut drive, 52);
            presses += 1;
            hold(&mut drive, false);
        } else {
            drive.tap(KeyCode::Esc, M::NONE);
            presses += 1;
        }
        settle(&mut drive);
        assert!(!drive.app.performance_active());
        assert_eq!(peak(&drive.render_blocks(8).0), 0.0);
        assert_eq!(presses, if controller { 4 } else { 2 });
    }
}
