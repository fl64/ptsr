//! Change 177: the SMC-PAD model of the Pattern screen through raw MIDI and the shipped
//! profile: the actions view, the knob pairs, the bar pages and the words.

use super::*;
use std::sync::atomic::Ordering::Acquire;

fn tone() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.2; 48_000]))
}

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

/// The Pattern screen with a kick row (pad 1) and a snare row (pad 2) on a two-bar pattern.
fn two_rows() -> Drive {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pattern, tone());
    drive.app.apply_session(session::Session {
        pattern: Some("A1".into()),
        patterns: vec![session::PatternState {
            slot: "A1".into(),
            bars: 2,
            quantize: "1/16".into(),
            strength: 100,
            hits: vec![[0, 0, 100, 0], [960, 1, 100, 0]],
        }],
        ..Default::default()
    });
    settle(&mut drive);
    drive.app.screen = Screen::Pads;
    drive.app.pattern_view.overview = true;
    drive.frame();
    drive
}

fn turn_frame(drive: &mut Drive, cc: u8, value: u8) -> Frame {
    drive.bytes(SMC, &[0xB0, cc, value]);
    drive.frame()
}

fn labels(drive: &mut Drive) -> [Option<String>; 16] {
    hold(drive, true);
    let snapshot = drive.app.panel_snapshot().unwrap();
    hold(drive, false);
    snapshot.labels
}

/// Scenario "Pattern actions view shows its cells" (command-panel).
#[test]
fn pattern_actions_view_shows_its_cells() {
    let mut drive = two_rows();
    let labels = labels(&mut drive);
    let label = |slot: u8| labels[usize::from(slot - 1)].clone().unwrap_or_default();
    for (slot, expected) in [
        (9, "record"),
        (10, "step"),
        (11, "erase"),
        (12, "tap"),
        (5, "grid -"),
        (6, "grid +"),
        (8, "clear"),
        (1, "rows"),
        (2, "metro"),
        (3, "count-in"),
        (4, "next hit"),
    ] {
        assert_eq!(label(slot), expected, "slot {slot}");
    }
    // P11 `steps / sounds` needs the pads mode action of change 176.
    assert_eq!(labels[6], None);
    assert!(
        labels
            .iter()
            .flatten()
            .all(|label| !label.contains("A1") && !label.contains("setup"))
    );
}

/// Scenario "Setup has no pattern cell" (command-panel).
/// Scenario "Pattern knobs change their own values" (controller-reach).
/// Scenario "Setup values and a row clear have controller routes" (controller-reach).
#[test]
fn setup_has_no_pattern_cell() {
    let state = panel::State::default();
    for slot in 1..=12 {
        assert_ne!(
            state.action(panel::View::Pattern, slot),
            Some(Action::PatternControls),
            "slot {slot}"
        );
    }
    let mut drive = two_rows();
    let values = |drive: &Drive| {
        let pattern = drive.app.pads.pattern.as_ref().unwrap();
        (
            pattern.bars,
            drive.app.transport.bpm,
            drive.app.pattern_view.division.grid(),
            pattern.quantize.clone(),
            pattern.strength,
            drive.app.master_db,
        )
    };
    let mut before = values(&drive);
    for (cc, value) in [(32, 65), (33, 65), (34, 63), (35, 65), (36, 63), (37, 63)] {
        turn(&mut drive, cc, value);
        let after = values(&drive);
        let changed = [
            after.0 != before.0,
            after.1 != before.1,
            after.2 != before.2,
            after.3 != before.3,
            after.4 != before.4,
            after.5 != before.5,
        ];
        assert_eq!(
            changed.iter().filter(|changed| **changed).count(),
            1,
            "cc {cc}: {before:?} -> {after:?}"
        );
        assert!(
            changed[usize::from(cc - 32)],
            "cc {cc} changes its own value"
        );
        before = after;
    }
    assert!(drive.app.pattern_panel.is_none(), "no setup focus opened");
}

