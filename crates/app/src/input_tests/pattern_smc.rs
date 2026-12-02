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

/// Scenario "The Pattern page shows its cells"
/// Scenario "Pattern settings have no cell"
/// Scenario "Pattern actions view shows its cells" (command-panel).
#[test]
fn pattern_actions_view_shows_its_cells() {
    let mut drive = two_rows();
    let page = labels(&mut drive);
    let expected = [
        "metro",
        "tap tempo",
        "",
        "",
        "pads are",
        "next hit",
        "empty rows",
        "",
        "place hits",
        "erase hits",
        "roll",
        "clear pattern",
    ];
    for (actual, expected) in page.iter().zip(expected) {
        assert_eq!(actual.as_deref().unwrap_or(""), expected);
    }
    hold(&mut drive, true);
    list_button(&mut drive, true);
    assert_eq!(drive.app.panel_snapshot().unwrap().page, 1);
    assert_eq!(drive.app.panel_snapshot().unwrap().labels, page);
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

#[test]
fn settings_in_step_edit_keep_the_same_pad_and_time_on_both_devices() {
    for controller in [false, true] {
        let mut drive = two_rows();
        drive.tap(KeyCode::Char('o'), M::NONE);
        drive.tap(KeyCode::Right, M::NONE);
        drive.tap(KeyCode::Enter, M::NONE);
        assert_eq!(drive.app.pattern_view.cursor_cell, 17);
        let hits = drive.app.pads.pattern.as_ref().unwrap().hits.clone();
        let selected = drive.app.pads.selected_abs();
        if controller {
            turn(&mut drive, 35, 65);
            assert_eq!(
                drive
                    .app
                    .current_value_at(Instant::now())
                    .unwrap()
                    .formatted,
                "1/32"
            );
            turn(&mut drive, 36, 63);
        } else {
            drive.tap(KeyCode::Char('n'), M::NONE);
            drive.tap(KeyCode::Down, M::NONE);
            drive.tap(KeyCode::Right, M::NONE);
            drive.tap(KeyCode::Down, M::NONE);
            drive.tap(KeyCode::Left, M::NONE);
            drive.tap(KeyCode::Esc, M::NONE);
        }
        let pattern = drive.app.pads.pattern.as_ref().unwrap();
        assert_eq!((&*pattern.quantize, pattern.strength), ("1/32", 90));
        assert_eq!(drive.app.pattern_view.cursor_cell, 17);
        assert!(drive.app.pattern_view.edit);
        if controller {
            turn(&mut drive, 32, 63);
            turn(&mut drive, 32, 65);
        } else {
            drive.tap(KeyCode::Char('n'), M::NONE);
            drive.tap(KeyCode::Left, M::NONE);
            drive.tap(KeyCode::Right, M::NONE);
            drive.tap(KeyCode::Esc, M::NONE);
        }
        assert!(drive.app.pattern_view.edit);
        assert_eq!(drive.app.pattern_view.cursor_cell, 15);
        assert_eq!(drive.app.pads.selected_abs(), selected);
        let pattern = drive.app.pads.pattern.as_ref().unwrap();
        assert_eq!(pattern.bars, 2);
        assert_eq!(pattern.hits, hits);
    }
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

/// Scenario "Step and row have separate knobs in the overview" (controller-reach).
#[test]
fn step_and_row_have_separate_knobs_in_the_overview() {
    for cc in [30, 31] {
        let mut drive = two_rows();
        assert_eq!(drive.app.pads.selected_abs(), 0);
        let cursor = drive.app.pattern_overview(&drive.keymap).cursor;
        let sound = turn_frame(&mut drive, cc, 65);
        assert!(sound.commands().is_empty(), "cc {cc} plays no pad");
        assert_eq!(
            drive.app.pads.selected_abs(),
            usize::from(cc == 31),
            "cc {cc}"
        );
        assert_eq!(
            drive.app.pattern_overview(&drive.keymap).cursor,
            cursor.map(|step| step + usize::from(cc == 30))
        );
        turn(&mut drive, cc, 63);
        assert_eq!(drive.app.pads.selected_abs(), 0, "cc {cc}");
    }
}

#[test]
fn keyboard_setup_keeps_the_controller_step_and_row_roles() {
    for edit in [false, true] {
        let mut drive = two_rows();
        if edit {
            drive.tap(KeyCode::Enter, M::NONE);
        }
        drive.tap(KeyCode::Char('n'), M::NONE);
        let field = drive.app.pattern_panel;
        turn(&mut drive, 30, 65);
        turn(&mut drive, 31, 65);
        assert_eq!(drive.app.pattern_panel, field);
        drive.tap(KeyCode::Esc, M::NONE);
        assert_eq!(drive.app.pattern_view.edit, edit);
        assert_eq!(drive.app.pads.selected_abs(), 1);
        assert_eq!(drive.app.pattern_overview(&drive.keymap).cursor, Some(1));
    }
}

/// Scenario "Knob 2 selects the row in Step Edit" (controller-reach).
#[test]
fn knob_2_selects_the_row_in_step_edit() {
    let mut drive = two_rows();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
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
    let badge = drive.app.pattern_overview(&drive.keymap).mode.unwrap();
    assert!(badge.starts_with("STEP · pads = steps of"), "{badge}");
    let before = drive.app.pads.pattern.as_ref().unwrap().hits.len();
    device_pad(&mut drive, 13, 90);
    let hits = &drive.app.pads.pattern.as_ref().unwrap().hits;
    assert_eq!(hits.len(), before + 1);
    assert_eq!(
        hits.last().unwrap()[1],
        1,
        "the step lands in the row of knob 2"
    );
}

/// Scenario "Count-in cell shows one bar and does nothing" (command-panel).
#[test]
fn count_in_cell_shows_one_bar_and_does_nothing() {
    let mut drive = two_rows();
    let files = TransitionFiles::new();
    let path = files.0.join("panel.toml");
    std::fs::write(
        &path,
        "[[view]]\nname='pattern'\npage=1\ncells=[{cell=3,label='count-in',display='count_in'}]\n",
    )
    .unwrap();
    drive.app.panel = panel::State::load(path.to_str().unwrap());
    let slot = 3;
    let index = usize::from(slot - 1);
    hold(&mut drive, true);
    let before = drive.app.panel_snapshot().unwrap();
    assert_eq!(before.states[index].as_deref(), Some("1 bar"));
    assert!(before.dim[index]);
    let notices = drive.app.notices.history().len();
    let pattern = drive.app.pads.pattern.clone();
    let history = drive.app.history.len();
    cell(&mut drive, panel_note(slot));
    let after = drive.app.panel_snapshot().unwrap();
    assert_eq!(after.states[index].as_deref(), Some("1 bar"));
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
            "step", "row", "bars", "tempo", "grid", "quantize", "strength", "master"
        ]
    );
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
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

/// The SMC-PAD pad of the playing layer with its printed number: P1 is bottom left.
fn device_pad(drive: &mut Drive, number: u8, velocity: u8) -> Frame {
    let note = 35 + number;
    drive.bytes(SMC, &[0x99, note, velocity]);
    drive.bytes(SMC, &[0x89, note, 0]);
    drive.frame()
}

/// Scenario "Steps and sounds waits for Step Edit" (command-panel).
#[test]
fn steps_and_sounds_waits_for_step_edit() {
    let mut drive = two_rows();
    let slot = slot_of(panel::View::Pattern, "pads are");
    let index = usize::from(slot - 1);
    hold(&mut drive, true);
    list_button(&mut drive, true);
    assert!(drive.app.panel_snapshot().unwrap().dim[index]);
    let steps = drive.app.pattern_view.pads_steps;
    cell(&mut drive, panel_note(slot));
    hold(&mut drive, false);
    assert_eq!(drive.app.pattern_view.pads_steps, steps);
    assert!(
        drive.last_notice().text.contains("place hits"),
        "{}",
        drive.last_notice().text
    );
    hold(&mut drive, true);
    list_button(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
    assert!(drive.app.pattern_view.edit);
    assert!(!drive.app.panel_snapshot().unwrap().dim[index]);
    cell(&mut drive, panel_note(slot));
    hold(&mut drive, false);
    assert_ne!(drive.app.pattern_view.pads_steps, steps);
    let badge = drive.app.pattern_overview(&drive.keymap).mode.unwrap();
    assert_eq!(badge, "STEP · pads = sounds");
}

/// Scenario "Six pattern routes take the counted presses" (controller-reach).
/// This test restores five MIDI drives and records two passes, so it uses the slow group.
#[test]
fn six_pattern_routes_take_the_counted_presses() {
    // Record a pass through each real input route. Pad hits do not count as commands.
    for controller in [false, true] {
        let mut drive = two_rows();
        let mut commands = 0;
        let record = |drive: &mut Drive, commands: &mut usize| {
            *commands += 1;
            if controller {
                smc_button(drive, 29)
            } else {
                drive.tap(KeyCode::Char('r'), M::CONTROL)
            }
        };
        let start = record(&mut drive, &mut commands);
        assert!(
            start
                .commands()
                .iter()
                .any(|command| matches!(command, Command::PatternRecordStart { .. }))
        );
        for _ in 0..512 {
            drive.app.flush_audio();
            drive.render_blocks(8);
            drive.frame();
            if drive
                .app
                .pattern_record_state()
                .is_some_and(|s| s.phase == engine::capture::Phase::Recording)
            {
                break;
            }
        }
        assert!(
            drive
                .app
                .pattern_record_state()
                .is_some_and(|s| s.phase == engine::capture::Phase::Recording)
        );
        if controller {
            device_pad(&mut drive, 13, 100);
        } else {
            drive.tap(KeyCode::Char('1'), M::NONE);
        }
        drive.render_blocks(2);
        record(&mut drive, &mut commands);
        settle(&mut drive);
        assert_eq!(commands, 2, "record a beat, controller {controller}");
        assert!(
            drive
                .app
                .pattern_record_state()
                .is_none_or(|s| s.phase != engine::capture::Phase::Recording)
        );
    }

    // The route starts with a snare hit and no kick hit.
    let start = |mut drive: Drive| {
        drive.app.pads.pattern.as_mut().unwrap().hits = vec![[960, 1, 100, 0]];
        drive
    };
    // Keyboard: every key press counts; pad keys count apart as pad hits.
    let mut keys = start(two_rows());
    let mut presses = 0u32;
    fn press(drive: &mut Drive, presses: &mut u32, code: KeyCode, modifiers: M) {
        *presses += 1;
        drive.tap(code, modifiers);
    }
    let record = keys
        .keymap
        .resolve(Screen::Pads, &KeyEvent::new(KeyCode::Char('r'), M::CONTROL));
    assert_eq!(
        record,
        Some(Action::PatternRecord),
        "record a beat: Ctrl+R twice"
    );
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    for code in ['1', '3', 'q', 'e'] {
        keys.tap(KeyCode::Char(code), M::NONE);
    }
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    assert_eq!(presses, 2, "write four kicks");
    let kick = |drive: &Drive| {
        drive
            .app
            .pads
            .pattern
            .as_ref()
            .unwrap()
            .hits
            .iter()
            .filter(|h| h[1] == 0)
            .count()
    };
    assert_eq!(
        kick(&keys),
        4,
        "the first kick toggles off, three more and the old one"
    );
    presses = 0;
    keys.tap(KeyCode::Char('2'), M::NONE);
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    keys.tap(KeyCode::Char('w'), M::NONE);
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    assert_eq!(presses, 2, "add a ghost snare");
    let snare = |drive: &Drive| {
        drive
            .app
            .pads
            .pattern
            .as_ref()
            .unwrap()
            .hits
            .iter()
            .filter(|h| h[1] == 1)
            .count()
    };
    let snares = snare(&keys);
    presses = 0;
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    keys.tap(KeyCode::Char('w'), M::NONE);
    press(&mut keys, &mut presses, KeyCode::Enter, M::NONE);
    assert_eq!(presses, 2, "delete a hit");
    assert_eq!(snare(&keys), snares - 1);
    presses = 0;
    let bars = keys.app.pads.pattern.as_ref().unwrap().bars;
    press(&mut keys, &mut presses, KeyCode::Char('n'), M::NONE);
    press(&mut keys, &mut presses, KeyCode::Char('l'), M::NONE);
    press(&mut keys, &mut presses, KeyCode::Esc, M::NONE);
    assert_eq!(presses, 3, "change the length");
    assert_eq!(keys.app.pads.pattern.as_ref().unwrap().bars, bars + 1);
    assert_eq!(
        keys.keymap
            .resolve(Screen::Pads, &KeyEvent::new(KeyCode::Char('b'), M::ALT)),
        Some(Action::TapTempo),
        "tap the tempo: Alt+B twice"
    );

    // SMC-PAD: PAD BANK and each cell count; playing-layer pads count apart.
    let mut smc = start(two_rows());
    let mut presses = 0u32;
    let step_cell = |drive: &mut Drive, presses: &mut u32| {
        *presses += 2;
        hold(drive, true);
        labelled_press(drive, panel::View::Pattern, "place hits");
        hold(drive, false);
    };
    let back = |drive: &mut Drive, presses: &mut u32| {
        *presses += 2;
        hold(drive, true);
        // P1 Back is note 52 on the second pad layer.
        cell(drive, 52);
        hold(drive, false);
    };
    step_cell(&mut smc, &mut presses);
    for number in [13, 15, 9, 11] {
        device_pad(&mut smc, number, 100);
    }
    back(&mut smc, &mut presses);
    assert_eq!(presses, 4, "write four kicks");
    assert_eq!(kick(&smc), 4);
    assert!(!smc.app.pattern_view.edit);
    presses = 0;
    device_pad(&mut smc, 14, 100);
    let before = snare(&smc);
    step_cell(&mut smc, &mut presses);
    device_pad(&mut smc, 10, 40);
    back(&mut smc, &mut presses);
    assert_eq!(presses, 4, "add a ghost snare");
    assert_eq!(snare(&smc), before + 1);
    assert!(
        smc.app
            .pads
            .pattern
            .as_ref()
            .unwrap()
            .hits
            .iter()
            .any(|hit| hit[1] == 1 && hit[2] == 40)
    );
    presses = 0;
    step_cell(&mut smc, &mut presses);
    device_pad(&mut smc, 10, 100);
    back(&mut smc, &mut presses);
    assert_eq!(presses, 4, "delete a hit");
    assert_eq!(snare(&smc), before);

    presses = 0;
    let bars = smc.app.pads.pattern.as_ref().unwrap().bars;
    turn(&mut smc, 32, 65);
    assert_eq!(presses, 0, "change the length");
    assert_eq!(smc.app.pads.pattern.as_ref().unwrap().bars, bars + 1);
    presses = 0;
    let tempo = smc.app.transport.bpm;
    turn(&mut smc, 33, 65);
    assert_eq!(presses, 0, "set the tempo with knob 4");
    assert!(smc.app.transport.bpm > tempo);
}

/// Scenario "Pattern help follows the last input device" (screen-help).
#[test]
fn pattern_help_follows_the_last_input_device() {
    let mut drive = two_rows();
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::Pattern, "place hits");
    hold(&mut drive, false);
    turn(&mut drive, 31, 65);
    let shown = |drive: &Drive| {
        drive
            .app
            .pattern_help_groups(&drive.keymap, vec![], None, true)
            .iter()
            .flat_map(|group| {
                group
                    .items
                    .iter()
                    .map(|(key, text)| format!("{key} {text}"))
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let smc = shown(&drive);
    assert!(smc.contains("pads are") && smc.contains("E2 row"), "{smc}");
    assert!(!smc.contains("Enter") && !smc.contains("Tab"), "{smc}");
    drive.tap(KeyCode::Tab, M::NONE);
    let keys = shown(&drive);
    assert!(keys.contains("Tab"), "{keys}");
    assert!(!keys.contains("P11"), "{keys}");
}
