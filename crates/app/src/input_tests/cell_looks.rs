//! Change 138: bright, orange, grey and empty panel cells.

use super::*;

fn looks(drive: &Drive) -> tui::CommandPanel {
    drive.app.panel_snapshot().unwrap()
}

/// The index of a shipped label in the snapshot of `view`.
fn at(view: panel::View, label: &str) -> usize {
    usize::from(slot_of(view, label) - 1)
}

/// Scenario "Setup keeps Settings open on a second selection" (command-panel).
#[test]
fn setup_keeps_settings_open_on_a_second_selection() {
    let mut drive = hold_drive();
    for selection in 0..2 {
        hold(&mut drive, true);
        list_button(&mut drive, false);
        assert_eq!(looks(&drive).labels[4].as_deref(), Some("settings"));
        cell(&mut drive, panel_note(5));
        assert_eq!(drive.app.screen, Screen::Settings);
        assert_eq!(looks(&drive).labels[8].as_deref(), Some("selected row"));
        hold(&mut drive, false);
        if selection == 0 {
            for _ in 0..3 {
                drive.tap(KeyCode::Tab, M::NONE);
            }
        }
        assert_eq!(drive.app.settings_tab, 3);
    }
    drive.tap(KeyCode::F(12), M::NONE);
    assert_eq!(drive.app.screen, Screen::Pads);
}

/// Scenario "Settings Choose is dim on Audio and Input" (command-panel).
#[test]
fn settings_choose_is_dim_on_audio_and_input() {
    use panel::View::Settings;
    for (width, height) in [(80, 26), (120, 40)] {
        let files = TransitionFiles::new();
        let mut drive = hold_drive();
        drive.app.paths.projects = files.0.clone();
        screens_cell(&mut drive, 5);
        assert_eq!(drive.app.screen, Screen::Settings);
        let slot = slot_of(Settings, "selected row");
        let check_help = |drive: &mut Drive, unavailable| {
            drive.app.resize_help(width, height);
            screens_cell(drive, 6);
            let keys = full_help(&drive.keymap, drive.app.screen, true);
            drive.app.prepare_key_help(&drive.keymap, &keys, None);
            let view = drive.app.help_overlay.controller_view.as_ref().unwrap();
            let tui::ControllerBody::Drawing { rows, .. } = &view.body else {
                panic!("expected the SMC-PAD drawing");
            };
            let choose = rows
                .iter()
                .flatten()
                .flatten()
                .find(|c| c.name == "PB5")
                .unwrap();
            assert_eq!(choose.free, unavailable);
            assert!(choose.label.contains("selected"), "{}", choose.label);
            let screen = f1_message_screen(drive, width, height).join("\n");
            assert!(screen.contains("[select"), "{screen}");
            exit_by_hold(drive);
        };
        for (tab, notice) in [
            (0, "Audio uses value controls, not Choose."),
            (1, "Input only shows MIDI activity."),
        ] {
            hold(&mut drive, true);
            let panel = looks(&drive);
            assert_eq!(
                panel.labels[usize::from(slot - 1)].as_deref(),
                Some("selected row")
            );
            assert!(panel.dim[usize::from(slot - 1)]);
            let row = drive.app.settings_row;
            let values = (
                drive.app.cfg.buffer_size,
                drive.app.cfg.click_level,
                drive.app.ui.graphics,
            );
            cell(&mut drive, panel_note(slot));
            assert_eq!(drive.last_notice().text, notice);
            assert_eq!((drive.app.settings_tab, drive.app.settings_row), (tab, row));
            assert_eq!(
                (
                    drive.app.cfg.buffer_size,
                    drive.app.cfg.click_level,
                    drive.app.ui.graphics
                ),
                values
            );
            hold(&mut drive, false);
            check_help(&mut drive, true);
            list_button(&mut drive, true);
        }
        assert_eq!(drive.app.settings_tab, 2);
        hold(&mut drive, true);
        assert!(!looks(&drive).dim[usize::from(slot - 1)]);
        hold(&mut drive, false);
        list_button(&mut drive, true);
        check_help(&mut drive, false);
        labelled_cell(&mut drive, Settings, "selected row");
        assert_eq!(drive.app.path_picker.as_ref().unwrap().at, files.0);
        exit_by_hold(&mut drive);
        assert!(drive.app.path_picker.is_none());

        drive.tap(KeyCode::Enter, M::NONE);
        assert!(drive.app.path_picker.is_some());
        drive.tap(KeyCode::Esc, M::NONE);
        assert!(drive.app.path_picker.is_none());
    }
}

