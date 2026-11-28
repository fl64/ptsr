//! MIDI binding controls and saves through the production input routes.

use super::*;

/// Scenario "A saved map cannot remove the recovery entry" (controller-reach).
#[test]
fn a_saved_map_cannot_remove_the_recovery_entry() {
    use input::{Group, midi::Key};
    for (hold_enabled, ready) in [(false, true), (true, true), (true, false)] {
        let mut drive = Drive::with_saved_bindings_and_smc(false, None, true);
        drive.app.midi_gestures.smc_pad_bank_opens_panel = hold_enabled;
        drive.midi().set_pad_bank_shortcut(hold_enabled);
        if ready {
            drive.midi().recorded_smc_setup();
        } else {
            drive.midi().recorded_smc_failure();
        }
        drive.frame();
        for (key, action) in [
            (Key::Cc(25), "none"),
            (Key::Cc(26), "none"),
            (Key::Cc(30), "none"),
            (Key::Note(55), "bank.next"),
        ] {
            learn::assign(
                &mut drive.app.learned,
                "SMC-PAD",
                Group::Global,
                key,
                action,
            );
        }
        drive.app.sync_learned("SMC-PAD", Group::Global);
        // The bottom-right physical P4 maps to the program's last pad.
        drive.load_pad(15, Arc::new(Sample::mono(vec![0.2; 256])), "P4");
        assert!(
            drive
                .app
                .smc_knob_strip(Instant::now())
                .unwrap()
                .midi_recovery
        );
        let map = drive.app.learned.clone();
        let played = cell(&mut drive, 39);
        assert!(
            played
                .commands()
                .iter()
                .any(|cmd| matches!(cmd, Command::PadPress { pad: 15, .. }))
        );
        drive.bytes(SMC, &[0x99, 55, 100]);
        let frame = drive.frame();
        assert!(matches!(drive.app.ask, Some(Ask::SmcRecovery(..))));
        assert_eq!(drive.app.pads.bank, 0);
        assert_eq!(drive.app.learned, map);
        assert!(
            frame
                .commands()
                .iter()
                .all(|cmd| !matches!(cmd, Command::PadPress { .. }))
        );
        for (w, h) in [(80, 26), (120, 40)] {
            let text = feedback::shared_feedback_rows(&mut drive, w, h, Instant::now()).join("\n");
            assert!(text.contains("MIDI recovery"), "{text}");
            assert!(
                text.contains("P1: keep") && text.contains("P4: reset"),
                "{text}"
            );
        }
    }
}

