//! Change 138: mode lines name the mode, the next step and the way out, in the words of the
//! last input device; PAD BANK + P1 leaves the mode first; STOP ends the output recording.

use super::*;
use std::sync::atomic::Ordering::Acquire;

fn tone() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.2; 48_000]))
}

fn line(drive: &Drive) -> String {
    drive.app.mode_line(Instant::now()).unwrap_or_default()
}

pub(super) fn button(drive: &mut Drive, cc: u8) -> Frame {
    drive.bytes(SMC, &[0xB0, cc, 127]);
    drive.bytes(SMC, &[0xB0, cc, 0]);
    drive.frame()
}

const RIGHT: u8 = 26;
const PLAY: u8 = 27;
const STOP: u8 = 28;

/// Renders until the audio thread accepted every queued command.
fn settle(drive: &mut Drive) {
    for _ in 0..512 {
        drive.app.flush_audio();
        drive.render_blocks(1);
        drive.frame();
        if drive.app.pending_audio.is_empty()
            && drive.project.ready.load(Acquire) == drive.project.epoch.load(Acquire)
        {
            return;
        }
    }
    panic!("the audio thread did not settle");
}

/// The screen as the program draws it, with the SMC-PAD knob strip and its mode line.
pub(super) fn strip_rows(drive: &mut Drive, width: u16, height: u16) -> Vec<String> {
    strip_rows_at(drive, width, height, Instant::now(), None)
}

pub(super) fn strip_rows_at(
    drive: &mut Drive,
    width: u16,
    height: u16,
    now: Instant,
    panel: Option<tui::CommandPanel>,
) -> Vec<String> {
    use ratatui::{Terminal, backend::TestBackend};
    let app = &mut drive.app;
    let mut feedback = app.status_feedback_at(now);
    feedback.knob_strip = app.smc_knob_strip(now);
    let pads = pads_view(&mut app.pads, None, None, Vec::new(), None, app.rate);
    let screen = tui::Screen::Pads(app.mark_pads(pads));
    let status = tui::Status {
        badges: app.title_badges_at(now),
        save: app.save_status(),
        backend: app.audio_alive().map(|audio| audio.backend),
        recording: app.recording.is_some(),
        buffer_size: 128,
        sample_rate: 48_000,
        load_peak: 0.0,
        xruns: 0,
        master_db: app.master_db,
        meters: ([-60.0; 2], [-60.0; 2], None, false),
        notice: None,
        no_releases: false,
        project: None,
    };
    let groups = if app.performance_active() {
        app.filter_help_groups(
            &drive.keymap,
            app.performance_help_groups(&drive.keymap),
            true,
            drive.mods.get(),
        )
    } else {
        Vec::new()
    };
    let help = tui::Help {
        groups: &groups,
        hint: None,
        full: None,
        question: None,
        learn: None,
    };
    let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
    term.draw(|frame| {
        tui::draw_feedback(frame, &status, &screen, &help, &feedback, None);
        if let Some(panel) = &panel {
            tui::command_panel_for(frame, frame.area(), &screen, panel, &help);
        }
    })
    .unwrap();
    term.backend()
        .buffer()
        .content()
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

/// Scenario "Panic instructions fit both terminal sizes".
#[test]
fn panic_instructions_fit_both_terminal_sizes() {
    let mut drive = hold_drive();
    hold(&mut drive, true);
    drive.app.session_write_error = Some("Save refused.".into());
    assert_eq!(
        drive.app.output_stop_words(true),
        "STOP twice · stop all sound and save"
    );
    let now = Instant::now();
    stop_at(&mut drive, SMC, now, 127);
    for (width, height) in [(80, 26), (120, 40)] {
        let rows = strip_rows_at(&mut drive, width, height, now, None).join("\n");
        assert!(rows.contains("STOP again"), "{rows}");
        assert!(rows.contains("release PAD BANK to cancel"), "{rows}");
        assert!(rows.contains("Save failed"), "{rows}");
    }
    hold(&mut drive, false);
    assert!(drive.app.mode_line(now).is_none());
}

/// A1 with one hit, restored, on the A1 overview.
fn a1_drive() -> Drive {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pattern, tone());
    drive.app.apply_session(session::Session {
        pattern: Some("A1".into()),
        patterns: vec![session::PatternState {
            slot: "A1".into(),
            bars: 1,
            quantize: "1/16".into(),
            strength: 100,
            hits: vec![[0, 0, 100, 0]],
        }],
        ..Default::default()
    });
    settle(&mut drive);
    drive.app.screen = Screen::Pads;
    drive.app.pattern_view.overview = true;
    drive.frame();
    drive
}

/// An output recording that runs, as the record key starts it.
fn recording(drive: &mut Drive) {
    drive.app.recording = Some((audio::SOURCE_OUTPUT, Instant::now()));
}

/// Scenario "The slice edit shows its close control" (screen-layout).
#[test]
fn the_slice_edit_shows_its_close_control() {
    let mut drive = hold_drive();
    drive.prepare_chop(tone(), 4);
    drive.tap(KeyCode::Enter, M::NONE);
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::ChopEdit, "cursor step");
    hold(&mut drive, false);
    assert!(!drive.app.panel.visible(), "the panel is hidden");
    let line = line(&drive);
    assert!(line.starts_with("EDIT slice 1 · BOUNDS"), "{line}");
    assert!(line.ends_with("PAD BANK + 1 close"), "{line}");
}

/// Scenario "The copy line keeps its source after a bank change" (screen-layout).
#[test]
fn the_copy_line_keeps_its_source_after_a_bank_change() {
    let mut drive = hold_drive();
    drive.load_pad(0, tone(), "kick");
    drive.frame();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    hold(&mut drive, false);
    button(&mut drive, RIGHT);
    assert_eq!(drive.app.pads.bank, 1, "bank 2 is in sight");
    let line = line(&drive);
    assert!(line.starts_with("COPY kick B1/"), "{line}");
    assert!(line.ends_with("PAD BANK + 1 cancel"), "{line}");
}

