//! Roll through recorded keys, raw MIDI, real profiles and the audio callback.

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

fn start_roll(drive: &mut Drive) {
    drive.tap(KeyCode::Char('n'), M::SHIFT);
    assert!(drive.app.performance_active());
    settle(drive);
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::Sixteenth
    );
}

/// The last roll hit plays out as an ordinary hit. After it no sound remains.
fn assert_silent_after_the_last_hit(drive: &mut Drive) {
    assert_eq!(peak(&drive.render_blocks(48).0[4096..]), 0.0);
}

/// Scenarios "Enter adjust and leave the roll", "Saved owner roles survive the roll"
/// and "Roll knob restores the owner map": keyboard and raw SMC knobs.
#[test]
fn keyboard_entry_and_raw_knobs_drive_the_real_roll() {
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
    start_roll(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    assert!(drive.app.performance_snapshot().contains(0));
    assert!(peak(&drive.render_blocks(30).0) > 0.04);
    for (key, method) in [
        (KeyCode::Left, Method::Eighth),
        (KeyCode::Left, Method::Eighth),
        (KeyCode::Right, Method::Sixteenth),
    ] {
        drive.tap(key, M::NONE);
        settle(&mut drive);
        assert_eq!(drive.app.performance_snapshot().settings.method, method);
    }
    for method in [
        Method::SixteenthTriplet,
        Method::ThirtySecond,
        Method::ThirtySecondTriplet,
        Method::ThirtySecondTriplet,
    ] {
        drive.bytes(SMC, &[0xb0, 36, 65]);
        drive.frame();
        settle(&mut drive);
        assert_eq!(drive.app.performance_snapshot().settings.method, method);
    }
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
    start_roll(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    drive.app.apply(Action::BankNext);
    drive.tap(KeyCode::F(1), M::NONE);
    assert!(drive.app.help_open);
    drive.key(KeyCode::Char('1'), M::CONTROL, KeyEventKind::Release);
    settle(&mut drive);
    assert!(drive.app.help_open);
    assert_silent_after_the_last_hit(&mut drive);
    assert!(!drive.app.pads.held[0], "the released pad goes dark");
    assert!(!drive.app.performance_snapshot().contains(0));
    assert!(!drive.app.performance_snapshot().contains(16));
}

/// Scenario "A paused interface cannot hold a MIDI roll open".
#[test]
fn direct_midi_releases_without_interface_frames_or_keyboard_interference() {
    let mut drive = prepared();
    start_roll(&mut drive);
    drive.bytes(SMC, &[0x99, 48, 127]);
    drive.midi().recorded_fence();
    assert!(peak(&drive.render_blocks(40).0) > 0.04);
    drive.bytes(SMC, &[0x89, 48, 0]);
    drive.midi().recorded_fence();
    assert_silent_after_the_last_hit(&mut drive);
    drive.frame();
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    drive.bytes(SMC, &[0x99, 48, 127]);
    drive.midi().recorded_fence();
    drive.render_blocks(8);
    drive.bytes(SMC, &[0x89, 48, 0]);
    drive.midi().recorded_fence();
    assert!(
        peak(&drive.render_blocks(60).0) > 0.04,
        "keyboard retains its separate hold"
    );
    assert!(drive.app.performance_snapshot().contains(0));
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Release);
    settle(&mut drive);
    assert_silent_after_the_last_hit(&mut drive);
}

/// Scenario "Record a roll into A1": Roll first, then the pattern pass, through the
/// production keys and the audio capture.
#[test]
fn a_pattern_pass_records_the_roll_as_ordinary_hits() {
    use super::patterns::app_capture_frames;
    let mut drive = prepared();
    start_roll(&mut drive);
    drive.tap(KeyCode::Char('r'), M::CONTROL);
    app_capture_frames(&mut drive, 96_000);
    settle(&mut drive);
    assert!(drive.app.performance_active(), "Roll stays on");
    assert_eq!(
        drive.app.pattern_record_state().unwrap().phase,
        engine::capture::Phase::Recording
    );
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    app_capture_frames(&mut drive, 18_000);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Release);
    settle(&mut drive);
    app_capture_frames(&mut drive, 1024);
    drive.tap(KeyCode::Char('r'), M::CONTROL);
    for _ in 0..4 {
        app_capture_frames(&mut drive, 128);
        settle(&mut drive);
    }
    let hits = &drive.app.pads.pattern.as_ref().unwrap().hits;
    assert!(hits.len() >= 3, "{hits:?}");
    assert!(hits.iter().all(|hit| hit[1] == 0), "{hits:?}");
    let ticks: Vec<_> = hits.iter().map(|hit| hit[0]).collect();
    for pair in ticks.windows(2) {
        assert_eq!(pair[1] - pair[0], 240, "1/16 apart: {ticks:?}");
    }
}