/// Scenario "Recovery keeps the map until a new press" (controller-reach).
#[test]
fn recovery_keeps_the_map_until_a_new_press() {
    const OTHER: &str = "SINCO SMC-PAD-Master 29:1";
    let files = TransitionFiles::new();
    let mut drive = smc_drive();
    drive.midi().recorded_connect(OTHER);
    drive.frame();
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Global,
        input::midi::Key::Cc(88),
        "bank.next",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Global);
    let (path, blocked, before) = blocked_save(&mut drive, &files);
    let map = drive.app.learned.clone();
    let press = |drive: &mut Drive, port, note| {
        drive.bytes(port, &[0x99, note, 100]);
        drive.frame();
    };
    press(&mut drive, SMC, 55);
    for (port, note) in [(SMC, 55), (SMC, 39), (OTHER, 52), (OTHER, 55)] {
        press(&mut drive, port, note);
        assert!(matches!(drive.app.ask, Some(Ask::SmcRecovery(..))));
        assert_eq!(drive.app.learned, map);
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    drive.bytes(SMC, &[0x89, 55, 0]);
    drive.frame();
    cell(&mut drive, 39);
    assert_eq!(drive.last_notice().level, Level::Error);
    assert!(matches!(drive.app.ask, Some(Ask::SmcRecovery(..))));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    cell(&mut drive, 36);
    assert!(drive.app.ask.is_none());
    assert_eq!(drive.app.screen, Screen::Pads);
    assert_eq!(drive.app.learned, map);
    cell(&mut drive, 55);
    drive.midi().recorded_disconnect(SMC);
    drive.frame();
    assert!(drive.app.ask.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    drive.midi().recorded_connect(SMC);
    drive.frame();
    cell(&mut drive, 55);
    std::fs::remove_dir(blocked).unwrap();
    cell(&mut drive, 55);
    assert!(drive.app.ask.is_none());
    assert_eq!(config::load_from(&path).config.midi, drive.app.learned);
    assert_ne!(drive.app.learned["SMC-PAD"], map["SMC-PAD"]);
    assert_eq!(drive.app.learned["X-Session Pro"], map["X-Session Pro"]);
}

/// Scenario "Other modes keep the meaning of P4" (controller-reach).
#[test]
fn other_modes_keep_the_meaning_of_p4() {
    let mut drive = smc_drive();
    drive.app.ask = Some(Ask::ResetPads {
        pads: vec![0],
        lines: vec!["Reset?".into()],
    });
    drive.frame();
    cell(&mut drive, 55);
    assert!(drive.app.ask.is_none());
    cell(&mut drive, 55);
    assert!(matches!(drive.app.ask, Some(Ask::SmcRecovery(..))));
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(drive.app.ask.is_none());

    let files = TransitionFiles::new();
    let mut drive = project_drive(&files);
    drive.tap(KeyCode::Char('p'), M::CONTROL);
    turn(&mut drive, 30, 65);
    cell(&mut drive, 55);
    assert!(drive.app.ask.is_none());
    assert!(drive.app.project_picker.is_none());
    assert_eq!(drive.app.project.as_ref().unwrap().name, "B");

    let source = Arc::new(Sample::mono(vec![0.2; 4_800]));
    let mut drive = reach_drive_from(hold_drive(), panel::View::Chop, source);
    labelled_cell(&mut drive, panel::View::Chop, "put on pads");
    cell(&mut drive, 49);
    assert!(drive.app.plan.is_some());
    hold(&mut drive, true);
    cell(&mut drive, 55);
    assert!(drive.app.ask.is_none());
    assert!(drive.app.plan.is_none());
    assert!(drive.app.pads.link[1].is_some());
}

/// Scenario "Recovery opens the editor without resetting bindings" (controller-reach).
#[test]
fn recovery_opens_the_editor_without_resetting_bindings() {
    let files = TransitionFiles::new();
    let mut drive = reach_drive_from(
        hold_drive(),
        panel::View::Pattern,
        Arc::new(Sample::mono(vec![0.2; 256])),
    );
    let path = files.0.join("config.toml");
    drive.app.user_path = Some(path.clone());
    drive.app.save_midi();
    let before = std::fs::read(&path).unwrap();
    drive.app.pattern_view.browse_cell = Some(17);
    drive.app.pads.bank = 2;
    drive.app.pads.selected = 3;
    drive.frame();

    cell(&mut drive, 55);
    assert!(matches!(drive.app.ask, Some(Ask::SmcRecovery(..))));
    cell(&mut drive, 40);
    assert!(drive.app.ask.is_none());
    assert_eq!(drive.app.screen, Screen::Settings);
    assert_eq!(drive.app.settings_tab, 2);
    assert!(drive.app.help_overlay.controller.editor.is_some());
    assert_eq!(std::fs::read(&path).unwrap(), before);

    drive.tap(KeyCode::F(1), M::NONE);
    cell(&mut drive, 52);
    assert!(!drive.app.help_open);
    assert_eq!(drive.app.screen, Screen::Settings);
    cell(&mut drive, 36);
    assert_eq!(drive.app.screen, Screen::Pads);
    assert!(drive.app.pattern_view.overview);
    assert_eq!(drive.app.pattern_view.browse_cell, Some(17));
    assert_eq!((drive.app.pads.bank, drive.app.pads.selected), (2, 3));
    assert_eq!(std::fs::read(&path).unwrap(), before);

    for disconnect in [false, true] {
        cell(&mut drive, 55);
        cell(&mut drive, 56);
        assert_eq!(drive.app.screen, Screen::Settings);
        if disconnect {
            drive.midi().recorded_disconnect(SMC);
            drive.frame();
        } else {
            drive.tap(KeyCode::Esc, M::NONE);
        }
        assert!(drive.app.help_overlay.controller.editor.is_none());
        assert!(drive.app.pattern_view.overview);
        assert_eq!(drive.app.pattern_view.browse_cell, Some(17));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}

/// Scenario "Fixed editor controls work with remapped arrows and pads" (controller-reach).
#[test]
fn fixed_editor_controls_work_with_remapped_arrows_and_pads() {
    use input::{Group, midi::Key};
    const OTHER: &str = "SINCO SMC-PAD-Master 29:1";
    let mut drive = smc_drive();
    drive.midi().recorded_connect(OTHER);
    drive.midi().recorded_smc_failure();
    drive.frame();
    for key in [Key::Note(52), Key::Note(56), Key::Cc(25), Key::Cc(26)] {
        learn::assign(
            &mut drive.app.learned,
            "SMC-PAD",
            Group::Settings,
            key,
            "bank.next",
        );
    }
    drive.app.sync_learned("SMC-PAD", Group::Settings);
    cell(&mut drive, 55);
    cell(&mut drive, 56);
    let row = drive.app.midi_row;
    assert_eq!(drive.app.screen, Screen::Settings);
    drive.bytes(OTHER, &[0xB0, 26, 127]);
    drive.frame();
    assert_eq!(drive.app.midi_row, row);
    drive.bytes(SMC, &[0xB0, 26, 127]);
    drive.frame();
    assert_eq!(drive.app.midi_row, row + 1);
    drive.bytes(SMC, &[0xB0, 26, 127]);
    drive.frame();
    assert_eq!(drive.app.midi_row, row + 1);
    drive.bytes(SMC, &[0xB0, 26, 0]);
    list_button(&mut drive, false);
    assert_eq!(drive.app.midi_row, row);
    assert!(drive.app.midi_open.contains(&Group::Pads));
    cell(&mut drive, 56);
    assert!(!drive.app.midi_open.contains(&Group::Pads));
    cell(&mut drive, 40);
    assert!(drive.app.midi_open.contains(&Group::Pads));
    hold(&mut drive, false);
    for (w, h) in [(80, 26), (120, 40)] {
        let text = settings_editor_screen(&drive, w, h);
        for words in ["MIDI editor", "LEFT/RIGHT rows", "P5 groups", "P1 back"] {
            assert!(text.contains(words), "{text}");
        }
    }
    cell(&mut drive, 52);
    assert_eq!(drive.app.screen, Screen::Pads);
    list_button(&mut drive, true);
    assert_eq!(
        drive.app.pads.bank, 1,
        "arrows keep their route outside the editor"
    );
}

fn settings_editor_screen(drive: &Drive, width: u16, height: u16) -> String {
    use ratatui::{Terminal, backend::TestBackend};
    let app = &drive.app;
    let learning = app.learning_line();
    let rows = app.midi_screen();
    let settings = tui::Screen::Settings(tui::Settings {
        row: 0,
        output: None,
        output_missing: None,
        input: None,
        input_missing: None,
        input_level: 0.0,
        buffer_size: 128,
        buffer_choice: 128,
        click_level: 0,
        click_encoder: false,
        graphics: false,
        routing: false,
        backend_jack: false,
        tab: app.settings_tab,
        midi_devices: &[],
        input_log: &[],
        midi_rows: &rows,
        midi_row: app.midi_row,
        learning: learning.as_deref(),
        paths: None,
        picker: None,
    });
    let status = tui::Status {
        badges: Vec::new(),
        save: app.save_status(),
        backend: None,
        recording: false,
        buffer_size: 128,
        sample_rate: 48_000,
        load_peak: 0.0,
        xruns: 0,
        master_db: 0,
        meters: ([-60.0; 2], [-60.0; 2], None, false),
        notice: None,
        no_releases: false,
        project: None,
    };
    let help = tui::Help {
        groups: &[],
        hint: None,
        full: None,
        question: None,
        learn: None,
    };
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            tui::draw_feedback(frame, &status, &settings, &help, &Default::default(), None)
        })
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn blocked_save(drive: &mut Drive, files: &TransitionFiles) -> (PathBuf, PathBuf, Vec<u8>) {
    let path = files.0.join("config.toml");
    drive.app.user_path = Some(path.clone());
    drive.app.save_midi();
    let before = std::fs::read(&path).unwrap();
    let blocked = path.with_extension("toml.tmp");
    std::fs::create_dir(&blocked).unwrap();
    (path, blocked, before)
}

/// Scenario "Failed binding save keeps the active map" (midi-learn).
#[test]
fn failed_binding_save_keeps_the_active_map() {
    let select =
        |row: &MidiListRow| matches!(row, MidiListRow::Action { info } if info.name == "bank.next");
    let files = TransitionFiles::new();
    let mut drive = midi_tab_drive(select);
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Global,
        input::midi::Key::Cc(88),
        "bank.prev",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Global);
    let (path, blocked, before) = blocked_save(&mut drive, &files);
    let map = drive.app.learned.clone();
    let enter = |drive: &mut Drive| drive.tap(KeyCode::Enter, M::NONE);
    let control = |drive: &mut Drive| {
        drive.bytes(SMC, &[0xb0, 88, 127]);
        drive.bytes(SMC, &[0xb0, 88, 0]);
        drive.frame();
    };
    for cancel in [true, false] {
        enter(&mut drive);
        assert!(drive.app.learning.is_some(), "the binding row opens");
        control(&mut drive);
        assert!(drive.app.midi_binding_pending());
        enter(&mut drive);
        assert_eq!(drive.app.learned, map);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(drive.last_notice().level, Level::Error);
        assert!(drive.app.midi_binding_pending());
        if cancel {
            drive.tap(KeyCode::Esc, M::NONE);
            assert!(drive.app.learning.is_none());
            drive.tap(KeyCode::F(12), M::NONE);
            list_button(&mut drive, true);
            assert_eq!(drive.app.pads.bank, 1);
            control(&mut drive);
            assert_eq!(drive.app.pads.bank, 0, "the old binding still acts");
            drive.tap(KeyCode::F(12), M::NONE);
            let group = drive
                .app
                .midi_list()
                .iter()
                .position(|row| {
                    matches!(
                        row,
                        MidiListRow::Group {
                            group: input::Group::Global
                        }
                    )
                })
                .unwrap();
            let move_to = |drive: &mut Drive, row| {
                let from = drive.app.midi_row;
                let key = if from < row {
                    KeyCode::Down
                } else {
                    KeyCode::Up
                };
                for _ in 0..from.abs_diff(row) {
                    drive.tap(key, M::NONE);
                }
                assert_eq!(drive.app.midi_row, row);
            };
            move_to(&mut drive, group);
            enter(&mut drive);
            let row = drive.app.midi_list().iter().position(select).unwrap();
            move_to(&mut drive, row);
        }
    }
    std::fs::remove_dir(blocked).unwrap();
    enter(&mut drive);
    assert!(drive.app.learning.is_none());
    drive.tap(KeyCode::F(12), M::NONE);
    control(&mut drive);
    assert_eq!(drive.app.pads.bank, 1, "the new binding acts after retry");
    assert_eq!(config::load_from(&path).config.midi, drive.app.learned);
}

