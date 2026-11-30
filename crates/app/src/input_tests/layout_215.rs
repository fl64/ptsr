//! Menu integration through the keyboard and the measured SMC-PAD profile.

use super::*;

fn sound() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.5; 48_000]))
}

/// Scenario "Close Help before canceling placement" (command-panel).
#[test]
fn close_help_before_canceling_placement() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 3);
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Chop, "by hand");
    let plan = drive.app.plan.clone();
    drive.tap(KeyCode::F(1), M::NONE);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
        Some("close")
    );
    cell(&mut drive, panel_note(13));
    assert!(!drive.app.help_open);
    assert_eq!(drive.app.plan, plan);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
        Some("cancel")
    );
    cell(&mut drive, panel_note(13));
    assert!(drive.app.plan.is_none());
    assert!(drive.app.pads.link.iter().all(Option::is_none));
}

/// Scenario "Peak adjustment follows the selected pad" (command-panel).
#[test]
fn peak_adjustment_follows_the_selected_pad() {
    for keyboard in [false, true] {
        let mut drive = hold_drive();
        drive.prepare_chop(sound(), 2);
        drive.link_chop_pad(0, 0);
        drive.link_chop_pad(1, 0);
        drive.link_chop_pad(2, 1);
        drive.app.chop.as_mut().unwrap().select_slice(1);
        drive.app.goto(Screen::Pads);
        drive.app.pads.selected = 0;
        drive.app.pads.volume_db[0] = -6;
        hold(&mut drive, true);
        panel_page(&mut drive, 2);
        let panel = drive.app.panel_snapshot().unwrap();
        assert_eq!(panel.states[2].as_deref(), Some("2 pads"));
        let before = drive.app.pads.sound[0].clone().unwrap();
        if keyboard {
            drive.tap(KeyCode::Char('g'), M::CONTROL);
        } else {
            cell(&mut drive, panel_note(3));
        }
        assert!((drive.app.pads.sound_gain_db[0] - 5.0).abs() < 0.05);
        assert_eq!(
            drive.app.pads.sound_gain_db[1],
            drive.app.pads.sound_gain_db[0]
        );
        assert_eq!(drive.app.pads.sound_gain_db[2], 0.0);
        assert_eq!(drive.app.pads.volume_db[0], -6);
        assert!(Arc::ptr_eq(
            &before,
            drive.app.pads.sound[0].as_ref().unwrap()
        ));
        assert_eq!(drive.app.chop.as_ref().unwrap().selected, 1);
        cell(&mut drive, panel_note(14));
        assert_eq!(&drive.app.pads.sound_gain_db[..3], &[0.0; 3]);
    }
}

/// Scenario "Empty pads cannot change the peak" (command-panel).
#[test]
fn empty_pads_cannot_change_the_peak() {
    let mut drive = hold_drive();
    hold(&mut drive, true);
    panel_page(&mut drive, 2);
    assert!(drive.app.panel_snapshot().unwrap().dim[2]);
    cell(&mut drive, panel_note(3));
    assert_eq!(drive.last_notice().text, "select a loaded slice pad");
    drive.tap(KeyCode::Char('g'), M::CONTROL);
    assert_eq!(drive.last_notice().text, "select a loaded slice pad");
    assert!(drive.app.pads.sound_gain_db.iter().all(|&gain| gain == 0.0));
}

/// Scenario "The microphone cell toggles capture" (command-panel).
#[test]
fn the_microphone_cell_toggles_capture() {
    let mut drive = hold_drive();
    drive.app.routed.input = Some("test microphone".into());
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "rec mic");
    assert!(matches!(drive.app.recording, Some((audio::SOURCE_MIC, _))));
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(panel.states[2].as_deref(), Some("on"));
    assert_eq!(panel.states[3].as_deref(), Some("off"));
    let take = drive.app.recording;
    cell(&mut drive, panel_note(4));
    assert_eq!(drive.app.recording, take);
    cell(&mut drive, panel_note(3));
    assert!(drive.app.recording.is_none());
    assert_eq!(
        drive.app.panel_snapshot().unwrap().states[2].as_deref(),
        Some("off")
    );
}