/// Scenario "Settings help names Paths" (screen-help).
#[test]
fn settings_help_names_paths() {
    let mut drive = hold_drive();
    drive.tap(KeyCode::F(12), M::NONE);
    drive.tap(KeyCode::F(1), M::NONE);
    assert!(drive.app.help_open);
    let rows = drive.app.full_help_keys(&drive.keymap, true);
    assert!(rows.iter().any(|(keys, description)| {
        keys == "Tab" && description == "Switch tab: Audio / Input / MIDI / Paths"
    }));
}

fn tone() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.2; 48_000]))
}

/// Scenario "Pad cells on an empty pad are grey" (command-panel).
#[test]
fn pad_cells_on_an_empty_pad_are_grey() {
    use panel::View::{PadEdit, Pads};
    let mut drive = hold_drive();
    for loaded in [false, true] {
        if loaded {
            drive.load_pad(0, tone(), "kick");
            drive.frame();
        }
        hold(&mut drive, true);
        for (view, label, page) in [
            (Pads, "copy pad", 3),
            (PadEdit, "chop pad", 2),
            (Pads, "clear pad", 3),
        ] {
            panel_page(&mut drive, page);
            assert_eq!(looks(&drive).dim[at(view, label)], !loaded, "{label}");
        }
        panel_page(&mut drive, 2);
        assert!(!looks(&drive).dim[at(PadEdit, "tone")]);
        if !loaded {
            labelled_press(&mut drive, Pads, "copy pad");
            assert_eq!(
                drive.last_notice().text,
                "Copy what? This pad holds nothing."
            );
            assert!(drive.app.copy_in_hand.is_none());
            labelled_press(&mut drive, Pads, "clear pad");
            assert_eq!(drive.last_notice().text, "the pad is empty");
        }
        hold(&mut drive, false);
    }
}

/// Scenario "Load to pad on a folder is grey" (command-panel).
#[test]
fn load_to_pad_on_a_folder_is_grey() {
    use panel::View::Files;
    let mut drive = reach_drive_from(hold_drive(), Files, tone());
    drive.app.browser.dir = PathBuf::new();
    drive.app.browser.entries = vec![
        browser::Entry {
            name: "loops".into(),
            is_dir: true,
            favorite: None,
        },
        browser::Entry {
            name: "kick.wav".into(),
            is_dir: false,
            favorite: None,
        },
    ];
    drive.app.browser.selected = 0;
    drive.frame();
    hold(&mut drive, true);
    let panel = looks(&drive);
    for label in ["load to pad", "take file", "chop file"] {
        assert!(panel.dim[at(Files, label)], "{label} is grey on a folder");
    }
    let dir = drive.app.browser.dir.clone();
    labelled_press(&mut drive, Files, "load to pad");
    assert_eq!(drive.last_notice().text, "RIGHT opens the folder");
    assert_eq!(drive.app.browser.dir, dir, "the folder stays closed");
    assert_eq!(drive.app.screen, Screen::Files);
    drive.app.browser.selected = 1;
    drive.frame();
    let panel = looks(&drive);
    assert!(!panel.dim[at(Files, "load to pad")], "a file loads");
}

/// Scenario "Erase hits during the count-in is grey" (command-panel).
#[test]
fn erase_hits_during_the_count_in_is_grey() {
    use panel::View::Pattern;
    let mut drive = reach_drive_from(hold_drive(), Pattern, tone());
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
    // the pattern restoration completes before a recording can start
    for _ in 0..512 {
        use std::sync::atomic::Ordering::Acquire;
        drive.app.flush_audio();
        drive.render_blocks(1);
        drive.frame();
        if drive.app.pending_audio.is_empty()
            && drive.project.ready.load(Acquire) == drive.project.epoch.load(Acquire)
        {
            break;
        }
    }
    drive.app.screen = Screen::Pads;
    drive.app.pattern_view.overview = true;
    drive.frame();
    hold(&mut drive, true);
    assert!(!looks(&drive).dim[at(Pattern, "erase hits")], "A1 has hits");
    labelled_press(&mut drive, Pattern, "record");
    let mut count_in = false;
    for _ in 0..64 {
        drive.app.flush_audio();
        drive.render_blocks(1);
        drive.frame();
        if drive
            .app
            .pattern_record_state()
            .is_some_and(|s| s.phase == engine::capture::Phase::CountIn)
        {
            count_in = true;
            break;
        }
    }
    assert!(count_in, "the count-in runs");
    hold(&mut drive, true);
    let panel = looks(&drive);
    assert!(panel.dim[at(Pattern, "erase hits")]);
    panel_page(&mut drive, 2);
    assert!(looks(&drive).dim[at(Pattern, "step edit")]);
    labelled_press(&mut drive, Pattern, "erase hits");
    assert_eq!(drive.last_notice().text, "wait for the count-in");
    assert!(!drive.app.erase_pads);
    labelled_press(&mut drive, Pattern, "step edit");
    assert_eq!(drive.last_notice().text, "wait for the count-in");
    assert!(!drive.app.pattern_view.edit);
}