/// Scenario "Failed reset keeps the map and device record" (midi-learn).
#[test]
fn failed_reset_keeps_the_map_and_device_record() {
    let files = TransitionFiles::new();
    let select =
        |row: &MidiListRow| matches!(row, MidiListRow::Reset { name, .. } if name == "SMC-PAD");
    let mut drive = midi_tab_drive(select);
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Global,
        input::midi::Key::Cc(88),
        "bank.next",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Global);
    let (path, blocked, before) = blocked_save(&mut drive, &files);
    let map = drive.app.learned.clone();
    let seeded = drive.app.seeded.clone();
    let enter = |drive: &mut Drive| drive.tap(KeyCode::Enter, M::NONE);
    enter(&mut drive);
    enter(&mut drive);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(drive.app.learned, map);
    assert_eq!(drive.app.seeded, seeded);
    assert_eq!(drive.last_notice().level, Level::Error);
    assert!(drive.app.ask.is_some());
    std::fs::remove_dir(blocked).unwrap();
    enter(&mut drive);
    assert!(drive.app.ask.is_none());
    let saved = config::load_from(&path).config;
    assert_eq!(saved.midi, drive.app.learned);
    assert_eq!(saved.devices.seeded, seeded);
    assert_ne!(saved.midi["SMC-PAD"], map["SMC-PAD"]);
    assert_eq!(saved.midi["X-Session Pro"], map["X-Session Pro"]);
}