/// Scenario "View grid knob stops at the ends" (controller-reach).
#[test]
fn view_grid_knob_stops_at_the_ends() {
    use engine::pattern::Grid;
    let mut drive = two_rows();
    let mut keyboard = two_rows();
    turn(&mut drive, 34, 65);
    keyboard.tap(KeyCode::Up, M::ALT);
    assert_eq!(
        drive.app.pattern_view.division,
        keyboard.app.pattern_view.division
    );
    for _ in 0..12 {
        turn(&mut drive, 34, 65);
    }
    assert_eq!(drive.app.pattern_view.division.grid(), Grid::SixtyFourth);
    for _ in 0..12 {
        turn(&mut drive, 34, 63);
    }
    assert_eq!(drive.app.pattern_view.division.grid(), Grid::Quarter);
}

/// Scenario "Knobs 1 and 2 both select a row outside Step Edit" (controller-reach).
#[test]
fn knobs_1_and_2_both_select_a_row_outside_step_edit() {
    for cc in [30, 31] {
        let mut drive = two_rows();
        assert_eq!(drive.app.pads.selected_abs(), 0);
        let cursor = drive.app.pattern_overview(&drive.keymap).cursor;
        let sound = turn_frame(&mut drive, cc, 65);
        assert!(sound.commands().is_empty(), "cc {cc} plays no pad");
        assert_eq!(drive.app.pads.selected_abs(), 1, "cc {cc}");
        assert_eq!(drive.app.pattern_overview(&drive.keymap).cursor, cursor);
        turn(&mut drive, cc, 63);
        assert_eq!(drive.app.pads.selected_abs(), 0, "cc {cc}");
    }
}

/// Scenario "Knob 2 selects the row in Step Edit" (controller-reach).
#[test]
fn knob_2_selects_the_row_in_step_edit() {
    let mut drive = two_rows();
    hold(&mut drive, true);
    cell(
        &mut drive,
        panel_note(slot_of(panel::View::Pattern, "step")),
    );
    hold(&mut drive, false);
    assert!(drive.app.pattern_view.edit);
    let cursor = drive.app.pattern_view.cursor_cell;
    let sound = turn_frame(&mut drive, 31, 65);
    assert!(sound.commands().is_empty());
    assert_eq!(drive.app.pads.selected_abs(), 1);
    assert_eq!(
        drive.app.pattern_view.cursor_cell, cursor,
        "knob 2 keeps the step"
    );
    turn(&mut drive, 30, 65);
    assert_eq!(
        drive.app.pattern_view.cursor_cell,
        cursor + 1,
        "knob 1 moves the step"
    );
    // The badge names the row and a pad writes into it with pads = steps (176).
}

/// Scenario "Count-in cell shows one bar and does nothing" (command-panel).
#[test]
fn count_in_cell_shows_one_bar_and_does_nothing() {
    let mut drive = two_rows();
    let slot = slot_of(panel::View::Pattern, "count-in");
    let index = usize::from(slot - 1);
    hold(&mut drive, true);
    let before = drive.app.panel_snapshot().unwrap();
    assert_eq!(before.states[index], Some("1 bar"));
    assert!(before.dim[index]);
    let notices = drive.app.notices.history().len();
    let pattern = drive.app.pads.pattern.clone();
    let history = drive.app.history.len();
    cell(&mut drive, panel_note(slot));
    let after = drive.app.panel_snapshot().unwrap();
    assert_eq!(after.states[index], Some("1 bar"));
    assert!(after.dim[index]);
    assert_eq!(drive.app.notices.history().len(), notices, "no notice");
    assert_eq!(drive.app.pads.pattern, pattern);
    assert_eq!(drive.app.history.len(), history);
}

/// Scenario "LEFT and RIGHT move bar pages on the Pattern screen" (controller-reach).
#[test]
fn left_and_right_move_bar_pages_on_the_pattern_screen() {
    let mut drive = two_rows();
    let page = |drive: &Drive| drive.app.pattern_overview_at(&drive.keymap, 120).first_cell;
    let pattern = drive.app.pads.pattern.clone();
    assert_eq!(page(&drive), 0);
    let frame = list_button(&mut drive, true);
    assert!(frame.commands().is_empty(), "no pad sounds");
    let per_bar = drive.app.pattern_view.division.cells_per_bar() as usize;
    assert_eq!(page(&drive), per_bar);
    list_button(&mut drive, true);
    assert_eq!(page(&drive), per_bar, "the last page stops");
    list_button(&mut drive, false);
    list_button(&mut drive, false);
    assert_eq!(page(&drive), 0, "the first page stops");
    assert_eq!(drive.app.pads.pattern, pattern);
}