/// Scenario "Adjust a loop and join the selected slice" (command-panel).
#[test]
fn adjust_a_loop_and_join_the_selected_slice() {
    for keyboard in [false, true] {
        let mut drive = hold_drive();
        drive.prepare_chop(sound(), 3);
        if keyboard {
            drive.tap(KeyCode::Char('o'), M::ALT);
            drive.tap(KeyCode::Right, M::ALT);
            drive.tap(KeyCode::Backspace, M::ALT);
        } else {
            hold(&mut drive, true);
            labelled_press(&mut drive, panel::View::ChopEdit, "loop");
            turn(&mut drive, 33, 65);
            labelled_press(&mut drive, panel::View::ChopEdit, "join right");
            assert_eq!(drive.app.panel_snapshot().unwrap().page, 2);
        }
        let chop = drive.app.chop.as_ref().unwrap();
        assert!(chop.looping);
        assert_eq!(chop.selected, 0);
        assert_eq!(chop.slices().len(), 2);
    }
}

/// Scenario "Browse pages without entering a task" (command-panel).
#[test]
fn browse_pages_without_entering_a_task() {
    for view in ALL_VIEWS {
        let mut drive = reach_drive_from(hold_drive(), view, sound());
        let edit = drive.app.edit;
        let selected = drive.app.pads.selected_abs();
        let slices = drive.app.chop.as_ref().map(|c| c.selected);
        hold(&mut drive, true);
        for right in [false, true, true, true, true, false, false, false] {
            list_button(&mut drive, right);
            assert_eq!(drive.app.edit, edit);
            assert_eq!(drive.app.pads.selected_abs(), selected);
            assert_eq!(drive.app.chop.as_ref().map(|c| c.selected), slices);
            assert!(drive.app.plan.is_none());
            assert!(drive.app.recording.is_none());
            assert!(drive.app.ask.is_none());
            assert!(!drive.app.help_open);
        }
    }
}

/// Scenario "Keyboard and P1 close the same top input" (command-panel).
#[test]
fn keyboard_and_p1_close_the_same_top_input() {
    for keyboard in [false, true] {
        let mut drive = reach_drive_from(hold_drive(), panel::View::Pattern, sound());
        let cursor = drive.app.pattern_view.cursor_cell;
        let pattern = drive.app.pads.pattern.clone();
        hold(&mut drive, true);
        if keyboard {
            drive.tap(KeyCode::Esc, M::NONE);
        } else {
            cell(&mut drive, panel_note(13));
        }
        assert!(!drive.app.panel.visible());
        assert!(drive.app.pattern_view.overview);
        assert_eq!(drive.app.pattern_view.cursor_cell, cursor);
        assert_eq!(drive.app.pads.pattern, pattern);
    }
}

#[test]
fn learned_cells_show_their_own_action_state() {
    let mut drive = hold_drive();
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Global,
        input::midi::Key::Note(66),
        "pad.mode_next",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Global);
    drive.app.publish_midi(&drive.shared);
    hold(&mut drive, true);
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(
        panel.labels[2].as_deref(),
        Some(input::short_label("pad.mode_next"))
    );
    assert_eq!(panel.states[2].as_deref(), Some("1 shot"));
    assert!(!panel.dim[2]);
    assert_eq!(
        drive.app.smc_pad_cell_hint(Action::PadModeNext).as_deref(),
        Some("PAD BANK+P15")
    );
    cell(&mut drive, panel_note(3));
    assert!(drive.app.pads.gate[0]);
    assert!(drive.app.recording.is_none());
    assert_eq!(
        drive.app.panel_snapshot().unwrap().states[2].as_deref(),
        Some("gate")
    );
}