/// A failed step must not advance the run or lose a saved step.
#[test]
fn failed_binding_step_keeps_earlier_run_steps() {
    let files = TransitionFiles::new();
    let mut drive = midi_tab_drive(|row| {
        matches!(
            row,
            MidiListRow::Set {
                name: "pads 1–16",
                ..
            }
        )
    });
    let path = files.0.join("config.toml");
    drive.app.user_path = Some(path.clone());
    let enter = |drive: &mut Drive| drive.tap(KeyCode::Enter, M::NONE);
    enter(&mut drive);
    let step = |drive: &mut Drive, cc| {
        drive.bytes(SMC, &[0xb0, cc, 127]);
        drive.bytes(SMC, &[0xb0, cc, 0]);
        drive.frame();
        assert!(drive.app.midi_binding_pending());
        enter(drive);
    };
    step(&mut drive, 88);
    let at = drive.app.midi_run.as_ref().unwrap().at;
    let before = std::fs::read(&path).unwrap();
    let blocked = path.with_extension("toml.tmp");
    std::fs::create_dir(&blocked).unwrap();
    step(&mut drive, 89);
    let pending = drive.app.midi_run.as_ref().unwrap();
    assert_eq!(pending.at, at);
    assert!(pending.learner.pending.is_some());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir(blocked).unwrap();
    enter(&mut drive);
    assert_eq!(drive.app.midi_run.as_ref().unwrap().at, at + 1);
    let saved = config::load_from(&path).config;
    assert_eq!(saved.midi, drive.app.learned);
    for cc in [88, 89] {
        assert!(saved.midi["SMC-PAD"]["global"].contains_key(&format!("cc {cc}")));
    }
}