/// Scenario "Placement hints follow reveal and target menu state".
#[test]
fn placement_hints_follow_reveal_and_target_menu_state() {
    use panel::Target;

    let files = TransitionFiles::new();
    for hold_unavailable in [false, true] {
        for (target, label) in [
            (Target::Copy, "COPY"),
            (Target::Swap, "SWAP"),
            (Target::File, "IN HAND"),
        ] {
            let mut drive = smc_drive();
            if hold_unavailable {
                drive.app.midi_gestures.smc_pad_bank_opens_panel = true;
                drive.midi().set_pad_bank_shortcut(true);
                drive.midi().recorded_smc_failure();
                drive.frame();
            }
            drive.load_pad(0, tone(), "kick");
            drive.frame();
            match target {
                Target::Copy => drive.tap(KeyCode::Char('c'), M::CONTROL),
                Target::Swap => drive.tap(KeyCode::Char('x'), M::CONTROL),
                Target::File => {
                    drive.tap(KeyCode::F(6), M::NONE);
                    drive.app.browser.dir = files.0.clone();
                    drive.app.browser.reread();
                    drive.app.browser.selected = drive
                        .app
                        .browser
                        .entries
                        .iter()
                        .position(|entry| entry.name == "tone.wav")
                        .unwrap();
                    drive.tap(KeyCode::Enter, M::NONE)
                }
                Target::Assign => unreachable!(),
            };
            assert_eq!(drive.app.panel_target(), Some(target));
            assert!(line(&drive).ends_with("Esc cancel"));

            button(&mut drive, RIGHT);
            for (width, height) in [(80, 26), (120, 40)] {
                let rows = strip_rows(&mut drive, width, height);
                assert!(
                    rows.iter().any(|row| {
                        row.contains(label) && row.contains("Pad bank 2 · P1 twice cancels")
                    }),
                    "{rows:?}"
                );
            }

            cell(&mut drive, panel_note(13));
            assert_eq!(drive.app.panel_target(), Some(target));
            let open = drive.app.panel_snapshot().unwrap();
            assert!(open.view.ends_with("pads 1-4: playing layer"));
            assert_eq!(open.labels[12].as_deref(), Some("cancel"));
            assert!(line(&drive).ends_with(" · P1 cancel"));

            cell(&mut drive, panel_note(15));
            assert_eq!(drive.app.panel_target(), Some(target));
            assert!(line(&drive).ends_with(" · P1 cancel"));

            cell(&mut drive, panel_note(13));
            assert!(drive.app.panel_target().is_none());
            assert!(drive.app.history.is_empty());
            assert_eq!(drive.app.pads.custom_name[0].as_deref(), Some("kick"));
        }
    }
}

/// Scenario "Tap tempo confirms the first tap" (screen-layout).
#[test]
fn tap_tempo_confirms_the_first_tap() {
    let mut drive = a1_drive();
    let bpm = drive.app.transport.bpm;
    drive.tap(KeyCode::Char('b'), M::ALT);
    turn(&mut drive, 37, 65);
    assert_eq!(line(&drive), "TAP · 1 hit · tap again");
    assert_eq!(bpm, drive.app.transport.bpm, "one tap keeps the tempo");
}

#[test]
fn keyboard_tap_cue_follows_the_current_sequence() {
    let mut drive = Drive::offline();
    drive.tap(KeyCode::F(5), M::NONE);
    let before = drive.app.transport.bpm;
    let tap = |drive: &mut Drive| drive.tap(KeyCode::Char('b'), M::ALT);
    tap(&mut drive);
    let first = drive.app.transport.taps[0];
    let cue = Some("TAP · 1 hit · tap again");
    assert_eq!(drive.app.notice_at(first).as_deref(), cue);
    assert_eq!(drive.app.transport.bpm, before);

    drive.app.transport.tap_input_at = Some(first + Duration::from_millis(100));
    drive.app.apply(Action::TapTempo);
    assert_eq!(drive.app.transport.taps.len(), 1);
    assert_eq!(drive.app.transport.taps[0], first);
    assert_eq!(
        drive
            .app
            .notice_at(first + Duration::from_secs(2))
            .as_deref(),
        cue
    );
    assert_eq!(
        drive.app.notice_at(first + Duration::from_millis(2001)),
        None
    );

    drive.app.transport.taps[0] = Instant::now() - Duration::from_millis(400);
    drive.app.transport.tap_input_at = None;
    tap(&mut drive);
    assert!(drive.app.notice().unwrap().starts_with("Tempo "));
    drive.app.transport.taps[1] = Instant::now() - Duration::from_millis(2100);
    tap(&mut drive);
    assert_eq!(drive.app.frame_notice().as_deref(), cue);
    assert_eq!(drive.app.frame_notice_level, None);

    drive.tap(KeyCode::F(2), M::NONE);
    assert!(drive.app.transport.taps.is_empty());
    assert_ne!(drive.app.notice().as_deref(), cue);
}

/// Scenario "A1 shows the count-in and the recording" (screen-layout).
#[test]
fn a1_shows_the_count_in_and_the_recording() {
    use engine::capture::Phase;
    let mut drive = a1_drive();
    hold(&mut drive, true);
    button(&mut drive, 29);
    hold(&mut drive, false);
    let mut seen = Vec::new();
    for _ in 0..4096 {
        drive.app.flush_audio();
        drive.render_blocks(8);
        drive.frame();
        match drive.app.pattern_record_state().map(|s| s.phase) {
            Some(Phase::CountIn) | Some(Phase::Recording) => {
                let now = line(&drive);
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            }
            _ => {}
        }
        if seen.iter().any(|l| l.starts_with("REC A1")) {
            break;
        }
    }
    assert!(drive.app.pattern_view.overview, "A1 stays on the screen");
    assert_eq!(
        seen.first().map(String::as_str),
        Some("COUNT 4"),
        "{seen:?}"
    );
    assert_eq!(
        seen.last().map(String::as_str),
        Some("REC A1 · hit pads · RECORD stop"),
        "{seen:?}"
    );
}