#[test]
fn a_saved_single_page_map_keeps_its_cells_and_page_limit() {
    let files = TransitionFiles::new();
    let path = files.0.join("panel.toml");
    std::fs::write(
        &path,
        "[[view]]\nname='pads'\npage=1\ncells=[{cell=1,label='my mode',action='pad.mode_next'}]\n",
    )
    .unwrap();
    let mut drive = hold_drive();
    drive.app.panel = panel::State::load(path.to_str().unwrap());
    hold(&mut drive, true);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().labels[0].as_deref(),
        Some("my mode")
    );
    assert_eq!(drive.app.panel_snapshot().unwrap().page_count, 3);
    cell(&mut drive, panel_note(1));
    assert!(drive.app.pads.gate[0]);
    panel_page(&mut drive, 2);
    list_button(&mut drive, true);
    assert_eq!(drive.app.panel_snapshot().unwrap().page, 2);
}

#[test]
fn long_labels_and_peak_counts_fit_both_terminal_sizes() {
    for (width, height) in [(80, 26), (120, 40)] {
        let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
        hold(&mut drive, true);
        let panel = drive.app.panel_for_frame();
        let rows =
            super::mode_lines::strip_rows_at(&mut drive, width, height, Instant::now(), panel)
                .join("\n");
        assert!(
            rows.contains(if width == 80 { "wave view" } else { "view" }),
            "{width}x{height}: {rows}"
        );
        assert!(rows.contains("Sound"), "{width}x{height}: {rows}");
        panel_page(&mut drive, 2);
        let panel = drive.app.panel_for_frame();
        let rows =
            super::mode_lines::strip_rows_at(&mut drive, width, height, Instant::now(), panel)
                .join("\n");
        assert!(rows.contains("-1 dB"), "{width}x{height}: {rows}");
        assert!(rows.contains("1 pad"), "{width}x{height}: {rows}");
    }
}

/// Scenario "A question keeps priority over the panel and Help" (command-panel).
#[test]
fn a_question_keeps_priority_over_the_panel_and_help() {
    for help in [false, true] {
        for keyboard in [false, true] {
            let mut drive = hold_drive();
            hold(&mut drive, true);
            panel_page(&mut drive, 0);
            cell(&mut drive, panel_note(8));
            assert!(drive.app.ask.is_some());
            // A pending operation can report a question while Help is open.
            drive.app.help_open = help;
            let panel = drive.app.panel_snapshot().unwrap();
            assert_eq!(panel.labels[12].as_deref(), Some("no"));
            assert_eq!(panel.labels[15].as_deref(), Some("yes"));
            let page = drive.app.panel.page();
            if keyboard {
                drive.tap(KeyCode::Esc, M::NONE);
            } else {
                cell(&mut drive, panel_note(13));
            }
            assert!(drive.app.ask.is_none());
            assert!(drive.app.panel.visible());
            assert_eq!(drive.app.help_open, help);
            assert_eq!(drive.app.panel.page(), page);
        }
    }
}

/// Scenario "Apply waits for a manual target" (command-panel).
#[test]
fn apply_waits_for_a_manual_target() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 2);
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Chop, "by hand");
    let plan = drive.app.plan.clone();
    assert!(drive.app.panel_snapshot().unwrap().dim[15]);
    cell(&mut drive, panel_note(16));
    assert_eq!(drive.app.plan, plan);
    assert_eq!(drive.last_notice().text, "nothing planned: hit a pad");
    hold(&mut drive, false);
    drive.bytes(SMC, &[0x99, 36, 100]);
    drive.bytes(SMC, &[0x89, 36, 0]);
    drive.frame();
    hold(&mut drive, true);
    assert!(!drive.app.panel_snapshot().unwrap().dim[15]);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().states[0].as_deref(),
        Some("selected")
    );
    cell(&mut drive, panel_note(16));
    assert!(drive.app.plan.is_none());
}