/// Scenario "Binding changes are keyboard only" (controller-reach).
#[test]
fn binding_changes_are_keyboard_only() {
    use panel::View;
    // No panel view shows a binding change: the screens view and every action view.
    let mut state = panel::State::default();
    let views = [
        View::Pads,
        View::PadEdit,
        View::Pattern,
        View::Files,
        View::Chop,
        View::ChopEdit,
        View::Fx,
        View::Settings,
    ];
    for page in [-1, 1] {
        state.move_view(page);
        for view in views {
            for cell in 1..=16 {
                let label = state.label(view, cell).unwrap_or_default();
                assert!(
                    !matches!(label, "learn" | "learn control" | "forget control"),
                    "{view:?} cell {cell} shows {label}"
                );
            }
        }
    }

    // From the SMC-PAD, choose refuses each binding row: a learn, a run, a reset.
    let rows: [fn(&learn::MidiListRow) -> bool; 3] = [
        |row| matches!(row, learn::MidiListRow::Action { .. }),
        |row| matches!(row, learn::MidiListRow::Set { .. }),
        |row| matches!(row, learn::MidiListRow::Reset { .. }),
    ];
    for pick in rows {
        let mut drive = midi_tab_drive(pick);
        labelled_cell(&mut drive, View::Settings, "choose");
        assert!(drive.app.ask.is_none() && drive.app.learning.is_none());
        assert!(drive.app.midi_run.is_none());
        assert_eq!(
            drive.last_notice().text,
            "Bindings: keyboard only (F10, Enter)"
        );
        // The keyboard keeps the same row: Enter learns, runs or asks.
        drive.tap(KeyCode::Enter, M::NONE);
        assert!(
            drive.app.learning.is_some() || drive.app.midi_run.is_some() || drive.app.ask.is_some(),
            "Enter acts on the row"
        );
    }

    // F10 Learn opens from the keyboard on a work screen.
    let mut drive = hold_drive();
    drive.tap(KeyCode::F(10), M::NONE);
    assert!(drive.app.screen_learn.is_some());
}