/// Scenario "P6 and F7 can add the first A1 step" (command-panel).
#[test]
fn p6_and_f7_can_add_the_first_a1_step() {
    use panel::View::Pattern;
    for keyboard in [false, true] {
        let mut drive = hold_drive();
        drive.tap(KeyCode::F(5), M::NONE);
        let toggle = |drive: &mut Drive| {
            if keyboard {
                drive.tap(KeyCode::F(7), M::NONE);
            } else {
                labelled_cell(drive, Pattern, "step edit");
            }
        };
        assert!(drive.app.pads.pattern.is_none());
        toggle(&mut drive);
        assert!(!drive.app.pattern_view.edit);
        assert!(drive.last_notice().text.starts_with("No A1"));

        drive.tap(KeyCode::Char('n'), M::ALT);
        drive.tap(KeyCode::Char('n'), M::ALT);
        assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
        hold(&mut drive, true);
        assert!(!looks(&drive).dim[at(Pattern, "step edit")]);
        hold(&mut drive, false);
        toggle(&mut drive);
        assert!(drive.app.pattern_view.edit);
        // pads = sounds adds a step without a pad sound; pads = steps sounds the row
        drive.tap(KeyCode::Tab, M::NONE);
        assert!(!drive.app.pattern_view.pads_steps);

        let frame = if keyboard {
            drive.tap(KeyCode::Char('1'), M::NONE)
        } else {
            cell(&mut drive, 48)
        };
        assert!(
            !frame
                .commands()
                .iter()
                .any(|command| matches!(command, Command::PadPress { .. }))
        );
        assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits.len(), 1);

        if keyboard {
            drive.tap(KeyCode::Char('z'), M::CONTROL);
        } else {
            action_cell(&mut drive, 14);
        }
        assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
        assert!(drive.app.pattern_view.edit);
    }
}

/// Scenario "A1 keeps the chosen step through edit and Undo".
/// Scenario "Editor entry keys keep the overview route".
#[test]
fn a1_keeps_the_chosen_step_through_edit_and_undo() {
    use panel::View::Pattern;
    for keyboard in [false, true] {
        let mut drive = hold_drive();
        drive.load_pad(0, tone(), "Kick");
        drive.app.pads.pattern = Some(session::PatternState {
            slot: "A1".into(),
            bars: 2,
            quantize: "1/8".into(),
            strength: 70,
            hits: Vec::new(),
        });
        drive.tap(KeyCode::F(5), M::NONE);
        if keyboard {
            let step = |drive: &mut Drive| drive.tap(KeyCode::Right, M::NONE);
            for _ in 0..15 {
                step(&mut drive);
            }
            assert_eq!(drive.app.pattern_overview(&drive.keymap).cursor, Some(15));
            drive.tap(KeyCode::F(1), M::NONE);
            step(&mut drive);
            assert_eq!(drive.app.pattern_overview(&drive.keymap).cursor, Some(15));
            drive.tap(KeyCode::F(1), M::NONE);
            step(&mut drive);
        } else {
            // RIGHT chooses the next bar.
            list_button(&mut drive, true);
        }
        for width in [80, 120] {
            let view = drive.app.pattern_overview_at(&drive.keymap, width);
            assert_eq!(view.cursor, Some(16));
            assert_eq!(view.total_cells, 32);
            assert_eq!(
                view.header,
                "Grid 1/16 · 16 per bar · Record quantize 1/8 70%"
            );
        }

        let hit = if keyboard {
            drive.tap(KeyCode::Enter, M::NONE);
            drive.tap(KeyCode::Char('1'), M::NONE)
        } else {
            labelled_cell(&mut drive, Pattern, "step edit");
            cell(&mut drive, 48)
        };
        assert!(drive.app.pattern_view.edit);
        assert_eq!(drive.app.pattern_view.cursor_cell, 16);
        // pads = steps: pad 1 is the first step of the page, and the new step sounds the
        // row once with the velocity of the hit
        let presses: Vec<_> = hit
            .commands()
            .iter()
            .filter_map(|command| match command {
                Command::PadPress { pad, velocity } => Some((*pad, *velocity)),
                _ => None,
            })
            .collect();
        let velocity = if keyboard {
            80.0 / 127.0
        } else {
            100.0 / 127.0
        };
        assert_eq!(presses, [(0, velocity)], "keyboard {keyboard}");
        let notice = drive.last_notice();
        assert!(notice.text.contains("step 17: added one hit"), "{notice:?}");
        assert!(notice.text.contains("Kick"), "{notice:?}");
        assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits[0][0], 3840);

        if keyboard {
            drive.tap(KeyCode::Char('z'), M::CONTROL);
            drive.tap(KeyCode::Esc, M::NONE);
        } else {
            action_cell(&mut drive, 14);
            action_cell(&mut drive, 13);
        }
        assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
        assert!(drive.app.pattern_view.overview);
        let overview = drive.app.pattern_overview(&drive.keymap);
        assert!(!overview.editing);
        assert_eq!(overview.cursor, Some(16));
        drive.tap(KeyCode::Up, M::ALT);
        drive.tap(KeyCode::Up, M::ALT);
        let finer = drive.app.pattern_overview(&drive.keymap);
        assert_eq!(finer.cursor, Some(32));
        assert_eq!(finer.total_cells, 64);
        assert!(finer.header.contains("Record quantize 1/8 70%"));
    }
}