/// Scenario "Placement shows a saved binding's action" (command-panel).
#[test]
fn placement_shows_a_saved_bindings_action() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 2);
    learn::assign(
        &mut drive.app.learned,
        "SMC-PAD",
        input::Group::Global,
        input::midi::Key::Note(64),
        "screen.pads",
    );
    drive.app.sync_learned("SMC-PAD", input::Group::Global);
    drive.app.publish_midi(&drive.shared);
    drive.tap(KeyCode::Char('p'), M::NONE);
    assert!(drive.app.plan.is_some());
    hold(&mut drive, true);
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(
        panel.labels[0].as_deref(),
        Some(input::short_label("screen.pads"))
    );
    assert!(!panel.current[0]);
    assert!(panel.states[0].is_none());
    assert!(!panel.dim[0]);
    cell(&mut drive, panel_note(1));
    assert_eq!(drive.app.screen, Screen::Pads);
    assert!(drive.app.plan.is_none());
}

/// Scenario "Cut while playing" (chopping).
#[test]
fn cut_here_uses_the_stationary_cursor_while_preview_plays() {
    for keyboard in [false, true] {
        for playing in [false, true] {
            let mut drive = hold_drive();
            drive.prepare_chop(sound(), 1);
            drive.app.chop.as_mut().unwrap().set_cursor(12_000);
            if playing {
                drive.tap(KeyCode::Char(' '), M::NONE);
                drive.render_blocks(48);
                drive.frame();
                let playhead = drive.app.playhead().expect("the offline preview plays");
                assert_ne!(playhead, 12_000);
            }
            let frame = if keyboard {
                drive.tap(KeyCode::Char('m'), M::NONE)
            } else {
                hold(&mut drive, true);
                labelled_press(&mut drive, panel::View::ChopEdit, "cut here")
            };
            let chop = drive.app.chop.as_ref().unwrap();
            assert_eq!(
                chop.markers,
                [12_000],
                "playing {playing}, keyboard {keyboard}"
            );
            assert_eq!(chop.cursor, 12_000);
            assert!(
                !frame
                    .commands()
                    .into_iter()
                    .any(|command| { matches!(command, Command::Preview { sound: None, .. }) })
            );
            if playing {
                let (left, _) = drive.render_blocks(2);
                assert!(engine::checks::peak(&left) > 0.05);
                drive.frame();
                assert!(drive.app.playhead().is_some());
            }
        }
    }
}

/// Scenario "Cut availability follows the stationary cursor" (chopping).
#[test]
fn cut_here_availability_uses_the_stationary_cursor() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 1);
    drive.app.chop.as_mut().unwrap().set_cursor(12_000);
    drive.tap(KeyCode::Char(' '), M::NONE);
    drive.render_blocks(48);
    drive.frame();
    assert!(drive.app.playhead().unwrap() > 12_000);
    drive.app.chop.as_mut().unwrap().set_cursor(0);
    hold(&mut drive, true);
    panel_page(&mut drive, 2);
    assert!(drive.app.panel_snapshot().unwrap().dim[8]);
    cell(&mut drive, panel_note(9));
    assert!(drive.app.chop.as_ref().unwrap().markers.is_empty());
    assert_eq!(drive.app.chop.as_ref().unwrap().cursor, 0);
    assert!(drive.app.playhead().is_some());
}

/// Scenario "Placement opens Screens without losing targets" (command-panel).
#[test]
fn placement_opens_screens_without_losing_targets() {
    for keyboard in [false, true] {
        for ordered in [false, true] {
            let mut drive = hold_drive();
            drive.prepare_chop(sound(), 4);
            drive.tap(KeyCode::Char('p'), M::NONE);
            if ordered {
                drive.tap(KeyCode::Tab, M::NONE);
            }
            drive.bytes(SMC, &[0x99, 36, 100]);
            drive.bytes(SMC, &[0x89, 36, 0]);
            drive.frame();
            let plan = drive.app.plan.clone();
            let bank = drive.app.pads.bank;
            hold(&mut drive, true);
            if keyboard {
                drive.tap(KeyCode::Left, M::NONE);
            } else {
                list_button(&mut drive, false);
            }
            assert_eq!(drive.app.panel.page(), 0);
            assert_eq!(drive.app.panel.target_menu, Some(panel::Target::Assign));
            assert_eq!(drive.app.plan, plan);
            assert_eq!(drive.app.pads.bank, bank);
            assert_eq!(
                drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
                Some("close")
            );
            let line = drive.app.mode_line(Instant::now()).unwrap();
            assert!(line.ends_with(if keyboard {
                "Esc back to targets"
            } else {
                "P1 back to targets"
            }));
            if keyboard {
                drive.tap(KeyCode::Esc, M::NONE);
                drive.tap(KeyCode::Char('z'), M::CONTROL);
                drive.tap(KeyCode::Char('y'), M::CONTROL);
            } else {
                cell(&mut drive, panel_note(13));
                cell(&mut drive, panel_note(14));
                cell(&mut drive, panel_note(15));
            }
            assert_eq!(drive.app.plan, plan);
            assert!(drive.app.panel.target_menu.is_none());
            let panel = drive.app.panel_snapshot().unwrap();
            assert!(panel.target);
            assert_eq!(panel.labels[14].as_deref(), Some("redo"));
        }
    }
}