/// Scenario "Back cancels count-in on A1" (patterns).
/// Scenario "P1 cancels count-in before panel reveal" (command-panel).
#[test]
fn back_cancels_count_in_on_a1() {
    use super::super::patterns::app_capture_frames;
    use engine::capture::Phase;

    for (hold_setting, hold_ready) in [
        (None, true),
        (Some(false), true),
        (Some(true), true),
        (Some(true), false),
    ] {
        let mut drive = a1_drive();
        if let Some(enabled) = hold_setting {
            drive.app.midi_gestures.smc_pad_bank_opens_panel = enabled;
            drive.midi().set_pad_bank_shortcut(enabled);
        }
        if !hold_ready {
            drive.midi().recorded_smc_failure();
            drive.frame();
        }
        let hold_panel = hold_setting.map(|enabled| enabled && hold_ready);
        let back = |drive: &mut Drive| match hold_panel {
            None => drive.tap(KeyCode::Esc, M::NONE),
            Some(hold_panel) => {
                if hold_panel {
                    hold(drive, true);
                }
                let frame = cell(drive, 52);
                if hold_panel {
                    hold(drive, false);
                }
                frame
            }
        };
        drive.tap(KeyCode::PageDown, M::NONE);
        assert_eq!(drive.app.pads.bank, 1);
        let sound = tone();
        drive.load_pad(16, sound.clone(), "warm-up");
        drive.app.send(Command::SetPadSound {
            pad: 16,
            sound: Some(sound),
        });
        drive.frame();
        drive.tap(KeyCode::Char('r'), M::CONTROL);
        app_capture_frames(&mut drive, 0);
        assert_eq!(
            drive.app.pattern_record_state().unwrap().phase,
            Phase::CountIn
        );

        if hold_panel.is_some() {
            app_capture_frames(&mut drive, 6000);
            let quiet = app_capture_frames(&mut drive, 128).0;
            assert_eq!(engine::checks::peak(&quiet), 0.0);

            drive.bytes(SMC, &[0x99, 48, 100]);
            drive.frame();
            let warm_up = app_capture_frames(&mut drive, 128).0;
            assert!(engine::checks::peak(&warm_up) > 0.0, "{hold_panel:?}");
            drive.bytes(SMC, &[0x89, 48, 0]);
            drive.frame();
            assert_eq!(
                drive.app.pattern_record_state().unwrap().phase,
                Phase::CountIn
            );
        }
        let cue = match hold_panel {
            None => "Esc cancel count",
            Some(false) => "P1 cancel count",
            Some(true) => "PAD BANK+P1 cancel count",
        };
        for width in [80, 120] {
            assert_eq!(
                drive
                    .app
                    .pattern_overview_at(&drive.keymap, width)
                    .next
                    .as_deref(),
                Some(cue)
            );
        }
        let selected = drive.app.pads.selected_abs();
        let before = drive.app.pads.pattern.as_ref().unwrap().clone();

        drive.tap(KeyCode::F(1), M::NONE);
        assert!(drive.app.help_open);
        back(&mut drive);
        assert!(!drive.app.help_open);
        app_capture_frames(&mut drive, 0);
        assert_eq!(
            drive.app.pattern_record_state().unwrap().phase,
            Phase::CountIn
        );

        drive.app.ask = Some(Ask::ClearPattern { lines: Vec::new() });
        back(&mut drive);
        assert!(drive.app.ask.is_none());
        app_capture_frames(&mut drive, 0);
        assert_eq!(
            drive.app.pattern_record_state().unwrap().phase,
            Phase::CountIn
        );

        assert!(!drive.app.panel.visible());
        back(&mut drive);
        assert!(!drive.app.panel.visible());
        assert!(drive.app.pattern_view.overview);
        app_capture_frames(&mut drive, 0);
        drive.frame();
        assert_eq!(drive.app.pattern_record_state().unwrap().phase, Phase::Idle);
        assert!(!drive.app.transport_state().playing);
        assert_eq!(drive.app.pads.bank, 1);
        assert_eq!(drive.app.pads.selected_abs(), selected);
        assert_eq!(drive.app.pads.pattern.as_ref(), Some(&before));
        assert!(drive.app.history.is_empty());
    }
}

/// Scenario "Step edit names its next step and close control" (screen-layout).
#[test]
fn step_edit_names_its_next_step_and_close_control() {
    let mut drive = a1_drive();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
    hold(&mut drive, false);
    assert!(drive.app.pattern_view.edit);
    let line = line(&drive);
    assert!(line.starts_with("STEP "), "{line}");
    assert!(line.contains("hit a pad to add or remove"), "{line}");
    assert!(line.ends_with("PAD BANK + 1 place off"), "{line}");
}

/// Scenario "The panel selects and removes the second hit" (command-panel).
#[test]
fn the_panel_selects_and_removes_the_second_hit() {
    let mut drive = hold_drive();
    let hits = vec![[0, 0, 100, 0], [24, 0, 70, 0]];
    drive.app.apply_session(session::Session {
        pattern: Some("A1".into()),
        patterns: vec![session::PatternState {
            slot: "A1".into(),
            bars: 2,
            quantize: "off".into(),
            strength: 100,
            hits: hits.clone(),
        }],
        ..Default::default()
    });
    settle(&mut drive);
    drive.tap(KeyCode::F(5), M::NONE);
    // One `next hit` cell on P16 goes round the hits of the cell (177).
    let next = panel_note(slot_of(panel::View::Pattern, "next hit"));
    let index = usize::from(slot_of(panel::View::Pattern, "next hit") - 1);
    hold(&mut drive, true);
    list_button(&mut drive, true);
    assert!(drive.app.panel_snapshot().unwrap().dim[index]);
    cell(&mut drive, next);
    assert_eq!(drive.last_notice().text, "turn on place hits first");
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
    hold(&mut drive, false);
    assert!(drive.app.pattern_view.edit);
    assert!(line(&drive).contains("P10 next hit"), "{}", line(&drive));
    assert!(line(&drive).chars().count() <= 80);
    let playing_pad = 48;
    assert!(cell(&mut drive, playing_pad).commands().is_empty());
    assert_eq!(
        drive.app.pattern_overview(&drive.keymap).event_choice,
        Some((1, 2))
    );

    hold(&mut drive, true);
    list_button(&mut drive, true);
    assert!(!drive.app.panel_snapshot().unwrap().dim[index]);
    cell(&mut drive, next);
    let chosen = drive.app.pattern_overview(&drive.keymap);
    assert_eq!(chosen.event_choice, Some((2, 2)));
    cell(&mut drive, next);
    let round = drive.app.pattern_overview(&drive.keymap);
    assert_eq!(round.event_choice, Some((1, 2)), "the next hit goes round");
    cell(&mut drive, next);
    assert_eq!(chosen.event_velocity, Some(70));
    assert_eq!(chosen.state_label.as_deref(), Some("event 2/2 · vel 70"));
    let wide = drive.app.pattern_overview_at(&drive.keymap, 120);
    assert_eq!(wide.event_choice, Some((2, 2)));
    assert_eq!(wide.event_velocity, Some(70));
    cell(&mut drive, next);
    assert_eq!(
        drive.app.pattern_overview(&drive.keymap).event_velocity,
        Some(100)
    );
    cell(&mut drive, next);
    hold(&mut drive, false);
    assert!(
        !cell(&mut drive, playing_pad)
            .commands()
            .iter()
            .any(|cmd| matches!(cmd, Command::PadPress { .. }))
    );
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits, hits[..1]);
    hold(&mut drive, true);
    list_button(&mut drive, true);
    cell(&mut drive, panel_note(14));
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits, hits);
}