/// Scenario "Undo with nothing to undo is grey" (command-panel).
#[test]
fn undo_with_nothing_to_undo_is_grey() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Chop, tone());
    hold(&mut drive, true);
    // device pad 2, the undo of the bottom row, is cell 14
    assert!(looks(&drive).dim[13], "nothing to undo on a fresh chop");
    cell(&mut drive, 53);
    assert_eq!(drive.last_notice().text, "nothing to undo");
    labelled_press(&mut drive, panel::View::Chop, "equal parts");
    assert!(!looks(&drive).dim[13], "a cut by parts can be undone");
}

/// Scenario "Grey, orange and empty cells look different" (screen-layout): the states
/// of real views; the drawing of each look is tested in `tui`.
#[test]
fn grey_orange_and_empty_cells_look_different() {
    use panel::View::{Chop, PadEdit, Pads};
    let mut drive = hold_drive();
    hold(&mut drive, true);
    panel_page(&mut drive, 3);
    let panel = looks(&drive);
    assert!(panel.dim[at(Pads, "copy pad")] && panel.warn[at(Pads, "clear pad")]);
    let mut drive = reach_drive_from(hold_drive(), PadEdit, tone());
    hold(&mut drive, true);
    let panel = looks(&drive);
    let empty = (0..12).find(|&i| panel.labels[i].is_none()).unwrap();
    assert!(
        !panel.dim[empty] && !panel.warn[empty],
        "a free cell has no look"
    );
    let mut drive = reach_drive_from(hold_drive(), Chop, tone());
    hold(&mut drive, true);
    let panel = looks(&drive);
    for label in ["equal parts", "cut by hits", "fewer hits"] {
        assert!(panel.warn[at(Chop, label)], "{label} is orange");
    }
    assert!(!panel.warn[at(Chop, "by hand")]);
    panel_page(&mut drive, 2);
    for label in ["cut here", "loop"] {
        assert!(!looks(&drive).warn[at(panel::View::ChopEdit, label)]);
    }
}

/// Scenario "Play range shows its state" (command-panel): the state follows a cell press
/// from the SMC-PAD and a key at once; the three lines are drawn in the screen tests.
#[test]
fn play_range_shows_its_state() {
    use panel::View::ChopEdit;
    let mut drive = reach_drive_from(hold_drive(), ChopEdit, tone());
    hold(&mut drive, true);
    let range = at(ChopEdit, "play range");
    assert_eq!(looks(&drive).states[range].as_deref(), Some("to end"));
    labelled_press(&mut drive, ChopEdit, "play range");
    assert_eq!(looks(&drive).states[range].as_deref(), Some("to cut"));
    hold(&mut drive, false);
    drive.tap(KeyCode::Char('o'), M::NONE);
    hold(&mut drive, true);
    assert_eq!(looks(&drive).states[range].as_deref(), Some("slice"));
}

