//! Short words (220): hints, notices, panel labels, F1 steps and the SMC-PAD words.

use super::*;
use crate::view::words;

fn sound() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.2; 48_000]))
}

/// Each `·` item of a hint has a control and at most 2 words; the line has 5 items or less.
fn assert_short_hint(case: &str, hint: &str) {
    let items: Vec<&str> = hint.split(" · ").collect();
    assert!(items.len() <= 5, "{case}: {hint}");
    for item in items {
        assert!(words::count(item) <= 3, "{case}: «{item}» in {hint}");
    }
}

/// Scenario "Hints are a control and two words" (screen-help).
/// The hint text does not depend on the terminal size; the screen catalogue draws it at
/// 80x26 and 120x40.
#[test]
fn hints_are_a_control_and_two_words() {
    for view in ALL_VIEWS {
        let mut drive = reach_drive(view, sound());
        drive.tap(KeyCode::Right, M::ALT);
        if let Some(hint) = hint_for(&drive.app) {
            assert_short_hint(&format!("{view:?}"), &hint);
        }
    }
    let files = TransitionFiles::new();
    for state in 0..3 {
        for (name, enter, _) in mode_cases() {
            let mut drive = state_drive(state, &files);
            if state == 2 {
                exit_by_hold(&mut drive);
            }
            enter(&mut drive);
            for smc in [true, false] {
                if !smc {
                    drive.tap(KeyCode::Right, M::ALT);
                }
                if let Some(hint) = hint_for(&drive.app) {
                    assert_short_hint(&format!("state {state}, {name}, smc {smc}"), &hint);
                }
            }
        }
    }
}

/// Scenario "A notice has at most eight words" (screen-help).
/// The code that makes a notice checks the limit in test builds, so each test that makes a
/// notice checks it. This test makes the notices that were long before 220.
#[test]
fn a_notice_has_at_most_eight_words() {
    let mut drive = reach_drive(panel::View::Chop, sound());
    drive.link_chop_pad(0, 1);
    for (key, mods) in [
        (KeyCode::Char('y'), M::NONE),
        (KeyCode::Char('h'), M::CONTROL),
        (KeyCode::Char('m'), M::NONE),
    ] {
        drive.tap(key, mods);
    }
    let mut pads = reach_drive(panel::View::Pads, sound());
    pads.app.pads.file[0] = None;
    pads.app.pads.sound[0] = None;
    pads.tap(KeyCode::F(3), M::NONE);
    for drive in [&drive, &pads] {
        for notice in drive.app.notices.history() {
            assert!(words::count(&notice.text) <= 8, "{}", notice.text);
        }
    }
    assert!(pads.last_notice().text.contains("pad is empty"));
}

/// Scenario "A long result gives a count" (screen-help).
#[test]
fn a_long_result_gives_a_count() {
    let mut drive = Drive::new();
    drive.prepare_chop(sound(), 16);
    drive.tap(KeyCode::Char('p'), M::NONE);
    drive.tap(KeyCode::Tab, M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    if drive.app.ask.is_some() {
        drive.tap(KeyCode::Enter, M::NONE);
    }
    let text = &drive.last_notice().text;
    assert!(text.starts_with("16 slices placed on"), "{text}");
    assert!(text.contains("Ctrl+Z"), "{text}");
    assert!(
        text.contains("1→1-1 … 16→1-V"),
        "the first and the last pad: {text}"
    );
    assert_eq!(text.matches('→').count(), 2, "no list of pads: {text}");
}

/// Scenario "Undo after an SMC-PAD cut names P2" (screen-help).
#[test]
fn undo_after_an_smc_pad_cut_names_p2() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Chop, sound());
    drive.link_chop_pad(0, 0);
    drive.app.chop.as_mut().unwrap().set_cursor(6_000);
    labelled_cell(&mut drive, panel::View::Chop, "cut here");
    let text = &drive.last_notice().text;
    assert!(text.contains("P2 undo"), "{text}");
    assert_eq!(words::keyboard_name(text), None, "{text}");
}