/// Scenario "A1 setup names its knobs" (screen-layout).
#[test]
fn a1_setup_names_its_knobs() {
    // No cell opens the setup focus; the mode line names the knobs 3, 4, 6 and 7 (177).
    let mut drive = a1_drive();
    drive.tap(KeyCode::Char('n'), M::NONE);
    assert!(drive.app.pattern_panel.is_some());
    // A knob 1 turn makes the SMC-PAD the last input; it moves the setup row.
    turn(&mut drive, 30, 65);
    assert_eq!(
        line(&drive),
        "A1 SETUP · K3 bars · K4 tempo · K6 quantize · K7 strength · PAD BANK + 1 close"
    );
}

/// Scenario "A1 tells the owner how to close the current mode".
#[test]
fn a1_tells_the_owner_how_to_close_the_current_mode() {
    for (hold_panel, ready) in [(true, true), (false, true), (true, false)] {
        let mut drive = a1_drive();
        drive.app.midi_gestures.smc_pad_bank_opens_panel = hold_panel;
        drive.midi().set_pad_bank_shortcut(hold_panel);
        if !ready {
            drive.midi().recorded_smc_failure();
            drive.frame();
        }
        for setup in [true, false] {
            if setup {
                drive.tap(KeyCode::Char('n'), M::ALT);
                assert!(drive.app.pattern_panel.is_some());
            } else {
                drive.tap(KeyCode::F(7), M::NONE);
                assert!(drive.app.pattern_view.edit);
            }
            button(&mut drive, RIGHT);
            let held = hold_panel && ready;
            let expected = match (held, setup) {
                (true, true) => "PAD BANK + 1 close",
                (true, false) => "PAD BANK + 1 place off",
                (false, true) => "Open panel, P1 close",
                (false, false) => "Open panel, P1 place off",
            };
            let shown = line(&drive);
            assert!(shown.ends_with(expected), "{shown}");
            if !setup {
                assert!(shown.contains("hit a pad to add or remove"), "{shown}");
            }
            if held {
                hold(&mut drive, true);
            } else {
                cell(&mut drive, 52);
                assert!(drive.app.panel.visible());
                assert!(line(&drive).ends_with(if setup {
                    " · P1 close"
                } else {
                    " · P1 place off"
                }));
            }
            cell(&mut drive, 52);
            hold(&mut drive, false);
            drive.app.panel.hide();
            assert!(drive.app.pattern_panel.is_none());
            assert!(!drive.app.pattern_view.edit);
            assert!(drive.app.pattern_view.overview);
        }
    }
}

/// Scenario "Step Edit and Setup stay in order" (patterns).
#[test]
fn step_edit_and_setup_stay_in_order() {
    let mut drive = a1_drive();
    let back = panel_note(13);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Down, M::NONE);
    let cursor = drive.app.pattern_view.cursor_cell;
    let bank = drive.app.pads.bank;
    let event = drive
        .app
        .pattern_view
        .selected_event
        .as_ref()
        .unwrap()
        .event;
    drive.tap(KeyCode::Char('n'), M::ALT);
    assert_eq!(drive.app.pattern_panel, Some(0));
    assert!(
        line(&drive).to_lowercase().contains("setup"),
        "{}",
        line(&drive)
    );

    drive.tap(KeyCode::F(1), M::NONE);
    drive.tap(KeyCode::Char('n'), M::ALT);
    assert!(drive.app.help_open);
    hold(&mut drive, true);
    cell(&mut drive, back);
    assert!(!drive.app.help_open);
    assert_eq!(drive.app.pattern_panel, Some(0));
    cell(&mut drive, back);
    assert!(drive.app.pattern_panel.is_none());
    assert!(drive.app.pattern_view.edit);
    labelled_press(&mut drive, panel::View::Pattern, "clear pattern");
    assert!(drive.app.ask.is_none());
    assert!(drive.last_notice().text.contains("place off"));
    assert!(drive.app.pattern_view.edit);
    assert_eq!(drive.app.pattern_view.cursor_cell, cursor);
    assert_eq!(drive.app.pads.bank, bank);
    assert_eq!(
        drive
            .app
            .pattern_view
            .selected_event
            .as_ref()
            .unwrap()
            .event,
        event
    );
    cell(&mut drive, back);
    assert!(!drive.app.pattern_view.edit);
    assert!(drive.app.pattern_view.overview);

    drive.tap(KeyCode::Char('n'), M::NONE);
    hold(&mut drive, true);
    assert_eq!(drive.app.pattern_panel, Some(0));
    drive.tap(KeyCode::F(7), M::NONE);
    assert_eq!(drive.last_notice().text, "Close A1 Setup first.");
    assert!(!drive.app.pattern_view.edit);
    panel_page(&mut drive, 1);
    assert!(
        drive.app.panel_snapshot().unwrap().dim
            [usize::from(slot_of(panel::View::Pattern, "place hits") - 1)]
    );
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
    assert_eq!(drive.last_notice().text, "Close A1 Setup first.");
    assert!(line(&drive).starts_with("A1 SETUP"));

    labelled_press(&mut drive, panel::View::Pattern, "clear pattern");
    assert!(drive.app.ask.is_some());
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(drive.app.ask.is_none());
    assert_eq!(drive.app.pattern_panel, Some(0));
    hold(&mut drive, false);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.pattern_panel.is_none());
    assert!(drive.app.pattern_view.overview);
    assert_eq!(drive.app.pattern_view.cursor_cell, cursor);
    assert_eq!(drive.app.pads.bank, bank);
}

