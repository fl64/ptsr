//! Factory pages and placement through the recorded SMC-PAD profile.

use super::*;

fn sound() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.4; 48_000]))
}

fn silent(frame: &Frame) {
    assert!(frame.commands().iter().all(|command| !matches!(
        command,
        Command::PadPress { .. } | Command::Preview { sound: Some(_), .. }
    )));
}

/// Scenario "Target view shows pads without a menu cell".
/// Scenario "LEFT and RIGHT change the bank in the one-hit view".
/// Scenario "Command layer pads 5 to 16 take a copy".
/// This matrix starts 24 independent MIDI routes, so it uses the slow group.
#[test]
fn command_layer_copy_targets_are_silent_in_both_profiles() {
    for preset in [false, true] {
        for slot in 1..=12 {
            let mut drive = reach_drive_from(
                if preset {
                    bank_preset_drive()
                } else {
                    hold_drive()
                },
                panel::View::Pads,
                sound(),
            );
            hold(&mut drive, true);
            labelled_press(&mut drive, panel::View::Pads, "copy pad");
            let panel = drive.app.panel_snapshot().unwrap();
            assert!(panel.labels[..12].iter().all(Option::is_none));
            assert_eq!(panel.labels[12].as_deref(), Some("cancel"));
            assert_eq!(panel.labels[14].as_deref(), Some("redo"));
            assert!(panel.pad_rows.is_some());
            list_button(&mut drive, true);
            assert_eq!(drive.app.pads.bank, 1);
            let frame = cell(&mut drive, panel_note(slot));
            silent(&frame);
            assert!(drive.app.copy_in_hand.is_none());
            assert!(Arc::ptr_eq(
                drive.app.pads.sound[16 + slot as usize - 1]
                    .as_ref()
                    .unwrap(),
                drive.app.pads.sound[0].as_ref().unwrap()
            ));
            assert!(!drive.app.panel_snapshot().unwrap().target);
        }
    }
}

/// Scenario "To pads places the slices from the hit pad".
/// Scenario "P4 opens the placement by hand".
/// Scenario "Place off keeps the slices".
#[test]
fn to_pads_places_once_or_waits_for_manual_apply() {
    for manual in [false, true] {
        for preset in [false, true] {
            let mut drive = if preset {
                bank_preset_drive()
            } else {
                hold_drive()
            };
            drive.prepare_chop(sound(), 4);
            hold(&mut drive, true);
            labelled_press(&mut drive, panel::View::Chop, "to pads");
            assert_eq!(drive.app.plan, Some(chop::Plan::InOrder(None)));
            if manual {
                assert_eq!(
                    drive.app.panel_snapshot().unwrap().labels[15].as_deref(),
                    Some("by hand")
                );
                cell(&mut drive, panel_note(16));
                let panel = drive.app.panel_snapshot().unwrap();
                assert!(panel.view.contains("by hand"), "{}", panel.view);
                assert_eq!(panel.labels[12].as_deref(), Some("place off"));
                assert_eq!(panel.labels[15], None);
                assert!(matches!(drive.app.plan, Some(chop::Plan::ByHand(_))));
            }
            let first = cell(&mut drive, panel_note(2));
            if manual {
                // by hand, the hit plays the slice it puts on the pad (222)
                assert!(
                    first
                        .commands()
                        .iter()
                        .any(|c| matches!(c, Command::Preview { sound: Some(_), .. }))
                );
                assert!(drive.app.pads.link[1].is_some(), "on the pad at once");
                cell(&mut drive, panel_note(4));
                silent(&cell(&mut drive, panel_note(13)));
                assert!(drive.app.pads.link[1].is_some());
                assert!(drive.app.pads.link[3].is_some());
                assert_eq!(drive.app.pads.link.iter().flatten().count(), 2);
            } else {
                silent(&first);
                assert_eq!(drive.app.pads.link.iter().flatten().count(), 4);
                assert!((1..=4).all(|pad| drive.app.pads.link[pad].is_some()));
            }
            assert!(drive.app.plan.is_none());
            assert_eq!(drive.app.screen, Screen::Chop);
            assert!(!drive.app.panel_snapshot().unwrap().target);
        }
    }
}