/// Scenario "The controller can cancel a binding but cannot save it" (midi-learn).
#[test]
fn the_controller_can_cancel_a_binding_but_cannot_save_it() {
    let files = TransitionFiles::new();
    let path = files.0.join("config.toml");
    std::fs::write(&path, "[midi]\n").unwrap();
    let select =
        |row: &MidiListRow| matches!(row, MidiListRow::Action { info } if info.name == "bank.next");
    let mut drive = midi_tab_drive(select);
    drive.app.user_path = Some(path.clone());
    drive.midi().recorded_connect(SMC);
    drive.frame();
    let original = std::fs::read_to_string(&path).unwrap();
    drive.app.midi_row = drive.app.midi_list().iter().position(select).unwrap();
    drive.tap(KeyCode::Enter, M::NONE);
    let control = |drive: &mut Drive| {
        drive.bytes(SMC, &[0xb0, 88, 127]);
        drive.bytes(SMC, &[0xb0, 88, 0]);
        drive.frame();
        assert!(drive.app.midi_binding_pending());
    };
    control(&mut drive);
    for p4 in [39, 55] {
        cell(&mut drive, p4);
        assert!(drive.app.midi_binding_pending());
        assert_eq!(drive.last_notice().text, dispatch::BINDINGS_BY_KEYS);
        assert!(std::fs::read_to_string(&path).unwrap() == original);
    }
    cell(&mut drive, 52);
    assert!(drive.app.learning.is_none());
    assert!(std::fs::read_to_string(&path).unwrap() == original);

    drive.tap(KeyCode::Enter, M::NONE);
    control(&mut drive);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.learning.is_none());
    let saved = std::fs::read_to_string(&path).unwrap();
    assert_ne!(saved, original);
    let mut reconnected = Drive::with_saved_bindings_and_smc(false, Some(&path), true);
    reconnected.midi().recorded_connect(SMC);
    reconnected.frame();
    let map = learn::group_bindings(&reconnected.app.learned, "SMC-PAD", input::Group::Global);
    assert_eq!(
        map.get(&input::midi::Key::Cc(88)).unwrap().primary(),
        "bank.next"
    );

    for question in ["reset", "layout", "forget"] {
        let mut drive = midi_tab_drive(|row| matches!(row, MidiListRow::Reset { .. }));
        let path = files.0.join(format!("{question}.toml"));
        std::fs::write(&path, &saved).unwrap();
        drive.app.user_path = Some(path.clone());
        drive.midi().recorded_connect(SMC);
        drive.frame();
        let original = std::fs::read_to_string(&path).unwrap();
        match question {
            "reset" => {
                drive.tap(KeyCode::Enter, M::NONE);
            }
            "layout" => {
                learn::assign(
                    &mut drive.app.learned,
                    "SMC-PAD",
                    input::Group::Global,
                    input::midi::Key::Cc(30),
                    "projects.scroll",
                );
                drive.app.ask_smc_layout(None);
                drive.frame();
            }
            _ => {
                drive.app.ask_destroy(
                    crate::destroy::Act::Forget,
                    "Forget the control?".into(),
                    "it",
                );
                drive.frame();
            }
        }
        assert!(
            drive
                .app
                .ask
                .as_ref()
                .is_some_and(Ask::changes_midi_binding),
            "{question}"
        );
        let before = drive.app.learned.clone();
        for p4 in [39, 55] {
            cell(&mut drive, p4);
            assert!(drive.app.ask.is_some(), "{question}");
            let text = drive
                .app
                .question_view(&drive.keymap)
                .unwrap()
                .answers
                .join(" ");
            assert!(
                text.contains("Enter") && text.contains("P1") && !text.contains("P4"),
                "{text}"
            );
            assert_eq!(drive.app.learned, before, "{question}");
            assert!(
                std::fs::read_to_string(&path).unwrap() == original,
                "{question} changed the file"
            );
        }
        cell(&mut drive, 52);
        assert!(drive.app.ask.is_none());
        assert_eq!(drive.app.learned, before, "{question}");
    }
}