/// Scenario "Chop names slice pages before an assign" (screen-layout).
#[test]
fn chop_names_slice_pages_before_an_assign() {
    let mut drive = hold_drive();
    drive.prepare_chop(tone(), 20);
    let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
    assert_eq!(strip.list, "Slice page");
    drive.link_chop_pad(0, 0);
    drive.frame();
    let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
    assert_eq!(strip.list, "Bank", "after an assign the arrows turn banks");
}

/// Scenario "Pad edit keeps its close control at 80 by 26" (screen-layout).
#[test]
fn pad_edit_keeps_its_close_control_at_80_by_26() {
    let mut drive = hold_drive();
    drive.load_pad(0, tone(), "kick");
    drive.frame();
    drive.tap(KeyCode::Enter, M::NONE);
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::PadEdit, "tone");
    hold(&mut drive, false);
    assert!(drive.app.edit);
    for _ in 0..5 {
        let rows = strip_rows(&mut drive, 80, 26);
        let page = drive.app.pads.page().0;
        assert!(
            rows.iter().any(|row| row.contains("PAD BANK + 1 close")),
            "{page}: {}",
            rows.join("\n")
        );
        button(&mut drive, RIGHT);
    }
}

/// Scenario "P1 stops the A1 erase and stays on A1" (command-panel).
#[test]
fn p1_stops_the_a1_erase_and_stays_on_a1() {
    let mut drive = a1_drive();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "erase hits");
    hold(&mut drive, false);
    assert!(drive.app.erase_pads);
    assert!(line(&drive).starts_with("ERASE A1"), "{}", line(&drive));
    assert!(line(&drive).ends_with("PAD BANK + 1 erase off"));
    hold(&mut drive, true);
    cell(&mut drive, 52); // device pad 1: back
    hold(&mut drive, false);
    assert!(!drive.app.erase_pads, "erase is off");
    assert!(drive.app.pattern_view.overview, "A1 stays on the screen");
    assert_eq!(drive.last_notice().text, "erase off · the changes stay");
}

/// Scenario "One P1 ends erasure and keeps the screen" (patterns).
#[test]
fn one_p1_ends_erasure_and_keeps_the_screen() {
    let mut drive = a1_drive();
    drive.tap(KeyCode::Char('e'), M::ALT);
    assert!(drive.app.erase_pads);
    hold(&mut drive, true);
    cell(&mut drive, 52);
    hold(&mut drive, false);
    assert!(!drive.app.erase_pads);
    assert_eq!(drive.app.screen, Screen::Pads);
    assert!(drive.app.pattern_view.overview);
    assert_eq!(drive.last_notice().text, "erase off · the changes stay");
    let hits = drive.app.pads.pattern.as_ref().unwrap().hits.len();
    drive.bytes(SMC, &[0x99, 36, 100]);
    drive.bytes(SMC, &[0x89, 36, 0]);
    drive.frame();
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits.len(),
        hits,
        "the next press erases no row"
    );
}

/// Scenario "Erasure in a pass shows its state" (patterns).
#[test]
fn erasure_in_a_pass_shows_its_state() {
    use engine::capture::Phase;
    let mut drive = a1_drive();
    hold(&mut drive, true);
    button(&mut drive, 29);
    hold(&mut drive, false);
    for _ in 0..4096 {
        drive.app.flush_audio();
        drive.render_blocks(8);
        drive.frame();
        if drive
            .app
            .pattern_record_state()
            .is_some_and(|s| s.phase == Phase::Recording)
        {
            break;
        }
    }
    let erase = panel_note(slot_of(panel::View::Pattern, "erase hits"));
    hold(&mut drive, true);
    cell(&mut drive, erase);
    hold(&mut drive, false);
    settle(&mut drive);
    assert!(drive.app.pattern_erasing());
    let shown = line(&drive);
    assert!(shown.starts_with("ERASE A1"), "{shown}");
    assert!(shown.ends_with("PAD BANK + 1 erase off"), "{shown}");
    hold(&mut drive, true);
    cell(&mut drive, erase);
    hold(&mut drive, false);
    settle(&mut drive);
    assert!(!drive.app.pattern_erasing());
    assert!(!line(&drive).starts_with("ERASE"), "{}", line(&drive));
}

/// Scenario "P1 cancels a copy and stays on Pads" (command-panel).
#[test]
fn p1_cancels_a_copy_and_stays_on_pads() {
    let mut drive = hold_drive();
    drive.load_pad(0, tone(), "kick");
    drive.frame();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    hold(&mut drive, false);
    assert!(drive.app.copy_in_hand.is_some());
    hold(&mut drive, true);
    cell(&mut drive, 52);
    hold(&mut drive, false);
    assert!(drive.app.copy_in_hand.is_none(), "the copy is cancelled");
    assert_eq!(drive.app.screen, Screen::Pads);
}

/// Scenario "Holding PLAY names the metronome" (transport).
#[test]
fn holding_play_names_the_metronome() {
    let mut drive = hold_drive();
    settle(&mut drive);
    // PLAY held past the hold time: the hold result, not the tap (input-devices)
    let start = Instant::now();
    for (millis, value) in [(0, 127), (400, 0)] {
        drive.midi().recorded_bytes_at(
            SMC,
            &[0xB0, PLAY, value],
            &drive.project,
            start + std::time::Duration::from_millis(millis),
        );
    }
    drive.frame();
    assert!(drive.app.transport.metronome);
    assert_eq!(drive.last_notice().text, "metronome on");
    settle(&mut drive);
    let rows = shared_feedback_rows(&mut drive, 120, 40, Instant::now());
    assert!(rows[1].contains("120.0 click"), "{}", rows[1]);
    assert!(!rows[1].contains(" M"), "{}", rows[1]);
}