/// Scenario "Record a roll into A1": a running pattern pass accepts Roll entry.
#[test]
fn an_active_pattern_pass_accepts_roll_entry() {
    let mut drive = prepared();
    drive.tap(KeyCode::Char('r'), M::CONTROL);
    settle(&mut drive);
    let before = drive.app.pattern_record_state().unwrap();
    assert_ne!(before.phase, engine::capture::Phase::Idle);
    drive.tap(KeyCode::Char('n'), M::SHIFT);
    settle(&mut drive);
    assert!(drive.app.performance_active());
    assert_eq!(drive.app.pattern_record_state().unwrap().pass, before.pass);
}

/// Scenario "A released pad goes dark": keyboard and raw MIDI holds of three pads.
#[test]
fn released_roll_pads_go_dark() {
    for controller in [false, true] {
        let mut drive = prepared();
        start_roll(&mut drive);
        let keys = ['1', '2', '3'];
        for (index, key) in keys.into_iter().enumerate() {
            if controller {
                drive.bytes(SMC, &[0x99, 48 + index as u8, 127]);
            } else {
                drive.key(KeyCode::Char(key), M::SHIFT, KeyEventKind::Press);
            }
        }
        drive.midi().recorded_fence();
        drive.frame();
        settle(&mut drive);
        for (pad, held) in drive.app.pads.held[..3].iter().enumerate() {
            assert!(held, "pad {pad} lights while held");
        }
        let app = &mut drive.app;
        let view = pads_view(&mut app.pads, None, None, Vec::new(), None, app.rate);
        let view = app.mark_pads(view);
        for pad in &view.pads[..3] {
            assert!(
                pad.flash && !pad.marked,
                "white hit flash, not the marked fill"
            );
        }
        for (index, key) in keys.into_iter().enumerate() {
            if controller {
                drive.bytes(SMC, &[0x89, 48 + index as u8, 0]);
            } else {
                drive.key(KeyCode::Char(key), M::SHIFT, KeyEventKind::Release);
            }
        }
        drive.midi().recorded_fence();
        drive.frame();
        settle(&mut drive);
        drive.app.pads.hit_at.fill(None);
        assert!(
            drive.app.pads.held.iter().all(|held| !held),
            "controller {controller}"
        );
        let app = &mut drive.app;
        let view = pads_view(&mut app.pads, None, None, Vec::new(), None, app.rate);
        let view = app.mark_pads(view);
        assert!(view.pads.iter().all(|pad| !pad.flash && !pad.marked));
        assert!(view.feedback.outline, "every pad frame is yellow in Roll");
    }
}

/// Scenario "The Roll panel keeps the live gesture visible".
/// The real controller enters and leaves from both applicable pages. Help over Roll closes
/// on P1, and P7 then ends Roll.
#[test]
fn roll_cell_toggles_and_p1_keeps_the_screens_view() {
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
        labelled_cell(&mut drive, view, "roll");
        settle(&mut drive);
        assert!(drive.app.performance_active());
        hold(&mut drive, true);
        let panel = drive.app.panel_snapshot().unwrap();
        assert_eq!(panel.labels[10].as_deref(), Some("roll"));
        assert_eq!(panel.states[10].as_deref(), Some("on"));
        assert_eq!(panel.labels[12].as_deref(), Some("screens"));
        assert!(panel.pad_rows.is_none(), "Roll keeps the framed cells");
        let rows = mode_lines::strip_rows(&mut drive, 120, 40).join("\n");
        assert!(rows.contains("ROLL 1/16"), "{rows}");
        assert!(rows.contains("7 roll off"), "{rows}");
        hold(&mut drive, false);
        drive.tap(KeyCode::F(1), M::NONE);
        assert_eq!(exit_by_hold(&mut drive).as_deref(), Some("close"));
        assert!(!drive.app.help_open);
        assert!(drive.app.performance_active());
        labelled_cell(&mut drive, view, "roll");
        settle(&mut drive);
        assert!(!drive.app.performance_active());
        assert_eq!(drive.app.pattern_view.overview, overview);
        assert!(drive.app.transport_state().playing);
    }
}