/// Scenario "To pads asks before it replaces sounds".
#[test]
fn to_pads_replacement_can_be_refused_without_writes() {
    for yes in [false, true] {
        let mut drive = hold_drive();
        drive.prepare_chop(sound(), 2);
        let old = Arc::new(Sample::mono(vec![0.1; 48_000]));
        drive.load_pad(1, old.clone(), "old");
        hold(&mut drive, true);
        labelled_press(&mut drive, panel::View::Chop, "to pads");
        silent(&cell(&mut drive, panel_note(2)));
        assert!(drive.app.ask.is_some());
        assert!(Arc::ptr_eq(drive.app.pads.sound[1].as_ref().unwrap(), &old));
        cell(&mut drive, panel_note(if yes { 16 } else { 13 }));
        assert!(drive.app.ask.is_none());
        assert!(drive.app.plan.is_none());
        assert_eq!(drive.app.pads.link[1].is_some(), yes);
        if !yes {
            assert!(Arc::ptr_eq(drive.app.pads.sound[1].as_ref().unwrap(), &old));
        }
    }
}

/// Scenario "Mark mode moves between Pad and Edit only".
/// Scenario "Mark mode greys the cells for one pad".
/// Scenario "Mark all marks the bank without a pad hit".
/// Scenario "Clear names the number of marked pads".
/// Scenario "Mark off keeps the changes".
#[test]
fn mark_mode_keeps_the_page_and_applies_to_the_marks() {
    let mut drive = hold_drive();
    for pad in 0..12 {
        drive.load_pad(pad, sound(), &format!("pad {pad}"));
    }
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "mark pads");
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(panel.labels[12].as_deref(), Some("mark off"));
    assert!(panel.current[8]);
    assert_eq!(panel.states[8].as_deref(), Some("on"));
    for label in ["chop pad", "rec mic", "rec output", "copy pad", "swap pads"] {
        let slot = slot_of(panel::View::Pads, label);
        assert!(panel.dim[usize::from(slot - 1)]);
        labelled_press(&mut drive, panel::View::Pads, label);
        assert!(drive.last_notice().text.contains("mark off"));
    }
    labelled_press(&mut drive, panel::View::Pads, "mark all 16");
    assert_eq!(drive.app.pads.marked.len(), 16);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().labels[11].as_deref(),
        Some("clear 12 pads")
    );
    labelled_press(&mut drive, panel::View::Pads, "play mode");
    assert!(drive.app.pads.gate[..12].iter().all(|&gate| !gate));
    cell(&mut drive, panel_note(14));
    assert!(drive.app.pads.gate[..12].iter().all(|&gate| gate));
    labelled_press(&mut drive, panel::View::Pads, "play mode");
    list_button(&mut drive, true);
    assert_eq!(drive.app.panel.page(), 2);
    labelled_press(&mut drive, panel::View::PadEdit, "filter");
    assert!(!drive.app.edit);
    assert_eq!(drive.app.pads.page().0, "FILTER");
    list_button(&mut drive, false);
    list_button(&mut drive, false);
    assert_eq!(drive.app.panel.page(), 1);
    cell(&mut drive, panel_note(13));
    assert!(drive.app.pads.marked.is_empty());
    assert!(!drive.app.pads.marking);
    assert!(drive.app.pads.gate[..12].iter().all(|&gate| !gate));
    assert!(drive.last_notice().text.contains("the changes stay"));
    cell(&mut drive, panel_note(13));
    assert_eq!(drive.app.panel.page(), 0);
}

/// Scenario "The mode cell turns its mode off".
/// Scenario "Place hits greys the cells that do not apply".
#[test]
fn pattern_work_mode_exits_keep_the_hits() {
    for erase in [false, true] {
        for exit_cell in [false, true] {
            let mut drive = reach_drive_from(hold_drive(), panel::View::Pattern, sound());
            drive.app.pads.pattern = Some(session::PatternState {
                slot: "A1".into(),
                bars: 1,
                quantize: "1/16".into(),
                strength: 100,
                hits: vec![[0, 0, 100, 0]],
            });
            hold(&mut drive, true);
            let label = if erase { "erase hits" } else { "place hits" };
            labelled_press(&mut drive, panel::View::Pattern, label);
            let panel = drive.app.panel_snapshot().unwrap();
            let own = usize::from(slot_of(panel::View::Pattern, label) - 1);
            assert!(panel.current[own]);
            assert_eq!(panel.states[own].as_deref(), Some("on"));
            assert_eq!(
                panel.labels[12].as_deref(),
                Some(if erase { "erase off" } else { "place off" })
            );
            assert!(panel.pad_rows.is_none(), "the mode keeps the framed cells");
            assert!(panel.dim[11]);
            if !erase {
                assert!(panel.dim[9]);
            }
            let hits = drive.app.pads.pattern.as_ref().unwrap().hits.clone();
            cell(
                &mut drive,
                panel_note(if exit_cell { own as u8 + 1 } else { 13 }),
            );
            assert!(!drive.app.pattern_view.edit);
            assert!(!drive.app.erase_pads);
            assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits, hits);
            assert!(drive.last_notice().text.contains("the changes stay"));
        }
    }
}