/// Scenario "STOP on A1 pauses A1 and keeps the recording" (recording).
#[test]
fn stop_on_a1_pauses_a1_and_keeps_the_recording() {
    let mut drive = a1_drive();
    button(&mut drive, PLAY);
    settle(&mut drive);
    assert!(drive.app.transport_state().playing);
    recording(&mut drive);
    assert!(line(&drive).ends_with("STOP pause A1"));
    button(&mut drive, STOP);
    settle(&mut drive);
    assert!(!drive.app.transport_state().playing, "A1 pauses");
    assert!(drive.app.recording.is_some(), "the recording goes on");
    assert!(line(&drive).ends_with("· STOP end rec"), "{}", line(&drive));
    button(&mut drive, STOP);
    assert!(drive.app.recording.is_none(), "the second STOP ends it");
}

/// Scenario "One STOP saves when A1 does not play" (recording).
#[test]
fn one_stop_saves_when_a1_does_not_play() {
    let mut drive = hold_drive();
    drive.prepare_chop(tone(), 4);
    recording(&mut drive);
    let stop = button(&mut drive, STOP);
    assert!(drive.app.recording.is_none(), "one STOP ends the recording");
    assert!(
        !stop
            .ui
            .iter()
            .any(|command| matches!(command, Command::TransportStopContext)),
        "the stop ends the recording, not the transport"
    );
}

/// Scenario "Second STOP during the output recording saves it" (transport).
#[test]
fn second_stop_during_the_output_recording_saves_it() {
    let mut drive = a1_drive();
    button(&mut drive, PLAY);
    settle(&mut drive);
    for _ in 0..64 {
        drive.render_blocks(64);
        drive.frame();
    }
    recording(&mut drive);
    button(&mut drive, STOP);
    settle(&mut drive);
    let paused = drive.app.transport_state();
    assert!(!paused.playing);
    assert!(drive.app.recording.is_some());
    let stop = button(&mut drive, STOP);
    settle(&mut drive);
    assert!(drive.app.recording.is_none(), "the second tap saves");
    assert!(
        !stop
            .ui
            .iter()
            .any(|command| matches!(command, Command::TransportStopContext)),
        "the paused position stays"
    );
}

/// Scenario "STOP on Chop stops the preview before the recording" (transport).
#[test]
fn stop_on_chop_stops_the_preview_before_the_recording() {
    let mut drive = hold_drive();
    drive.prepare_chop(tone(), 4);
    drive.app.fake_playhead = Some(120);
    recording(&mut drive);
    let first = button(&mut drive, STOP);
    assert!(
        first
            .ui
            .iter()
            .any(|command| matches!(command, Command::Preview { sound: None, .. }))
    );
    assert!(drive.app.recording.is_some(), "the preview stops first");
    drive.app.fake_playhead = None;
    button(&mut drive, STOP);
    assert!(drive.app.recording.is_none(), "the second tap saves");
}

fn press_recording_stop(drive: &mut Drive, keyboard: bool) {
    if keyboard {
        drive.tap(KeyCode::Char('y'), M::ALT);
    } else {
        button(drive, STOP);
    }
}

fn stop_recording(drive: &mut Drive, keyboard: bool) {
    press_recording_stop(drive, keyboard);
    settle(drive);
}

fn record_test_take(drive: &mut Drive, files: &TransitionFiles) {
    drive.app.paths.samples = files.0.clone();
    recording(drive);
    let recorder = &drive.app.audio.as_ref().unwrap().recorder;
    recorder.start(audio::SOURCE_OUTPUT);
    recorder.append_test_output(&[0.25; 512]);
}

fn take_path(drive: &Drive) -> &Path {
    assert!(drive.app.recording.is_none());
    drive
        .app
        .browser
        .in_hand
        .as_deref()
        .expect("the take in hand")
}

/// Scenario "STOP pauses A1 and keeps the take on Files and Chop" (recording).
#[test]
fn stop_pauses_a1_and_keeps_the_take_on_files_and_chop() {
    let files = TransitionFiles::new();
    for keyboard in [false, true] {
        for (screen, assign) in [(6, false), (3, false), (3, true)] {
            let mut drive = a1_drive();
            drive.load_pad(0, tone(), "source");
            button(&mut drive, PLAY);
            settle(&mut drive);
            assert!(drive.app.transport_state().playing);

            record_test_take(&mut drive, &files);
            drive.tap(KeyCode::F(screen), M::NONE);
            assert_eq!(
                drive.app.screen,
                if screen == 6 {
                    Screen::Files
                } else {
                    Screen::Chop
                }
            );
            if assign {
                drive.tap(KeyCode::Char('p'), M::NONE);
                assert!(drive.app.plan.is_some());
            }
            stop_recording(&mut drive, keyboard);
            let paused = drive.app.transport_state();
            assert!(!paused.playing, "STOP must pause A1");
            assert!(drive.app.recording.is_some(), "the take keeps the tail");
            assert!(drive.app.browser.in_hand.is_none());

            drive
                .app
                .audio
                .as_ref()
                .unwrap()
                .recorder
                .append_test_output(&[0.125; 512]);
            stop_recording(&mut drive, keyboard);
            assert_eq!(drive.app.transport_state(), paused);
            assert_eq!(drive.app.plan.is_some(), assign);
            let mut wav = hound::WavReader::open(take_path(&drive)).unwrap();
            assert_eq!(wav.duration(), 1024);
            let samples: Vec<i16> = wav.samples().map(Result::unwrap).collect();
            assert_eq!(samples[400 * 2], 8192);
            assert_eq!(samples[700 * 2], 4096);
        }
    }
}

/// Scenario "Two STOP presses before the A1 pause save the take" (recording).
#[test]
fn two_stop_presses_before_the_a1_pause_save_the_take() {
    let files = TransitionFiles::new();
    for keyboard in [true, false] {
        let mut drive = a1_drive();
        button(&mut drive, PLAY);
        settle(&mut drive);
        drive.render_blocks(64);
        let playing = drive.app.transport_state();
        assert!(playing.playing && playing.ticks > 0.0);
        record_test_take(&mut drive, &files);
        drive.tap(KeyCode::F(6), M::NONE);

        press_recording_stop(&mut drive, keyboard);
        press_recording_stop(&mut drive, keyboard);
        assert_eq!(drive.app.transport_state(), playing);
        assert!(drive.app.recording.is_some());
        assert!(drive.app.browser.in_hand.is_none());
        if !keyboard {
            assert!(line(&drive).ends_with("Saving after A1 pauses"));
        }

        settle(&mut drive);
        drive.app.flush_audio();
        let paused = drive.app.transport_state();
        assert!(!paused.playing);
        assert_eq!(paused.ticks, playing.ticks, "keyboard={keyboard}");
        assert_eq!(
            hound::WavReader::open(take_path(&drive))
                .unwrap()
                .duration(),
            512
        );
    }
}