/// Scenario "Roll stays on between Pads and Pattern".
#[test]
fn roll_stays_on_between_pads_and_pattern() {
    let mut drive = prepared();
    labelled_cell(&mut drive, panel::View::Pads, "roll");
    settle(&mut drive);
    for _ in 0..2 {
        turn(&mut drive, 36, 65);
        settle(&mut drive);
    }
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::ThirtySecond
    );
    screens_cell(&mut drive, "pattern");
    settle(&mut drive);
    assert!(drive.app.pattern_view.overview);
    assert!(drive.app.performance_active());
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::ThirtySecond
    );
    hold(&mut drive, true);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().states[10].as_deref(),
        Some("on")
    );
    hold(&mut drive, false);
    screens_cell(&mut drive, "chop");
    settle(&mut drive);
    assert!(!drive.app.performance_active());
    assert!(drive.last_notice().text.contains("roll off"));
}

/// Scenarios "Pad modes wait for Roll off" and "Copy still refuses during Roll" (pad-performance):
/// panel cells and their keys.
#[test]
fn pad_modes_wait_for_roll_off() {
    let mut drive = prepared();
    start_roll(&mut drive);
    for label in ["copy pad", "swap pads"] {
        labelled_cell(&mut drive, panel::View::Pads, label);
        assert!(drive.last_notice().text.contains("P7"), "{label}");
    }
    drive.tap(KeyCode::Char('c'), M::CONTROL);
    // after a key the notice names the key (220)
    assert!(drive.last_notice().text.contains("Esc"));
    assert!(drive.app.copy_in_hand.is_none() && drive.app.pad_in_hand.is_none());
    screens_cell(&mut drive, "pattern");
    settle(&mut drive);
    assert!(drive.app.performance_active());
    for label in ["place hits", "erase hits"] {
        labelled_cell(&mut drive, panel::View::Pattern, label);
        assert!(drive.last_notice().text.contains("P7"), "{label}");
    }
    assert!(!drive.app.pattern_view.edit && !drive.app.erase_pads);
    assert!(drive.app.performance_active());
}

/// Scenario "Roll hints follow keyboard and controller input".
#[test]
fn roll_hints_and_values_fit_both_sizes_after_each_input() {
    let mut drive = prepared();
    start_roll(&mut drive);
    drive.key(KeyCode::Char('1'), M::SHIFT, KeyEventKind::Press);
    settle(&mut drive);
    for controller in [false, true] {
        if controller {
            drive.bytes(SMC, &[0xb0, 36, 65]);
            drive.frame();
        } else {
            drive.tap(KeyCode::Right, M::NONE);
        }
        settle(&mut drive);
        let rate = drive.app.performance_snapshot().settings.method.label();
        for (width, height) in [(80, 26), (120, 40)] {
            drive.app.help_overlay.size = (width, height);
            let rows = mode_lines::strip_rows(&mut drive, width, height).join("\n");
            assert!(rows.contains(&format!("ROLL {rate}")), "{rows}");
            assert!(!rows.contains("00%"), "no window numbers: {rows}");
            assert!(rows.contains("held drum"), "{rows}");
            assert!(rows.contains("roll off"), "{rows}");
            if controller {
                assert!(rows.contains("rate"), "{rows}");
                assert!(rows.contains("PAD BANK"), "{rows}");
            } else {
                assert!(rows.contains("←/→"), "{rows}");
            }
        }
    }
}

/// Scenario "Roll controls retain their source ownership".
#[test]
fn two_raw_sources_keep_their_original_pads_beneath_help_and_a_question() {
    for question in [false, true] {
        let mut drive = prepared();
        start_roll(&mut drive);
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
        assert_silent_after_the_last_hit(&mut drive);
    }
}

/// Scenario "A keyboard without releases ends its gesture": real legacy key events.
#[test]
fn keyboard_fallback_shows_its_limit_and_accepts_the_next_gesture() {
    let mut drive = prepared();
    start_roll(&mut drive);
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
        assert!(
            !drive.app.pads.held[0],
            "no release could turn this light off"
        );
        for (width, height) in [(80, 26), (120, 40)] {
            let rows = mode_lines::strip_rows(&mut drive, width, height).join("\n");
            assert!(rows.contains("KB 1 bar"), "{rows}");
        }
        drive.render_blocks(2000);
        settle(&mut drive);
        assert!(!drive.app.performance_snapshot().contains(0));
        assert_silent_after_the_last_hit(&mut drive);
    }
}

/// Scenario "Enter adjust and leave the roll": the documented button counts.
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
                Some("roll")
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
            let panel = drive.app.panel_snapshot().unwrap();
            assert_eq!(panel.labels[12].as_deref(), Some("screens"));
            assert_eq!(panel.labels[10].as_deref(), Some("roll"));
            cell(&mut drive, 58);
            presses += 1;
            hold(&mut drive, false);
        } else {
            drive.tap(KeyCode::Esc, M::NONE);
            presses += 1;
        }
        settle(&mut drive);
        assert!(!drive.app.performance_active());
        assert_silent_after_the_last_hit(&mut drive);
        assert_eq!(presses, if controller { 4 } else { 2 });
    }
}