/// Scenario "Cursor step stays available on the single Chop page".
#[test]
fn cursor_step_and_next_slice_stay_on_the_only_chop_page() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 4);
    hold(&mut drive, true);
    let before = drive.app.chop.as_ref().unwrap().snap;
    labelled_press(&mut drive, panel::View::Chop, "cursor step");
    assert!(drive.app.chop.as_ref().unwrap().snap != before);
    labelled_press(&mut drive, panel::View::Chop, "next slice");
    assert_eq!(drive.app.chop.as_ref().unwrap().selected, 1);
    list_button(&mut drive, true);
    assert_eq!(drive.app.panel.page(), 1);
}

/// Scenario "Auto cut switches the method".
/// Scenario "Knob 7 changes the number of equal parts".
/// Scenario "Knob 7 keeps the hit threshold in by hits".
/// Scenario "Auto cut shows hand cuts".
#[test]
fn auto_cut_method_amount_and_hand_cut_question_follow_the_screen() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 1);
    drive.tap(KeyCode::Char('h'), M::NONE);
    let threshold = drive.app.chop.as_ref().unwrap().threshold_db;
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Chop, "auto cut");
    assert!(drive.app.chop.as_ref().unwrap().auto_equal);
    drive.tap(KeyCode::Char('y'), M::NONE);
    drive.tap(KeyCode::Char('y'), M::NONE);
    assert_eq!(drive.app.chop.as_ref().unwrap().slices().len(), 8);
    turn(&mut drive, 36, 65);
    assert_eq!(drive.app.chop.as_ref().unwrap().slices().len(), 16);
    turn(&mut drive, 36, 63);
    turn(&mut drive, 36, 63);
    assert_eq!(drive.app.chop.as_ref().unwrap().slices().len(), 4);
    labelled_press(&mut drive, panel::View::Chop, "auto cut");
    assert!(!drive.app.chop.as_ref().unwrap().auto_equal);
    assert_eq!(drive.app.chop.as_ref().unwrap().threshold_db, threshold);
    turn(&mut drive, 36, 65);
    turn(&mut drive, 36, 63);
    assert_eq!(drive.app.chop.as_ref().unwrap().threshold_db, threshold);
    drive.app.chop.as_mut().unwrap().set_cursor(12_000);
    labelled_press(&mut drive, panel::View::Chop, "cut here");
    assert_eq!(
        drive.app.panel_snapshot().unwrap().states[0].as_deref(),
        Some("hand cuts")
    );
    let cuts = drive.app.chop.as_ref().unwrap().markers.clone();
    labelled_press(&mut drive, panel::View::Chop, "auto cut");
    assert!(drive.app.ask.is_some());
    cell(&mut drive, panel_note(13));
    assert_eq!(drive.app.chop.as_ref().unwrap().markers, cuts);
}