#[test]
fn finishing_a_take_clears_its_pending_stop_before_the_next_take() {
    let files = TransitionFiles::new();
    let mut drive = a1_drive();
    button(&mut drive, PLAY);
    settle(&mut drive);
    record_test_take(&mut drive, &files);

    press_recording_stop(&mut drive, true);
    press_recording_stop(&mut drive, true);
    assert!(drive.app.transport_state().playing);
    drive.tap(KeyCode::Char('t'), M::CONTROL);
    let first_take = take_path(&drive).to_owned();
    record_test_take(&mut drive, &files);

    settle(&mut drive);
    drive.app.flush_audio();
    assert!(!drive.app.transport_state().playing);
    assert!(
        drive.app.recording.is_some(),
        "the new take keeps recording"
    );
    stop_recording(&mut drive, true);
    assert_ne!(take_path(&drive), first_take);
}

/// Scenario "STOP handles preview A1 and capture in order" (recording).
#[test]
fn stop_handles_preview_a1_and_capture_in_order() {
    let files = TransitionFiles::new();
    for keyboard in [false, true] {
        let mut drive = a1_drive();
        drive.load_pad(0, tone(), "source");
        button(&mut drive, PLAY);
        settle(&mut drive);
        assert!(drive.app.transport_state().playing);
        record_test_take(&mut drive, &files);
        drive.tap(KeyCode::F(3), M::NONE);
        button(&mut drive, PLAY);
        settle(&mut drive);
        assert!(drive.app.preview_frame().is_some());
        assert!(line(&drive).ends_with("STOP stop preview"));

        stop_recording(&mut drive, keyboard);
        assert!(drive.app.preview_frame().is_none());
        assert!(drive.app.transport_state().playing);
        assert!(drive.app.recording.is_some());

        stop_recording(&mut drive, keyboard);
        assert!(!drive.app.transport_state().playing);
        assert!(drive.app.recording.is_some());

        stop_recording(&mut drive, keyboard);
        assert!(take_path(&drive).is_file());
    }
}

/// Scenario "The output take distinguishes ordinary STOP and Panic" (screen-help).
#[test]
fn the_output_take_distinguishes_ordinary_stop_and_panic() {
    let files = TransitionFiles::new();
    let mut drive = a1_drive();
    drive.load_pad(0, tone(), "source");
    button(&mut drive, PLAY);
    settle(&mut drive);
    record_test_take(&mut drive, &files);
    drive.tap(KeyCode::F(3), M::NONE);
    button(&mut drive, PLAY);
    settle(&mut drive);
    assert!(drive.app.preview_frame().is_some());
    let text_at_both_sizes = |drive: &mut Drive, now, expected: &str| {
        for (w, h) in [(80, 26), (120, 40)] {
            let text = strip_rows_at(drive, w, h, now, None).join("\n");
            assert!(text.contains(expected), "{text}");
        }
    };
    text_at_both_sizes(&mut drive, Instant::now(), "STOP stop preview");
    stop_recording(&mut drive, false);
    text_at_both_sizes(&mut drive, Instant::now(), "STOP pause A1");
    press_recording_stop(&mut drive, false);
    text_at_both_sizes(&mut drive, Instant::now(), "STOP end rec");
    hold(&mut drive, true);
    let now = Instant::now();
    text_at_both_sizes(&mut drive, now, "STOP twice · stop all sound and save");
    stop_at(&mut drive, SMC, now, 127);
    assert!(drive.app.recording.is_some());
    text_at_both_sizes(&mut drive, now, "STOP all sound + save · PAD BANK up: no");
    stop_at(&mut drive, SMC, now, 0);
    stop_at(
        &mut drive,
        SMC,
        now + std::time::Duration::from_millis(100),
        127,
    );
    settle(&mut drive);
    assert!(take_path(&drive).is_file());
}

/// Scenario "Saving the take cancels the pending preview" (transport).
#[test]
fn saving_the_take_cancels_the_pending_preview() {
    let files = TransitionFiles::new();
    for keyboard in [false, true] {
        let mut drive = hold_drive();
        drive.app.browser = browser::Browser::new(Some(files.0.clone()));
        drive.tap(KeyCode::F(6), M::NONE);
        drive.app.browser.selected = drive
            .app
            .browser
            .entries
            .iter()
            .position(|entry| entry.name == "tone.wav")
            .unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let (_reply_tx, reply_rx) = std::sync::mpsc::channel();
        drive.app.loader = Some((tx, reply_rx));
        button(&mut drive, PLAY);
        let load = rx.try_recv().unwrap();
        assert!(drive.app.preview_frame().is_none());
        assert!(!drive.app.transport_state().playing);
        record_test_take(&mut drive, &files);

        stop_recording(&mut drive, keyboard);
        assert!(take_path(&drive).is_file());
        drive.app.loader_reply(loader::Reply::Loaded {
            pad: PREVIEW,
            generation: load.generation,
            path: load.path,
            sound: tone(),
        });
        assert!(drive.app.preview.is_none());
        assert!(
            !drive
                .frame()
                .ui
                .iter()
                .any(|command| matches!(command, Command::Preview { sound: Some(_), .. }))
        );
    }
}

/// Scenario "The recording hint names one stop control" (recording).
#[test]
fn the_recording_hint_names_one_stop_control() {
    let mut drive = hold_drive();
    turn(&mut drive, 37, 65); // An SMC-PAD input.
    recording(&mut drive);
    let rows = strip_rows(&mut drive, 80, 26);
    let screen = rows.join("\n");
    assert!(screen.contains("STOP end rec"), "{screen}");
    assert!(!screen.contains("Ctrl+T"), "{screen}");
    let status = drive.app.notice_at(Instant::now()).unwrap();
    assert!(status.ends_with("STOP end rec"), "{status}");
}