/// Scenario "No pattern cue names RECORD after SMC-PAD input" (screen-help).
#[test]
fn no_pattern_cue_names_record_after_smc_pad_input() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pattern, tone());
    assert!(drive.app.pads.pattern.is_none());
    turn(&mut drive, 37, 65);
    let line = drive.app.mode_line(Instant::now()).unwrap_or_default();
    assert_eq!(line, "No pattern · RECORD record");
    let view = drive.app.pattern_overview(&drive.keymap);
    let [first, second] = view.empty.unwrap();
    assert_eq!(first, "RECORD makes the first pattern");
    assert!(
        !second.contains("P11") && !second.contains("setup"),
        "{second}"
    );
    drive.tap(KeyCode::Up, M::CONTROL);
    let keys = drive.app.pattern_overview(&drive.keymap).empty.unwrap();
    assert!(keys[0].contains("Ctrl+R"), "{}", keys[0]);
}

/// Scenario "Knob strip names the pattern roles in plain words" (screen-layout).
#[test]
fn knob_strip_names_the_pattern_roles_in_plain_words() {
    let mut drive = two_rows();
    turn(&mut drive, 37, 65);
    let roles = |drive: &Drive| {
        drive.app.smc_knob_strip(Instant::now()).unwrap().roles[0].map(|(label, _)| label)
    };
    assert_eq!(
        roles(&drive),
        [
            "row", "row", "bars", "tempo", "grid", "quantize", "strength", "master"
        ]
    );
    hold(&mut drive, true);
    cell(
        &mut drive,
        panel_note(slot_of(panel::View::Pattern, "step")),
    );
    hold(&mut drive, false);
    assert_eq!(roles(&drive)[0], "step");
    assert!(roles(&drive).iter().all(|role| *role != "STEP"));
}

/// Scenario "Saved pattern roles change only after a review" (controller-reach).
#[test]
fn saved_pattern_roles_change_only_after_a_review() {
    let files = TransitionFiles::new();
    let path = files.0.join("pattern-smc.toml");
    std::fs::write(
        &path,
        r#"
[devices]
seeded = ["SMC-PAD"]

[midi."SMC-PAD".global]
"cc 35" = "edit.page"
"cc 36" = "transport.tempo"

[midi."SMC-PAD".pattern]
"cc 30" = "smc.position"
"cc 31" = "transport.tempo"
"cc 32" = "pattern.quantize"
"cc 33" = "pattern.strength"
"cc 34" = "pattern.bars"
"#,
    )
    .unwrap();
    let mut drive = Drive::with_saved_bindings_and_smc(true, Some(path.as_path()), true);
    drive.midi().recorded_smc_setup();
    drive.frame();
    let before = drive.app.learned.clone();
    let slots = drive.app.smc_layout_slots();
    for cc in 31..=36 {
        assert!(
            slots
                .iter()
                .any(|slot| slot.label().contains(&format!("(cc {cc})"))),
            "cc {cc} is offered: {slots:?}"
        );
    }
    // Cancel keeps the earlier roles.
    drive.app.ask_smc_layout(None);
    cell(&mut drive, 52);
    assert!(drive.app.ask.is_none());
    assert_eq!(drive.app.learned, before);
    // Accept gives knobs 2 to 7 the roles of the Pattern screen.
    drive.app.ask_smc_layout(None);
    drive.tap(KeyCode::Enter, M::NONE);
    let pattern = &drive.app.learned["SMC-PAD"]["pattern"];
    for (cc, role) in [
        (31, "pattern.row"),
        (32, "pattern.bars"),
        (33, "transport.tempo"),
        (34, "pattern.view"),
        (35, "pattern.quantize"),
        (36, "pattern.strength"),
    ] {
        assert_eq!(pattern[&format!("cc {cc}")], role, "cc {cc}");
    }
}