/// Scenario "Knobs change nothing behind Help" (controller-reach).
/// Scenario "An amount event waits behind Help or a question".
#[test]
fn queued_absolute_auto_amount_preserves_help_questions_and_targets() {
    use input::{Group, midi::Key};
    for equal in [false, true] {
        for overlay in ["none", "help", "question", "targets"] {
            let mut drive = Drive::new();
            drive.prepare_chop(sound(), 4);
            drive.tap(KeyCode::Char(if equal { 'y' } else { 'h' }), M::NONE);
            learn::assign(
                &mut drive.app.learned,
                "X-Session Pro",
                Group::Chop,
                Key::Cc(35),
                "chop.auto_amount",
            );
            drive.app.sync_learned("X-Session Pro", Group::Chop);
            drive.midi().recorded_fence();
            drive.bytes(XS_PORT, &[0xB0, 35, 127]);
            let events = drive.queued_events();
            assert!(events.iter().any(|event| matches!(
                event.event,
                midi::Event::Param {
                    param: input::midi::Param::AutoCutAmount,
                    ..
                }
            )));
            match overlay {
                "help" => {
                    drive.tap(KeyCode::F(1), M::NONE);
                }
                "question" => {
                    drive.tap(KeyCode::Char('q'), M::CONTROL);
                    assert!(drive.app.ask.is_some());
                }
                "targets" => {
                    drive.tap(KeyCode::Char('p'), M::NONE);
                    assert!(drive.app.plan.is_some());
                }
                _ => {}
            }
            let snapshot = |drive: &Drive| {
                let chop = drive.app.chop.as_ref().unwrap();
                (chop.saved(), chop.threshold_db, chop.parts)
            };
            let before = snapshot(&drive);
            for event in events {
                drive.app.midi_ui_event(event);
            }
            let after = snapshot(&drive);
            if overlay == "none" {
                assert_ne!(after, before, "control run, equal {equal}");
            } else {
                assert_eq!(after, before, "{overlay}, equal {equal}");
                assert_eq!(drive.app.help_open, overlay == "help");
                assert_eq!(drive.app.ask.is_some(), overlay == "question");
                assert_eq!(drive.app.plan.is_some(), overlay == "targets");
            }
        }
    }
}

/// Scenario "A work mode keeps the panel cells".
#[test]
fn work_mode_keeps_the_framed_cells_at_both_sizes_after_either_input() {
    for (width, height) in [(80, 26), (120, 40)] {
        for keyboard in [false, true] {
            let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
            drive.load_pad(1, sound(), "snare");
            if keyboard {
                drive.tap(KeyCode::Char('m'), M::NONE);
                drive.tap(KeyCode::Char('1'), M::NONE);
                drive.tap(KeyCode::Char('2'), M::NONE);
                hold(&mut drive, true);
                drive.tap(KeyCode::Down, M::NONE);
            } else {
                labelled_cell(&mut drive, panel::View::Pads, "mark pads");
                cell(&mut drive, 48);
                cell(&mut drive, 49);
                hold(&mut drive, true);
            }
            assert_eq!(
                drive.app.panel_snapshot().unwrap().labels[11].as_deref(),
                Some("clear 2 pads")
            );
            let panel = drive.app.panel_for_frame();
            let rows =
                super::mode_lines::strip_rows_at(&mut drive, width, height, Instant::now(), panel)
                    .join("\n");
            let route = if keyboard { "Esc" } else { "PAD BANK" };
            for label in ["mark", "clear", "┌1─", route] {
                assert!(
                    rows.contains(label),
                    "{width}x{height}, keyboard {keyboard}: {label}\n{rows}"
                );
            }
            assert!(
                !rows.contains("PAD BANK: pads"),
                "no text strip replaces the cells\n{rows}"
            );
        }
    }
}

/// Scenario "A page cell does not open pad edit".
#[test]
fn page_cells_show_the_knob_page_without_keyboard_edit() {
    for (width, height) in [(80, 26), (120, 40)] {
        let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
        hold(&mut drive, true);
        for (label, page) in [
            ("tone", "TONE"),
            ("sound", "SOUND"),
            ("envelope", "ENV"),
            ("filter", "FILTER"),
            ("pad fx", "FX"),
            ("source", "SOURCE"),
        ] {
            labelled_press(&mut drive, panel::View::PadEdit, label);
            assert!(!drive.app.edit);
            assert_eq!(drive.app.pads.page().0, page);
            let panel = drive.app.panel_snapshot().unwrap();
            assert_eq!(panel.knob_page, Some(page));
            assert_eq!(panel.current.iter().filter(|&&on| on).count(), 1);
            assert!(panel.current[usize::from(slot_of(panel::View::PadEdit, label) - 1)]);
        }
        labelled_press(&mut drive, panel::View::PadEdit, "envelope");
        let panel = drive.app.panel_for_frame();
        let rows =
            super::mode_lines::strip_rows_at(&mut drive, width, height, Instant::now(), panel);
        assert!(
            rows.iter()
                .any(|row| row.contains("[Edit]") && row.contains("ENV"))
        );
        let before = drive.app.pads.attack_ms[0];
        turn(&mut drive, 36, 65);
        assert!(drive.app.pads.attack_ms[0] > before);
    }
}