/// Scenario "Help closes before the placement menu" (command-panel).
#[test]
fn help_closes_before_the_placement_menu() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 4);
    drive.tap(KeyCode::Char('p'), M::NONE);
    drive.bytes(SMC, &[0x99, 36, 100]);
    drive.bytes(SMC, &[0x89, 36, 0]);
    drive.frame();
    let plan = drive.app.plan.clone();
    hold(&mut drive, true);
    list_button(&mut drive, false);
    cell(&mut drive, panel_note(6));
    assert!(drive.app.help_open);
    cell(&mut drive, panel_note(13));
    assert!(!drive.app.help_open);
    assert_eq!(drive.app.panel.target_menu, Some(panel::Target::Assign));
    assert_eq!(drive.app.plan, plan);
    cell(&mut drive, panel_note(13));
    assert!(drive.app.panel.target_menu.is_none());
    assert_eq!(drive.app.plan, plan);
    cell(&mut drive, panel_note(13));
    assert!(drive.app.plan.is_none());
    assert!(drive.app.pads.link.iter().all(Option::is_none));
}

/// Scenario "A saved Back binding closes the placement menu" (command-panel).
#[test]
fn a_saved_back_binding_closes_the_placement_menu() {
    for can_hold in [false, true] {
        for action in ["ui.back", "screen.pads"] {
            let mut drive = if can_hold { hold_drive() } else { smc_drive() };
            drive.prepare_chop(sound(), 4);
            drive.tap(KeyCode::Char('p'), M::NONE);
            drive.bytes(SMC, &[0x99, 36, 100]);
            drive.bytes(SMC, &[0x89, 36, 0]);
            drive.frame();
            let plan = drive.app.plan.clone();
            learn::assign(
                &mut drive.app.learned,
                "SMC-PAD",
                input::Group::Global,
                input::midi::Key::Note(panel_note(13)),
                action,
            );
            drive.app.sync_learned("SMC-PAD", input::Group::Global);
            drive.app.publish_midi(&drive.shared);
            hold(&mut drive, true);
            if !drive.app.panel.visible() {
                cell(&mut drive, panel_note(3));
            }
            list_button(&mut drive, false);
            let line = drive.app.mode_line(Instant::now()).unwrap();
            if action == "ui.back" {
                assert!(line.ends_with("P1 back to targets"), "{line}");
                cell(&mut drive, panel_note(13));
                assert_eq!(drive.app.plan, plan);
                assert!(drive.app.panel.target_menu.is_none());
            } else {
                assert!(
                    line.ends_with(if can_hold {
                        "PAD BANK reopen: targets"
                    } else {
                        "Esc back to targets"
                    }),
                    "{line}"
                );
                assert!(!line.contains("P1 back"), "{line}");
                if can_hold {
                    hold(&mut drive, false);
                    hold(&mut drive, true);
                } else {
                    drive.tap(KeyCode::Esc, M::NONE);
                }
                assert_eq!(drive.app.plan, plan);
                assert!(drive.app.panel.target_menu.is_none());
                list_button(&mut drive, false);
                cell(&mut drive, panel_note(13));
                assert_eq!(drive.app.screen, Screen::Pads);
                assert!(drive.app.plan.is_none());
            }
        }
    }
}