/// With PAD BANK off, the idle line says how the commands show (F36).
#[test]
fn pad_bank_off_names_the_first_hit() {
    let mut drive = smc_drive();
    let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
    assert_eq!(strip.mode, None);
    assert_eq!(strip.idle, "Pad bank 2 · hit pad for commands");
    drive.app.midi_gestures.smc_pad_bank_opens_panel = true;
    drive.frame();
    let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
    assert_eq!(strip.idle, "PAD BANK hold · PLAY play · STOP stop");
    drive.midi().recorded_smc_failure();
    drive.frame();
    let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
    assert_eq!(strip.idle, "Pad bank 2 · hit pad for commands");
}

/// Scenario "Panel entry and editor close follow the available route".
#[test]
fn panel_entry_and_editor_close_follow_the_available_route() {
    for (screen, hold_unavailable) in [
        (Screen::Pads, false),
        (Screen::Chop, false),
        (Screen::Pads, true),
        (Screen::Chop, true),
    ] {
        let mut drive = smc_drive();
        if hold_unavailable {
            drive.app.midi_gestures.smc_pad_bank_opens_panel = true;
            drive.midi().set_pad_bank_shortcut(true);
            drive.midi().recorded_smc_failure();
            drive.frame();
        }
        match screen {
            Screen::Pads => drive.load_pad(0, tone(), "kick"),
            Screen::Chop => drive.prepare_chop(tone(), 4),
            _ => unreachable!(),
        }
        drive.frame();
        let strip = drive.app.smc_knob_strip(Instant::now()).unwrap();
        assert_eq!(strip.idle, "Pad bank 2 · hit pad for commands");

        drive.tap(KeyCode::Enter, M::NONE);
        assert!(drive.app.edit, "{screen:?}");
        assert!(line(&drive).ends_with("Esc close"));
        button(&mut drive, RIGHT);
        for (width, height) in [(80, 26), (120, 40)] {
            let shown = strip_rows(&mut drive, width, height).join("\n");
            assert!(shown.contains("Pad bank 2 · P1 twice to close"), "{shown}");
        }

        cell(&mut drive, panel_note(13));
        assert!(drive.app.panel.visible() && drive.app.edit);
        assert!(line(&drive).ends_with(" · P1 close"));
        cell(&mut drive, panel_note(13));
        assert!(!drive.app.edit);
        assert_eq!(drive.app.screen, screen);
    }
}

fn assert_mode_controls(drive: &mut Drive, controls: &[&str]) {
    for (width, height) in [(80, 26), (120, 40)] {
        let rows = strip_rows(drive, width, height);
        assert!(
            rows.iter()
                .any(|row| controls.iter().all(|control| row.contains(control))),
            "{width}x{height} {controls:?}\n{}",
            rows.join("\n")
        );
    }
}

/// Scenario "Assign hints name the active panel route" (screen-help).
#[test]
fn assign_hints_name_the_active_panel_route() {
    for (can_hold, failed_hold) in [(true, false), (false, false), (false, true)] {
        let mut drive = if can_hold { hold_drive() } else { smc_drive() };
        if failed_hold {
            drive.app.midi_gestures.smc_pad_bank_opens_panel = true;
            drive.midi().set_pad_bank_shortcut(true);
            drive.midi().recorded_smc_failure();
            drive.frame();
        }
        drive.prepare_chop(tone(), 4);
        drive.tap(KeyCode::Char('p'), M::NONE);
        assert!(!drive.app.panel.visible());
        // by hand has nothing to apply (222)
        assert_mode_controls(&mut drive, &["ASSIGN", "Esc place off"]);
        drive.tap(KeyCode::Tab, M::NONE);
        assert_mode_controls(&mut drive, &["ASSIGN", "Enter apply", "Esc cancel"]);

        button(&mut drive, RIGHT);
        if can_hold {
            assert_mode_controls(&mut drive, &["ASSIGN", "PAD BANK", "4 apply", "1 cancel"]);
            hold(&mut drive, true);
        } else {
            assert_mode_controls(
                &mut drive,
                &["ASSIGN", "Pad B2", "P4×2 apply", "P1×2 cancel"],
            );
            cell(&mut drive, panel_note(13));
            assert!(drive.app.plan.is_some(), "the first press only reveals");
        }
        assert_mode_controls(&mut drive, &["ASSIGN", "P4 apply", "P1 cancel"]);
        cell(&mut drive, panel_note(13));
        assert!(drive.app.plan.is_none());
        assert!(drive.app.pads.link.iter().all(Option::is_none));
    }
}

/// Scenario "Assign menu names the way back to targets" (screen-help).
#[test]
fn assign_menu_names_the_way_back_to_targets() {
    let mut drive = hold_drive();
    drive.prepare_chop(tone(), 4);
    drive.tap(KeyCode::Char('p'), M::NONE);
    drive.bytes(SMC, &[0x99, 36, 100]);
    drive.bytes(SMC, &[0x89, 36, 0]);
    drive.frame();
    let targets = drive.app.plan.as_ref().unwrap().targets(4);
    assert_eq!(targets.len(), 1);
    hold(&mut drive, true);
    list_button(&mut drive, false);
    assert!(drive.app.panel.target_menu.is_none());
    assert_eq!(drive.app.pads.bank, 0);
    assert_eq!(drive.app.plan.as_ref().unwrap().targets(4), targets);
    assert_mode_controls(&mut drive, &["ASSIGN", "P1 place off"]);
    cell(&mut drive, panel_note(13));
    assert!(drive.app.plan.is_none());
    assert_eq!(drive.app.pads.link.iter().flatten().count(), 1);
}

/// Scenario "Exit save recovery line names its direct answers" (screen-help).
#[test]
fn exit_save_recovery_line_names_its_direct_answers() {
    let mut drive = hold_drive();
    turn(&mut drive, 37, 65); // An SMC-PAD input.
    drive.app.ask = Some(Ask::ExitRecovery {
        lines: vec!["Save failed".into()],
        offered_at: Instant::now(),
    });
    drive.frame();
    assert_mode_controls(&mut drive, &["ASK", "P4 retry save", "P1 back"]);
    assert!(!line(&drive).contains("PAD BANK"));
    drive.tap(KeyCode::Left, M::NONE);
    assert_mode_controls(&mut drive, &["ASK", "Enter retry save", "Esc back"]);
    hold(&mut drive, true);
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(panel.labels[12].as_deref(), Some("back"));
    assert_eq!(panel.labels[15].as_deref(), Some("retry save"));
}