/// Scenario "P1 on an action page opens the screens view".
/// Scenario "The open screen is white in the screens view".
#[test]
fn screens_names_the_current_screen_and_p1_has_no_action_there() {
    let mut drive = hold_drive();
    drive.prepare_chop(sound(), 4);
    hold(&mut drive, true);
    cell(&mut drive, panel_note(13));
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(panel.page, 0);
    assert_eq!(panel.labels[12], None);
    assert!(panel.current[1]);
    assert_eq!(panel.current.iter().filter(|&&on| on).count(), 1);
    cell(&mut drive, panel_note(13));
    assert_eq!(drive.app.panel.page(), 0);
    cell(&mut drive, panel_note(1));
    panel_page(&mut drive, 2);
    assert_eq!(
        drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
        Some("screens")
    );
    cell(&mut drive, panel_note(13));
    assert_eq!(drive.app.panel.page(), 0);
    assert!(drive.app.panel_snapshot().unwrap().current[0]);
}

/// Scenario "Pads 1 to 4 need the playing layer".
#[test]
fn command_p1_cancels_but_playing_p1_takes_the_copy() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    cell(&mut drive, panel_note(13));
    assert!(drive.app.copy_in_hand.is_none());
    assert!(drive.app.pads.sound[12].is_none());
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    hold(&mut drive, false);
    silent(&cell(&mut drive, 36));
    assert!(drive.app.copy_in_hand.is_none());
    assert!(Arc::ptr_eq(
        drive.app.pads.sound[12].as_ref().unwrap(),
        drive.app.pads.sound[0].as_ref().unwrap()
    ));
}

/// Scenario "P1 names the result of the press".
/// Scenario "P1 closes Help before it cancels an operation".
#[test]
fn p1_answers_the_question_then_closes_help_then_cancels_the_copy() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    drive.tap(KeyCode::F(1), M::NONE);
    // A pending operation can report a question while Help is open.
    drive.app.ask = Some(Ask::Exit {
        lines: vec!["Exit ptsr?".into()],
    });
    assert!(drive.app.ask.is_some());
    for label in ["no", "close", "cancel"] {
        assert_eq!(
            drive.app.panel_snapshot().unwrap().labels[12].as_deref(),
            Some(label)
        );
        cell(&mut drive, panel_note(13));
        match label {
            "no" => assert!(
                drive.app.ask.is_none() && drive.app.help_open && drive.app.copy_in_hand.is_some()
            ),
            "close" => assert!(!drive.app.help_open && drive.app.copy_in_hand.is_some()),
            _ => assert!(drive.app.copy_in_hand.is_none()),
        }
    }
    assert_eq!(drive.app.screen, Screen::Pads);
}