/// Scenario "Chop names the real cells" (screen-help).
#[test]
fn chop_names_the_real_cells() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Chop, sound());
    turn(&mut drive, 37, 65);
    turn(&mut drive, 37, 63);
    assert!(drive.app.input_sources.last_is_smc());
    let state = panel::State::default();
    let (_, to_pads) = state.label_slot(panel::View::Chop, "to pads").unwrap();
    let cell = format!("P{}: put on pads", tui::device_number(usize::from(to_pads)));
    // the frame sets the device words before it draws, as production does
    drive.app.smc_knob_strip(Instant::now());
    let chop = drive.app.chop.take().unwrap();
    let side = drive.app.chop_display(&chop).side.clone();
    drive.app.chop = Some(chop);
    assert!(side.contains(&cell), "{side:?}");
    labelled_cell(&mut drive, panel::View::Chop, "to pads");
    hold(&mut drive, true);
    let labels = drive.app.panel_snapshot().unwrap().labels;
    hold(&mut drive, false);
    let by_hand = labels
        .iter()
        .position(|label| label.as_deref() == Some("by hand"))
        .unwrap();
    let line = drive.app.mode_line(Instant::now()).unwrap();
    let words = format!("P{} by hand", tui::device_number(by_hand + 1));
    assert!(line.contains(&words), "{line}");
}

/// Scenario "The SMC-PAD walk shows no keyboard names" (screen-help).
/// The walk enters each mode in each starting state with the SMC-PAD; the mode texts are
/// the same at both terminal sizes.
#[test]
fn the_smc_pad_walk_shows_no_keyboard_names() {
    let files = TransitionFiles::new();
    let mut failures = Vec::new();
    for state in 0..3 {
        for (name, enter, _) in mode_cases() {
            let mut drive = state_drive(state, &files);
            if state == 2 {
                exit_by_hold(&mut drive);
            }
            let seen = drive.app.notices.history().len();
            enter(&mut drive);
            if !drive.app.input_sources.last_is_smc() {
                continue;
            }
            let mut texts = Vec::new();
            texts.extend(drive.app.mode_line(Instant::now()));
            texts.extend(
                drive
                    .app
                    .notices
                    .history()
                    .iter()
                    .take(drive.app.notices.history().len().saturating_sub(seen))
                    .map(|notice| notice.text.clone()),
            );
            if let Some(question) = drive.app.question_view(&drive.keymap) {
                texts.extend(question.answers.clone());
            }
            if drive.app.screen == Screen::Settings {
                texts.extend(hint_for(&drive.app));
            }
            for text in texts {
                if let Some(key) = words::keyboard_name(&text) {
                    failures.push(format!("state {state}, {name}: {key} in «{text}»"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Scenario "Panel labels have at most two words" (screen-layout).
#[test]
fn panel_labels_have_at_most_two_words() {
    for view in ALL_VIEWS {
        let mut drive = reach_drive_from(hold_drive(), view, sound());
        hold(&mut drive, true);
        let pages = drive.app.panel_snapshot().unwrap().page_count;
        for page in 0..pages {
            panel_page(&mut drive, page);
            for label in drive.app.panel_snapshot().unwrap().labels.iter().flatten() {
                // `to` and `as` do not count in a label ("hear as pad", "load to pad")
                let short = label.split(' ').filter(|w| !matches!(*w, "to" | "as"));
                let short = short.collect::<Vec<_>>().join(" ");
                assert!(words::count(&short) <= 2, "{view:?} page {page}: {label}");
            }
        }
    }
}

/// Scenario "THIS SCREEN fits" (screen-help).
/// The rows are counted before drawing; at 120x40 the page has room for 12 rows.
#[test]
fn this_screen_fits() {
    for screen in [
        Screen::Pads,
        Screen::Chop,
        Screen::Files,
        Screen::Fx,
        Screen::Settings,
    ] {
        for overview in [false, true] {
            let mut drive = Drive::new();
            drive.prepare_chop(sound(), 4);
            drive.app.goto(screen);
            drive.app.pattern_view.overview = overview && screen == Screen::Pads;
            for edit in [false, true] {
                drive.app.edit = edit && screen != Screen::Files;
                for selected in 0..drive.app.recipes().len() {
                    let rows = drive.app.task_rows_selected(&drive.keymap, selected);
                    let case = format!("{screen:?} overview {overview} edit {edit} {selected}");
                    assert!(rows.len() <= 12, "{case}: {rows:?}");
                    for (key, text) in rows {
                        assert_ne!(key, "none", "{case}");
                        let title = text.starts_with("▸ ") || text.starts_with("  ");
                        let limit = if title { 3 } else { 5 };
                        if key != "more" {
                            assert!(words::count(&text) <= limit, "{case}: {text}");
                        }
                    }
                }
            }
        }
    }
}