/// Scenario "Page knobs keep their roles in Roll" (pad-performance).
#[test]
fn page_knobs_keep_their_roles_in_roll() {
    let mut drive = prepared();
    drive.app.pads.param = pads::Param::Attack; // the ENV page
    start_roll(&mut drive);
    let pad = drive.app.pads.selected_abs();
    let decay = drive.app.pads.decay_ms[pad];
    // knob 5 is the decay row of the ENV page
    drive.bytes(SMC, &[0xb0, 34, 65]);
    drive.frame();
    settle(&mut drive);
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::Sixteenth
    );
    assert!(drive.app.pads.decay_ms[pad] > decay, "the decay changes");
    drive.bytes(SMC, &[0xb0, 36, 65]);
    drive.frame();
    settle(&mut drive);
    assert_eq!(
        drive.app.performance_snapshot().settings.method,
        Method::SixteenthTriplet,
        "knob 7 selects the rate"
    );
}

/// Hits and repeats in a render: each one starts a new loud part.
fn onsets(samples: &[f32]) -> usize {
    let mut loud = false;
    let mut count = 0;
    for sample in samples {
        let now = sample.abs() > 0.01;
        count += usize::from(now && !loud);
        loud = now;
    }
    count
}

fn press_pad(drive: &mut Drive, controller: bool, pad: u8, down: bool) {
    let key = KeyCode::Char(['1', '2'][usize::from(pad)]);
    match (controller, down) {
        (true, true) => drive.bytes(SMC, &[0x99, 48 + pad, 127]),
        (true, false) => drive.bytes(SMC, &[0x89, 48 + pad, 0]),
        (false, true) => drive.key(key, M::SHIFT, KeyEventKind::Press),
        (false, false) => drive.key(key, M::SHIFT, KeyEventKind::Release),
    };
    drive.midi().recorded_fence();
    drive.frame();
    drive.app.flush_audio();
}

/// A pad held for more than two 1/16 steps; gives the count of hits and repeats.
fn held_onsets(drive: &mut Drive, controller: bool, pad: u8) -> usize {
    press_pad(drive, controller, pad, true);
    let count = onsets(&drive.render_blocks(120).0);
    press_pad(drive, controller, pad, false);
    settle(drive);
    drive.render_blocks(48);
    count
}

/// Scenario "Marking pauses Roll" (pad-performance): recorded keys and raw SMC-PAD input.
#[test]
fn marking_pauses_roll() {
    for controller in [false, true] {
        let mut drive = prepared();
        start_roll(&mut drive);
        assert!(
            held_onsets(&mut drive, controller, 0) >= 2,
            "Roll repeats first"
        );
        if controller {
            labelled_cell(&mut drive, panel::View::Pads, "mark pads");
        } else {
            drive.tap(KeyCode::Char('m'), M::NONE);
        }
        assert!(drive.app.pads.marking, "controller {controller}");
        assert!(drive.app.performance_active());
        let badges = drive.app.title_badges();
        assert!(badges.iter().any(|badge| badge.normal.contains("MARK")));
        assert!(badges.iter().any(|badge| badge.normal.contains("ROLL")));
        for pad in 0..2 {
            let count = held_onsets(&mut drive, controller, pad);
            assert_eq!(count, 1, "controller {controller}, pad {pad} sounds once");
        }
        let marked: Vec<_> = drive.app.pads.marked.iter().copied().collect();
        assert_eq!(marked, [0, 1], "controller {controller}");
        if controller {
            exit_by_hold(&mut drive);
        } else {
            drive.tap(KeyCode::Char('m'), M::NONE);
        }
        assert!(!drive.app.pads.marking && drive.app.performance_active());
        assert_eq!(
            drive.app.performance_snapshot().settings.method,
            Method::Sixteenth
        );
        assert!(
            held_onsets(&mut drive, controller, 0) >= 2,
            "controller {controller}"
        );
        assert_silent_after_the_last_hit(&mut drive);
    }
}

/// Scenario "Marking pauses Roll": a held roll ends when marking starts.
#[test]
fn marking_ends_the_held_rolls() {
    let mut drive = prepared();
    start_roll(&mut drive);
    press_pad(&mut drive, false, 0, true);
    drive.render_blocks(8);
    drive.tap(KeyCode::Char('m'), M::NONE);
    settle(&mut drive);
    assert!(!drive.app.pads.held[0], "the light ends with the roll");
    assert_silent_after_the_last_hit(&mut drive);
}