/// Scenario "No action page repeats a knob role".
#[test]
fn action_pages_do_not_repeat_the_factory_knobs_or_button_taps() {
    use input::midi::{Param, param_of};
    let drive = hold_drive();
    let profile = drive
        .app
        .profiles
        .iter()
        .find(|p| p.name == "SMC-PAD")
        .unwrap();
    let config = panel::Config::parse(
        "config/panel.toml",
        include_str!("../../../../config/panel.toml"),
    );
    let mut checked = 0;
    for view in ALL_VIEWS {
        let screen = match view {
            panel::View::Pads | panel::View::PadEdit | panel::View::Pattern => Screen::Pads,
            panel::View::Chop | panel::View::ChopEdit => Screen::Chop,
            panel::View::Files => Screen::Files,
            panel::View::Fx => Screen::Fx,
            panel::View::Settings => Screen::Settings,
        };
        let overview = view == panel::View::Pattern;
        for slot in 1..=12 {
            let Some(cell) = config.at(view, 1, slot) else {
                continue;
            };
            for knob in 1..=8 {
                let role =
                    profile.control_action_context(screen, false, overview, &format!("e{knob}"));
                let repeats = match role.and_then(param_of) {
                    Some(Param::RegionStart) => cell.action == Action::ChopRegionStart,
                    Some(Param::RegionEnd) => cell.action == Action::ChopRegionEnd,
                    Some(Param::AutoCutAmount) => matches!(
                        cell.action,
                        Action::ChopParts
                            | Action::ChopEqualParts
                            | Action::ChopHits
                            | Action::ChopHitsBack
                            | Action::ThresholdStep(_)
                    ),
                    Some(Param::Tempo) => matches!(cell.action, Action::TempoStep { .. }),
                    _ => role.is_some_and(|role| Action::parse(role) == Some(cell.action)),
                };
                assert!(
                    !repeats,
                    "{view:?}: {} repeats knob {knob} {role:?}",
                    cell.label
                );
                assert!(!matches!(
                    cell.action,
                    Action::PatternViewPrev | Action::PatternViewNext
                ));
            }
            for button in ["left", "right", "play", "stop", "record"] {
                let role = profile.control_action_context(screen, false, overview, button);
                assert!(
                    role.is_none_or(|role| Action::parse(role) != Some(cell.action)),
                    "{view:?}: {} repeats {button}",
                    cell.label
                );
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 55);
}

/// Scenario "The old hit threshold role waits for review".
#[test]
fn old_knob_seven_waits_for_review_and_custom_roles_stay() {
    let files = TransitionFiles::new();
    for role in ["chop.threshold", "master.volume"] {
        let path = files.0.join(format!("{role}.toml"));
        std::fs::write(&path, format!("[devices]\nseeded = [\"SMC-PAD\"]\n[midi.\"SMC-PAD\".chop]\n\"cc 36\" = \"{role}\"\n")).unwrap();
        let mut drive = saved_layout_drive(&path);
        assert_eq!(drive.app.learned["SMC-PAD"]["chop"]["cc 36"].as_str(), role);
        let slot = drive
            .app
            .smc_layout_slots()
            .into_iter()
            .find(|slot| slot.label().contains("(cc 36)") && slot.label().contains("CHOP"));
        if role == "master.volume" {
            assert!(slot.is_none());
            continue;
        }
        let slot = slot.expect("the previous factory amount is offered");
        drive.app.ask_smc_layout(Some(&slot));
        drive.tap(KeyCode::Esc, M::NONE);
        assert_eq!(
            config::load_from(&path).config.midi["SMC-PAD"]["chop"]["cc 36"].as_str(),
            role
        );
        drive.app.ask_smc_layout(Some(&slot));
        drive.tap(KeyCode::Enter, M::NONE);
        let restarted = saved_layout_drive(&path);
        assert_eq!(
            restarted.app.learned["SMC-PAD"]["chop"]["cc 36"].as_str(),
            "chop.auto_amount"
        );
    }
}

#[test]
fn one_undo_restores_the_method_before_an_amount_turn() {
    for equal in [false, true] {
        let mut drive = hold_drive();
        drive.prepare_chop(sound(), 1);
        drive.tap(KeyCode::Char(if equal { 'y' } else { 'h' }), M::NONE);
        let before = drive.app.chop.as_ref().unwrap().saved();
        let amount = drive.app.chop.as_ref().unwrap().threshold_db;
        for value in [65, 65, 63] {
            turn(&mut drive, 36, value);
        }
        drive.tap(KeyCode::Char('z'), M::CONTROL);
        let chop = drive.app.chop.as_ref().unwrap();
        let restored = chop.saved();
        assert_eq!(
            (restored.range, restored.cuts, restored.epoch),
            (before.range, before.cuts, before.epoch)
        );
        assert!(
            restored.next_id >= before.next_id,
            "issued cut IDs are not reused"
        );
        assert_eq!(chop.threshold_db, amount);
        assert_eq!(chop.auto_equal, equal);
    }
}

#[test]
fn a_loading_command_target_keeps_the_copy_in_hand() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, sound());
    drive.app.pads.loading[1] = Some(0);
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pads, "copy pad");
    assert_eq!(
        drive.app.panel_snapshot().unwrap().pad_rows.unwrap().cells[1].corner,
        None
    );
    silent(&cell(&mut drive, panel_note(2)));
    assert!(drive.app.copy_in_hand.is_some());
    assert!(drive.app.pads.file[1].is_none());
    assert!(
        drive
            .last_notice()
            .text
            .contains("Wait until loading finishes")
    );
    drive.app.pads.loading[1] = None;
    silent(&cell(&mut drive, panel_note(2)));
    assert!(drive.app.copy_in_hand.is_none());
    assert!(drive.app.pads.file[1].is_some());
}