/// Scenario "Loop play shows its state at 80×26" (command-panel): the state of each state
/// cell follows its action; the two lines at 80×26 are drawn in the screen tests.
#[test]
fn loop_play_shows_its_state_at_80x26() {
    use panel::View::{ChopEdit, Files, Pads, Pattern};
    let mut drive = reach_drive_from(hold_drive(), ChopEdit, tone());
    hold(&mut drive, true);
    for (label, before, after) in [("loop", "off", "on"), ("cursor step", "even", "hits")] {
        assert_eq!(
            looks(&drive).states[at(ChopEdit, label)].as_deref(),
            Some(before),
            "{label}"
        );
        cell(&mut drive, panel_note(slot_of(ChopEdit, label)));
        assert_eq!(
            looks(&drive).states[at(ChopEdit, label)].as_deref(),
            Some(after),
            "{label}"
        );
    }
    assert_eq!(
        looks(&drive).states[at(ChopEdit, "join right")],
        None,
        "an action has no state"
    );
    let mut drive = reach_drive_from(hold_drive(), ChopEdit, tone());
    hold(&mut drive, true);
    let as_pad = at(ChopEdit, "hear as pad");
    assert_eq!(looks(&drive).states[as_pad].as_deref(), Some("off"));
    labelled_press(&mut drive, ChopEdit, "hear as pad");
    assert_eq!(looks(&drive).states[as_pad].as_deref(), Some("on"));
    let mut drive = reach_drive_from(hold_drive(), Pads, tone());
    hold(&mut drive, true);
    for (label, states) in [
        ("play mode", ["1 shot", "gate"]),
        ("pitch gate", ["on", "off"]),
        ("mark pad", ["off", "on"]),
    ] {
        panel_page(&mut drive, if label == "mark pad" { 3 } else { 1 });
        let before = looks(&drive).states[at(Pads, label)].clone().expect(label);
        cell(&mut drive, panel_note(slot_of(Pads, label)));
        let after = looks(&drive).states[at(Pads, label)].clone().expect(label);
        assert!(
            before != after
                && states.contains(&before.as_str())
                && states.contains(&after.as_str()),
            "{label}: {before} -> {after}"
        );
    }
    let mut drive = reach_drive_from(hold_drive(), Pattern, tone());
    hold(&mut drive, true);
    list_button(&mut drive, true);
    let empty = at(Pattern, "rows");
    assert_eq!(looks(&drive).states[empty].as_deref(), Some("used"));
    labelled_press(&mut drive, Pattern, "rows");
    assert_eq!(looks(&drive).states[empty].as_deref(), Some("all"));
    let mut drive = reach_drive_from(hold_drive(), Files, tone());
    hold(&mut drive, true);
    let listen = at(Files, "listen");
    let on = looks(&drive).states[listen].clone();
    labelled_press(&mut drive, Files, "listen");
    assert_ne!(looks(&drive).states[listen], on, "listen file turns");
    assert!(looks(&drive).states[at(Files, "star folder")].is_some());
}

/// Scenario "Every state cell shows one of its states" (command-panel): each cell of the
/// table shows a listed state, and the other cells of the view show none.
#[test]
fn every_state_cell_shows_one_of_its_states() {
    use panel::View::{Chop, ChopEdit, Files, Fx, PadEdit, Pads, Pattern};
    let on_off: &[&str] = &["on", "off"];
    let table: &[(&str, &[&str])] = &[
        ("play range", &["to end", "to cut", "slice"]),
        ("loop", on_off),
        ("hear as pad", on_off),
        ("pitch gate", on_off),
        ("mark pad", on_off),
        ("pin wave", on_off),
        ("listen", on_off),
        ("star folder", on_off),
        ("rec mic", on_off),
        ("rec output", on_off),
        ("metro", on_off),
        ("mute return", on_off),
        ("erase hits", on_off),
        ("steps / sounds", &["steps", "sounds"]),
        ("record", &["off", "count-in", "recording", "finishing"]),
        ("pad grid", on_off),
        ("cursor step", &["even", "hits", "cuts"]),
        ("play mode", &["1 shot", "gate"]),
        ("wave view", &["Sound", "Rhythm"]),
        ("rows", &["all", "used"]),
    ];
    for view in [Chop, ChopEdit, Pads, PadEdit, Pattern, Files, Fx] {
        let mut drive = reach_drive_from(hold_drive(), view, tone());
        hold(&mut drive, true);
        let pages: &[usize] = match view {
            Pads => &[1, 3],
            PadEdit | ChopEdit => &[2],
            Pattern => &[1, 2],
            _ => &[1],
        };
        for &page in pages {
            panel_page(&mut drive, page);
            let panel = looks(&drive);
            for (label, state) in panel.labels.iter().zip(&panel.states) {
                let label = label.as_deref().unwrap_or("");
                if label == "peak -1 dB" {
                    assert_eq!(state.as_deref(), Some("1 pad"));
                } else if let Some((_, values)) = table.iter().find(|(name, _)| *name == label) {
                    let state = state
                        .as_deref()
                        .unwrap_or_else(|| panic!("{label} needs a state"));
                    assert!(values.contains(&state), "{label}: {state}");
                } else {
                    assert!(state.is_none(), "{label}: no state");
                }
            }
        }
    }
}
