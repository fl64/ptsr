//! A1 step correction through the real keyboard and raw MIDI paths.

use super::*;

fn pattern(hits: Vec<[u32; 4]>) -> session::PatternState {
    session::PatternState {
        slot: "A1".into(),
        bars: 2,
        quantize: "off".into(),
        strength: 50,
        hits,
    }
}

const PAD_KEYS: [char; 16] = [
    '1', '2', '3', '4', 'q', 'w', 'e', 'r', 'a', 's', 'd', 'f', 'z', 'x', 'c', 'v',
];

/// A hit on pad `index` (0..16) of the keyboard.
fn pad(drive: &mut Drive, index: usize, modifiers: M) -> Frame {
    drive.tap(KeyCode::Char(PAD_KEYS[index]), modifiers)
}

/// Step Edit in pads = sounds, the mode of change 98a: a pad is a row and the time
/// cursor is the cell.
fn sounds(drive: &mut Drive) {
    drive.tap(KeyCode::Tab, M::NONE);
    assert!(
        !drive.app.pattern_view.pads_steps,
        "Tab selects pads = sounds"
    );
}

fn hits(drive: &Drive) -> Vec<[u32; 4]> {
    drive.app.pads.pattern.as_ref().unwrap().hits.clone()
}

/// Scenario "Overview browses cells and bars with both inputs".
#[test]
fn overview_browses_cells_and_bars_with_both_inputs() {
    const PORT: &str = "SINCO SMC-PAD-Master 28:1";
    let mut keyboard = Drive::new();
    let mut smc = Drive::smc_offline();
    smc.midi().recorded_smc_setup();
    for drive in [&mut keyboard, &mut smc] {
        drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0], [0, 17, 100, 0]]));
        drive.tap(KeyCode::F(5), M::NONE);
    }
    keyboard.tap(KeyCode::Right, M::NONE);
    assert_eq!(keyboard.app.pattern_view.browse_cell, Some(1));
    smc.bytes(PORT, &[0xb0, 30, 65]);
    smc.frame();
    assert_eq!(
        smc.app.pattern_view.browse_cell,
        keyboard.app.pattern_view.browse_cell
    );
    assert_eq!(smc.app.pads.selected_abs(), 0);
    smc.bytes(PORT, &[0xb0, 31, 65]);
    smc.frame();
    assert_eq!((smc.app.pads.bank, smc.app.pads.selected), (1, 1));
    assert_eq!(smc.app.pattern_view.browse_cell, Some(1));
    // O moves the bar page on the Pattern screen (176); K now selects a row.
    keyboard.tap(KeyCode::Char('o'), M::NONE);
    smc.bytes(PORT, &[0xb0, 26, 127]);
    smc.bytes(PORT, &[0xb0, 26, 0]);
    smc.frame();
    let next_bar = keyboard.app.pattern_view.division.cells_per_bar() as usize;
    assert_eq!(keyboard.app.pattern_view.browse_cell, Some(next_bar));
    assert_eq!(smc.app.pattern_view.browse_cell, Some(next_bar));
    assert_eq!(keyboard.app.pads.pattern, smc.app.pads.pattern);
    let rows = keyboard.app.full_help_keys(&keyboard.keymap, true);
    for (key, description) in [
        ("L", "Select a time cell."),
        ("K", "Select the row."),
        ("O", "Move a bar page."),
    ] {
        assert!(
            rows.iter()
                .any(|(keys, text)| keys.contains(key) && text == description)
        );
    }
    assert!(
        rows.iter()
            .any(|(_, text)| text.contains("LEFT and RIGHT move a bar"))
    );
}

/// Scenario "Overview does not change the selected pad".
#[test]
fn overview_does_not_change_the_selected_pad() {
    let mut drive = Drive::new();
    drive.load_pad(0, Arc::new(Sample::mono(vec![0.2; 4096])), "tone");
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    // pad.clear deletes a hit on the Pattern screen (176), so it is not a pad edit here.
    drive.bind_action(90, "pad.edit_only");
    drive.bind_action(91, "pad.volume");
    drive.tap(KeyCode::F(5), M::NONE);
    let pad = drive.app.pads.snapshot(0);
    let raw = drive.app.pads.pattern.clone();
    // Backspace and H have Pattern screen roles (176): delete a hit and a coarser view.
    for (code, modifiers) in [
        (KeyCode::Tab, M::NONE),
        (KeyCode::Char('m'), M::NONE),
        (KeyCode::Char('c'), M::CONTROL),
        (KeyCode::Char('x'), M::CONTROL),
        (KeyCode::Char('g'), M::ALT),
    ] {
        let frame = drive.tap(code, modifiers);
        assert!(frame.commands().is_empty(), "{code:?}");
        assert_eq!(drive.last_notice().text, "F2 opens Pads for pad edits.");
    }
    for cc in 90..=91 {
        drive.bytes(PAD_PORT, &[0xb0, cc, 127]);
        assert!(drive.frame().commands().is_empty(), "CC {cc}");
    }
    assert!(!drive.app.edit);
    assert!(drive.app.ask.is_none());
    assert!(drive.app.pads.marked.is_empty());
    assert!(drive.app.copy_in_hand.is_none() && drive.app.pad_in_hand.is_none());
    assert!(drive.app.pads.snapshot(0) == pad);
    assert_eq!(drive.app.pads.pattern, raw);
    let rows = drive.app.full_help_keys(&drive.keymap, true);
    assert!(
        rows.iter()
            .any(|(_, text)| text == "Return to Pads to edit pads.")
    );
    for (keys, _) in &rows {
        // Tab selects the pads mode in Step Edit and Backspace deletes a hit here (176)
        for key in ["Ctrl+C", "Ctrl+X", "Alt+G"] {
            assert!(!keys.split_whitespace().any(|shown| shown == key), "{keys}");
        }
    }
    assert_full_hit(&drive.pad_press(Source::Keyboard, 0), 0);
    assert_only_release(&drive.pad_release(Source::Keyboard, 0), 0);
    // Enter is the Step Edit toggle here: it opens no pad edit and keeps the pad as it was
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.pattern_view.edit);
    assert!(!drive.app.edit);
    assert_eq!(drive.app.pads.snapshot(0), pad);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(!drive.app.pattern_view.edit);
    drive.tap(KeyCode::F(2), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.edit);
}

/// Scenario "Editor entry keys keep the overview route".
#[test]
fn enter_opens_and_closes_step_edit_on_the_pattern_screen() {
    let mut drive = Drive::new();
    for hits in [vec![], vec![[0, 0, 100, 0]]] {
        drive.tap(KeyCode::F(5), M::NONE);
        assert!(drive.app.pattern_view.overview);
        // absent A1: Enter asks for a pattern first and opens nothing
        drive.tap(KeyCode::Enter, M::NONE);
        assert!(!drive.app.pattern_view.edit, "{hits:?}");
        assert!(drive.app.pads.pattern.is_none(), "{hits:?}");
        assert!(drive.last_notice().text.contains("No A1"), "{hits:?}");
        drive.app.pads.pattern = Some(pattern(hits.clone()));
        drive.tap(KeyCode::Enter, M::NONE);
        assert!(drive.app.pattern_view.edit, "{hits:?}");
        assert!(drive.app.pattern_view.overview, "{hits:?}");
        assert!(!drive.app.edit, "Enter opens no pad edit");
        // Esc closes Step Edit first, then the Pattern screen
        drive.tap(KeyCode::Esc, M::NONE);
        assert!(!drive.app.pattern_view.edit);
        assert!(drive.app.pattern_view.overview);
        drive.tap(KeyCode::Esc, M::NONE);
        assert!(!drive.app.pattern_view.overview);
        // Enter on ordinary Pads opens the pad edit
        drive.tap(KeyCode::Enter, M::NONE);
        assert!(drive.app.edit);
        drive.tap(KeyCode::Esc, M::NONE);
        assert!(!drive.app.edit);
        drive.app.pads.pattern = None;
    }
    // F2 leaves Step Edit and the Pattern screen together, without stopping playback
    let mut playing = Drive::offline();
    playing.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    playing.tap(KeyCode::F(5), M::NONE);
    playing.tap(KeyCode::Enter, M::NONE);
    assert!(playing.app.pattern_view.edit);
    playing.app.send(Command::TransportPlay);
    playing.render_blocks(1);
    assert!(playing.app.transport_state().playing);
    playing.tap(KeyCode::F(2), M::NONE);
    assert!(!playing.app.pattern_view.edit);
    assert!(!playing.app.pattern_view.overview);
    assert!(playing.app.transport_state().playing, "F2 keeps playback");
    assert!(playing.app.pads.pattern.is_some());
}

/// Scenario "Step input adds at an empty cursor without sound".
#[test]
fn step_input_adds_keyboard_and_raw_midi_velocity_without_sound() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Press);
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Repeat);
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Release);
    assert!(drive.frame().commands().is_empty());
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 80, 0]]
    );
    drive.tap(KeyCode::Char('l'), M::NONE);
    let shifted = drive.tap(KeyCode::Char('1'), M::SHIFT);
    assert!(shifted.commands().is_empty());
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits[1],
        [240, 0, 127, 0]
    );
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.bytes(PAD_PORT, &[0x90, 36, 93]);
    drive.bytes(PAD_PORT, &[0x90, 36, 93]);
    drive.bytes(PAD_PORT, &[0x90, 36, 0]);
    assert!(drive.frame().commands().is_empty());
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 80, 0], [240, 0, 127, 0], [480, 0, 93, 0]]
    );
    assert_eq!(drive.app.history.len(), 3);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Press);
    assert!(
        drive
            .frame()
            .commands()
            .iter()
            .any(|command| matches!(command, Command::PadPress { .. }))
    );
}

/// Scenario "Step input keeps Gate length and saved tick".
#[test]
fn step_input_keeps_gate_length_and_saved_tick() {
    let mut drive = Drive::new();
    let mut raw = pattern(vec![]);
    raw.quantize = "1/4".into();
    raw.strength = 100;
    drive.app.pads.pattern = Some(raw);
    drive.app.pads.gate[0] = true;
    for _ in 0..4 {
        drive.app.pattern_view.division.change(true);
    }
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    for _ in 0..3 {
        drive.tap(KeyCode::Char('l'), M::NONE);
    }
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.tap(KeyCode::Char('2'), M::NONE);
    let raw = drive.app.pads.pattern.as_ref().unwrap();
    assert_eq!(raw.hits, vec![[180, 0, 80, 60], [180, 1, 80, 0]]);
    let compiled = raw.checked().unwrap().compile();
    assert_eq!(compiled.events()[0].tick(), 180);
    assert_eq!(compiled.events()[1].tick(), 180);
    drive.app.pattern_view.division = crate::pattern_view::Division::default();
    drive.app.pads.pattern.as_mut().unwrap().quantize = "off".into();
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[180, 0, 80, 60], [180, 1, 80, 0]]
    );
}

/// Scenario "Step input refuses a full or stale edit".
#[test]
fn step_input_refuses_full_and_stale_replacements() {
    let mut drive = Drive::new();
    let full = pattern(vec![[0, 0, 80, 0]; 4096]);
    drive.app.pads.pattern = Some(full.clone());
    let history = drive.app.history.len();
    assert!(
        drive
            .app
            .add_step_event(0, 240, 80, 0, &full)
            .unwrap_err()
            .contains("4096")
    );
    assert_eq!(drive.app.pads.pattern, Some(full));
    assert_eq!(drive.app.history.len(), history);
    let old = pattern(vec![]);
    let newer = pattern(vec![[0, 1, 90, 0]]);
    drive.app.pads.pattern = Some(newer.clone());
    assert!(!drive.app.add_step_event(0, 240, 80, 0, &old).unwrap());
    assert_eq!(drive.app.pads.pattern, Some(newer));
    assert_eq!(drive.app.history.len(), history);
}

#[test]
fn step_input_refuses_a_new_input_owner_with_a_next_action() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.app.pad_in_hand = Some(0);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
    assert!(drive.app.history.is_empty());
    assert!(drive.last_notice().text.contains("Finish the current edit"));
}

/// Scenario "Correction feedback separates focus from edits".
#[test]
fn correction_feedback_separates_focus_add_remove_and_stale_target() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[240, 0, 90, 0], [241, 0, 70, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.last_notice().text.contains("added one hit"));
    assert_eq!(drive.app.history.len(), 1);
    drive.tap(KeyCode::Char('l'), M::NONE);
    let notices = drive.app.notices.history().len();
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(drive.app.history.len(), 1);
    assert_eq!(drive.app.notices.history().len(), notices);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.last_notice().text.contains("removed one hit"));
    assert_eq!(drive.app.history.len(), 2);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    let current = drive.app.pads.pattern.clone().unwrap();
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.app.pads.pattern = Some(pattern(vec![
        [0, 0, 80, 0],
        [240, 0, 60, 0],
        [241, 0, 70, 0],
    ]));
    let history = drive.app.history.len();
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(drive.app.history.len(), history);
    assert_ne!(drive.app.pads.pattern, Some(current));
}

/// Scenario "Correction help follows the next action".
#[test]
fn correction_help_shows_effective_undo_key_and_notice_names_action() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    let undo_key = |drive: &Drive| {
        drive
            .app
            .pattern_help_groups(&drive.keymap, vec![], None, true)
            .into_iter()
            .find(|group| group.name == "STEP EDIT")
            .unwrap()
            .items
            .into_iter()
            .find(|(_, label)| label == "undo")
            .unwrap()
            .0
    };
    assert_eq!(undo_key(&drive), "Ctrl+Z");
    drive
        .keymap
        .overlay("[screens.pads]\n\"Ctrl+Z\" = \"none\"\n")
        .unwrap();
    assert_eq!(undo_key(&drive), "none");
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.last_notice().text.contains("Undo removes it"));
    assert!(!drive.last_notice().text.contains("Ctrl+Z"));
}

/// Scenario "Correction help separates step from pad target".
#[test]
fn correction_help_names_time_controls_and_pad_toggle() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    // pads = sounds: a pad key selects its row and toggles its hit at the time step (176).
    drive.tap(KeyCode::Tab, M::NONE);
    let groups = drive
        .app
        .pattern_help_groups(&drive.keymap, vec![], None, true);
    let step = groups.iter().find(|group| group.name == "STEP").unwrap();
    assert!(
        step.items
            .iter()
            .any(|(key, label)| { label == "step" && key.contains('J') && key.contains('L') })
    );
    let pads = groups.iter().find(|group| group.name == "PADS").unwrap();
    assert!(
        pads.items
            .iter()
            .any(|(key, label)| key == "Tab" && label == "pads = sounds")
    );
    let full = drive
        .app
        .full_help_recording_keys(&drive.keymap, true, None);
    assert!(
        full.iter()
            .any(|(_, text)| { text.contains("time column") && text.contains("selected pad row") })
    );
}

/// Scenario "Step addition Undo restores the prior A1".
#[test]
fn step_addition_undo_removes_one_row_and_waits_for_newer_pad_edit() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.tap(KeyCode::Char('2'), M::NONE);
    assert_eq!(drive.app.history.len(), 2);
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits.len(), 2);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 80, 0]]
    );
    drive.tap(KeyCode::Char('2'), M::NONE);
    assert_eq!(
        drive.app.pads.pattern_rows.as_ref().unwrap()[1]
            .id()
            .generation(),
        2
    );
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::F(2), M::NONE);
    drive.tap(KeyCode::Char('h'), M::NONE);
    let gate = drive.app.pads.gate[1];
    drive.tap(KeyCode::Char('z'), M::ALT);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 80, 0]]
    );
    assert_eq!(drive.app.pads.gate[1], gate);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    drive.tap(KeyCode::Char('z'), M::ALT);
    assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
}

/// Scenario "Step addition saves without editor state".
#[test]
fn step_addition_save_refusal_keeps_undo_then_reopens_raw_row() {
    let files = TransitionFiles::new();
    let mut drive = files.drive(true);
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(drive.app.history.len(), 1);
    let added = drive.app.pads.pattern.clone().unwrap();
    let path = drive.app.session_file();
    let occupied = path.with_extension("toml.tmp");
    std::fs::write(&occupied, "occupied").unwrap();
    assert!(drive.app.save_session().is_err());
    assert_eq!(drive.app.pads.pattern, Some(added.clone()));
    assert_eq!(drive.app.history.len(), 1);
    std::fs::remove_file(&occupied).unwrap();
    drive.app.save_session().unwrap();
    let saved = session::load_existing(&path).unwrap();
    assert_eq!(saved.version, 5);
    assert_eq!(saved.patterns, vec![added]);
    drive.app.apply_session(saved);
    assert!(!drive.app.pattern_view.edit);
    assert!(!drive.app.pattern_view.overview);
    assert_eq!(
        drive.app.pattern_view.division.grid(),
        engine::pattern::Grid::Sixteenth
    );
}

/// Scenario "Step addition survives publication pressure".
#[test]
fn step_additions_keep_order_behind_a_full_audio_queue() {
    use std::sync::atomic::Ordering::Acquire;
    let mut drive = Drive::offline();
    let sound = Arc::new(Sample::mono(vec![0.2; 48_000]));
    drive.load_pad(0, sound.clone(), "generated");
    drive.app.pads.gate[0] = true;
    drive.app.send(Command::SetPadSound {
        pad: 0,
        sound: Some(sound),
    });
    drive.app.send(Command::SetPadMode {
        pad: 0,
        mode: engine::PadMode::Gate,
    });
    let raw = pattern(vec![[0, 0, 100, 960]]);
    drive.app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    drive.app.pads.pattern = Some(raw);
    drive.app.send(Command::TransportPlay);
    drive.render_blocks(1);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    let epoch = drive.project.epoch.load(Acquire);
    for _ in 0..1024 {
        drive
            .app
            .audio
            .as_mut()
            .unwrap()
            .commands
            .push(ProjectCommand {
                epoch,
                ready_at_send: true,
                command: ProjectMessage::Command(Command::SetPadGain {
                    pad: 127,
                    gain: 1.0,
                }),
            })
            .unwrap();
    }
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.tap(KeyCode::Char('2'), M::NONE);
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.tap(KeyCode::Char('3'), M::NONE);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 100, 960], [240, 1, 80, 0], [480, 2, 80, 0]]
    );
    assert_eq!(drive.app.pending_audio.len(), 2);
    assert_eq!(drive.app.history.len(), 2);
    let tail = drive.render_blocks(10);
    assert!(
        engine::checks::peak(&tail.0) > 0.01,
        "the active Gate keeps its tail"
    );
    for _ in 0..512 {
        drive.render_blocks(1);
        drive.app.flush_audio();
        if drive.app.pending_audio.is_empty() {
            break;
        }
    }
    assert!(drive.app.pending_audio.is_empty());
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 100, 960], [240, 1, 80, 0]]
    );
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 100, 960]]
    );
}

/// Scenario "Step input adds at an empty cursor without sound".
/// Scenario "Step addition survives publication pressure".
#[test]
fn step_addition_render_has_one_timed_hit_and_silent_undo() {
    use engine::checks::{first_loud, first_non_finite, max_step, peak};
    let mut drive = Drive::offline();
    let wave = (0..12_000)
        .map(|index| {
            let attack = (index as f32 / 64.0).min(1.0);
            let release = ((12_000 - index) as f32 / 256.0).min(1.0);
            0.2 * attack * release
        })
        .collect();
    let tone = Arc::new(Sample::mono(wave));
    drive.load_pad(0, tone.clone(), "generated");
    drive.app.send(Command::SetPadSound {
        pad: 0,
        sound: Some(tone),
    });
    let mut raw = pattern(vec![]);
    raw.bars = 1;
    drive.app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    drive.app.pads.pattern = Some(raw);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.app.send(Command::TransportPlay);
    const BAR_BLOCKS: usize = 750;
    const BAR: usize = 96_000;
    let first = drive.render_blocks(BAR_BLOCKS);
    drive.tap(KeyCode::Char('l'), M::NONE);
    let added = drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(added.commands().iter().all(|command| !matches!(
        command,
        Command::PadPress { .. } | Command::PadRelease { .. }
    )));
    let second = drive.render_blocks(BAR_BLOCKS);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    let third = drive.render_blocks(BAR_BLOCKS);
    let mut left = first.0;
    left.extend(second.0);
    left.extend(third.0);
    let mut right = first.1;
    right.extend(second.1);
    right.extend(third.1);
    for channel in [&left, &right] {
        assert_eq!(first_non_finite(channel), None);
        assert!(peak(channel) < 1.0);
        assert!(max_step(channel) < 0.05, "click: {}", max_step(channel));
        assert!(peak(&channel[..BAR]) < 1e-5, "the empty bar is silent");
        assert!(
            peak(&channel[BAR..BAR + 6000]) < 1e-5,
            "the edit makes no immediate sound"
        );
        let onset = first_loud(channel, BAR + 6000..BAR + 6128, 1e-6).unwrap();
        assert!(onset.abs_diff(BAR + 6000) <= 1, "onset {onset}");
        assert!(peak(&channel[BAR + 7000..BAR + 9000]) > 0.01);
        assert!(
            peak(&channel[2 * BAR..]) < 1e-5,
            "Undo removes the next loop hit"
        );
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/123-step-add.wav");
    engine::offline::write_wav(&path, 48_000, &left, &right).unwrap();
}

/// Scenario "Step correction entry keeps A1 playing".
/// Scenario "Editor entry keys keep the overview route".
/// Scenario "Correction keys change the target without changing a pad".
/// Scenario "Step cursor stays independent of playback".
#[test]
fn step_correction_entry_and_cursor_keep_a1_unchanged() {
    let mut drive = Drive::new();
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(!drive.app.pattern_view.edit);
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(drive.app.pattern_view.edit);
    let before = drive.app.pads.pattern.clone();
    let history = drive.app.history.len();
    drive.tap(KeyCode::Char('l'), M::NONE);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    drive.tap(KeyCode::PageDown, M::NONE);
    assert_eq!(drive.app.pads.bank, 1);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    drive.tap(KeyCode::Up, M::ALT);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    assert_eq!(drive.app.pads.pattern, before);
    assert_eq!(drive.app.history.len(), history);
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(!drive.app.pattern_view.edit);
    assert!(drive.app.pattern_view.overview);
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(drive.app.pattern_view.edit);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    drive.tap(KeyCode::F(2), M::NONE);
    assert!(!drive.app.pattern_view.edit);
    assert!(!drive.app.pattern_view.overview);
}

/// Scenario "Step correction removes one hit without pad sound".
/// Scenario "Step removal Undo restores one hit".
/// Scenario "Correction feedback separates focus from removal".
#[test]
fn step_correction_removes_one_hit_and_undo_restores_it() {
    let mut drive = Drive::new();
    let raw = pattern(vec![[0, 0, 100, 0], [1, 0, 80, 0], [0, 1, 95, 0]]);
    drive.app.pads.pattern = Some(raw.clone());
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    let first = drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(first.commands().is_empty());
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits.len(), 3);
    assert_eq!(
        drive
            .app
            .pattern_view
            .selected_event
            .as_ref()
            .unwrap()
            .event
            .source,
        0
    );
    drive.tap(KeyCode::Down, M::NONE); // I/K select the row; the arrows pick the hit (176)
    assert_eq!(
        drive
            .app
            .pattern_view
            .selected_event
            .as_ref()
            .unwrap()
            .event
            .source,
        1
    );
    let second = drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(second.commands().is_empty());
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 100, 0], [0, 1, 95, 0]]
    );
    assert_eq!(drive.app.history.len(), 1);
    assert!(drive.last_notice().text.contains("one hit"));
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(drive.app.pads.pattern, Some(raw));
}

#[test]
fn pattern_undo_waits_for_a_newer_pad_edit() {
    let mut drive = Drive::new();
    let raw = pattern(vec![[0, 0, 100, 0]]);
    drive.app.pads.pattern = Some(raw.clone());
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
    drive.tap(KeyCode::Char('z'), M::ALT);
    assert_eq!(drive.app.pads.pattern, Some(raw.clone()));
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.tap(KeyCode::F(2), M::NONE);
    drive.tap(KeyCode::Char('h'), M::NONE);
    let gate = drive.app.pads.gate[0];
    drive.tap(KeyCode::Char('z'), M::ALT);
    assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
    assert_eq!(drive.app.pads.gate[0], gate);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    drive.tap(KeyCode::Char('z'), M::ALT);
    assert_eq!(drive.app.pads.pattern, Some(raw));
}

/// Scenario "Step correction chooses one of several hits".
/// Scenario "Step correction rejects a stale event identity".
#[test]
fn step_correction_rechecks_the_selected_row() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0], [0, 0, 70, 480]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    let replacement = pattern(vec![[0, 0, 60, 0], [0, 0, 70, 480]]);
    drive.app.pads.pattern = Some(replacement.clone());
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(drive.app.pads.pattern, Some(replacement));
    assert!(drive.app.history.is_empty());
}

#[test]
fn a_single_hit_on_another_pad_needs_only_one_press() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0], [1, 0, 70, 0], [0, 1, 90, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert!(drive.app.pattern_view.selected_event.is_some());
    drive.tap(KeyCode::Char('2'), M::NONE);
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits.len(), 2);
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits[0][1], 0);
}

/// Scenario "Step pad press changes only its own row".
#[test]
fn step_pad_hit_selects_its_row_and_toggles_only_its_hit() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[240, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.tap(KeyCode::Char('l'), M::NONE);

    let added = drive.tap(KeyCode::Char('q'), M::NONE);
    assert!(added.commands().is_empty());
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    assert_eq!(drive.app.pads.selected, 4);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[240, 0, 100, 0], [240, 4, 80, 0]]
    );
    for text in ["bank 1", "pad Q", "step 2", "one hit"] {
        assert!(drive.last_notice().text.contains(text), "{text}");
    }

    drive.tap(KeyCode::Char('q'), M::NONE);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[240, 0, 100, 0]]
    );
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().hits.len(), 2);

    drive.bytes(PAD_PORT, &[0x90, 40, 67]);
    drive.bytes(PAD_PORT, &[0x90, 40, 0]);
    assert!(drive.frame().commands().is_empty());
    assert_eq!(drive.app.pads.selected, 4);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[240, 0, 100, 0]]
    );
}

#[test]
fn hidden_rows_stay_raw_and_project_switch_discards_the_choice() {
    let mut drive = Drive::new();
    let raw = pattern(vec![[0, 0, 100, 0], [9_000, 0, 80, 0]]);
    drive.app.pads.pattern = Some(raw.clone());
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[9_000, 0, 80, 0]]
    );
    drive.app.apply_session(session::Session::default());
    assert!(!drive.app.pattern_view.edit);
    assert!(drive.app.pattern_view.selected_event.is_none());
    assert_eq!(drive.app.pattern_view.cursor_cell, 0);
}

/// Scenario "Silent edit presses keep original sound ownership".
/// Scenario "Raw MIDI correction keeps command order".
/// Scenario "Keyboard and raw MIDI correct the same hit".
/// Scenario "Learned correction buttons persist".
#[test]
fn raw_midi_step_correction_orders_commands_and_keeps_pads_silent() {
    let mut drive = Drive::new();
    let raw = pattern(vec![[0, 0, 100, 0], [240, 0, 80, 0]]);
    drive.app.pads.pattern = Some(raw);
    drive.bind_action(94, "screen.pattern");
    drive.bind_action(95, "pattern.step_edit");
    drive.bind_action(96, "edit.value_inc");
    drive.bytes(PAD_PORT, &[0xb0, 94, 127]);
    drive.bytes(PAD_PORT, &[0xb0, 94, 0]);
    drive.bytes(PAD_PORT, &[0xb0, 95, 127]);
    drive.bytes(PAD_PORT, &[0xb0, 95, 0]);
    drive.bytes(PAD_PORT, &[0xb0, 96, 127]);
    drive.bytes(PAD_PORT, &[0xb0, 96, 0]);
    drive.frame();
    // pads = sounds: a pad is its own row
    drive.tap(KeyCode::Tab, M::NONE);
    drive.bytes(PAD_PORT, &[0x90, 36, 110]);
    drive.bytes(PAD_PORT, &[0x90, 36, 110]);
    drive.bytes(PAD_PORT, &[0x90, 36, 0]);
    let frame = drive.frame();
    assert!(drive.app.pattern_view.edit);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[0, 0, 100, 0]]
    );
    assert!(frame.commands().iter().all(|command| !matches!(
        command,
        Command::PadPress { .. } | Command::PadRelease { .. }
    )));
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(!drive.app.pattern_view.edit);
    drive.bytes(PAD_PORT, &[0x90, 36, 110]);
    let playing = drive.frame();
    assert!(
        playing
            .commands()
            .iter()
            .any(|command| matches!(command, Command::PadPress { .. }))
    );
    let path = drive.save_registry_bindings();
    let mut restored = Drive::with_saved_bindings(false, Some(&path));
    restored.app.pads.pattern = Some(pattern(vec![]));
    restored.bytes(PAD_PORT, &[0xb0, 94, 127]);
    restored.bytes(PAD_PORT, &[0xb0, 94, 0]);
    restored.bytes(PAD_PORT, &[0xb0, 95, 127]);
    restored.bytes(PAD_PORT, &[0xb0, 95, 0]);
    restored.frame();
    assert!(restored.app.pattern_view.edit);
}

/// Scenario "Correction keys respect owner bindings and input owners".
/// Scenario "Correction help follows the next action".
#[test]
fn correction_uses_effective_keys_and_help_keeps_its_priority() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive
        .keymap
        .overlay("[screens.pads]\nF7 = \"none\"\nF9 = \"pattern.step_edit\"\n")
        .unwrap();
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(!drive.app.pattern_view.edit);
    drive.tap(KeyCode::F(9), M::NONE);
    assert!(drive.app.pattern_view.edit);
    let help = drive
        .app
        .full_help_recording_keys(&drive.keymap, true, None);
    assert!(
        help.iter()
            .any(|(key, text)| key.contains("F9") && text.contains("step correction"))
    );
    drive.tap(KeyCode::F(1), M::NONE);
    drive.tap(KeyCode::Char('l'), M::NONE);
    assert_eq!(drive.app.pattern_view.cursor_cell, 0);
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(drive.app.pattern_view.edit);
    drive.app.pad_naming = Some((0, String::new()));
    drive.tap(KeyCode::Char('l'), M::NONE);
    assert_eq!(drive.app.pattern_view.cursor_cell, 0);
    drive.app.pad_naming = None;
    drive.tap(KeyCode::Char('l'), M::NONE);
    assert_eq!(drive.app.pattern_view.cursor_cell, 1);
}

/// Scenario "Raw MIDI correction rejects stale work".
#[test]
fn delayed_edit_midi_hit_stays_silent_after_exit() {
    let mut drive = Drive::new();
    let raw = pattern(vec![[0, 0, 100, 0]]);
    drive.app.pads.pattern = Some(raw.clone());
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.app.midi_event(midi::Event::PadHit {
        abs: 0,
        velocity: 1.0,
        ui_press: Some(999),
        sound: midi::PadSound::EditUnattempted,
    });
    assert_eq!(drive.app.pads.pattern, Some(raw));
    assert!(drive.app.sent.is_empty());
}

#[test]
fn sounding_gate_releases_original_pad_and_silent_key_stays_silent_after_exit() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 17, 100, 0]]));
    drive.load_pad(0, Arc::new(Sample::mono(vec![0.2; 48_000])), "tone");
    drive.app.pads.gate[0] = true;
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Press);
    assert!(
        drive
            .frame()
            .commands()
            .iter()
            .any(|command| matches!(command, Command::PadPress { pad: 0, .. }))
    );
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    drive.tap(KeyCode::Char('o'), M::NONE);
    drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Release);
    assert!(
        drive
            .frame()
            .commands()
            .iter()
            .any(|command| matches!(command, Command::PadRelease { pad: 0 }))
    );
    drive.key(KeyCode::Char('2'), M::NONE, KeyEventKind::Press);
    assert!(drive.frame().commands().is_empty());
    drive.tap(KeyCode::F(7), M::NONE);
    drive.key(KeyCode::Char('2'), M::NONE, KeyEventKind::Release);
    assert!(drive.frame().commands().is_empty());
}

/// Scenario "Step correction refuses conflicting work".
#[test]
fn correction_refuses_placement_and_existing_edit_without_mutation() {
    for blocker in 0..4 {
        let mut drive = Drive::new();
        let raw = pattern(vec![[0, 0, 100, 0]]);
        drive.app.pads.pattern = Some(raw.clone());
        drive.tap(KeyCode::F(5), M::NONE);
        match blocker {
            0 => drive.app.edit = true,
            1 => drive.app.pads.marking = true,
            2 => drive.app.pattern_panel = Some(0),
            _ => drive.app.pad_in_hand = Some(0),
        }
        drive.tap(KeyCode::F(7), M::NONE);
        assert!(!drive.app.pattern_view.edit, "blocker {blocker}");
        assert_eq!(drive.app.pads.pattern, Some(raw));
        assert!(drive.app.history.is_empty());
    }
}

/// Scenario "Step correction saves without editor state".
#[test]
fn step_correction_save_refusal_keeps_undo_then_reopens_raw_rows() {
    let files = TransitionFiles::new();
    let mut drive = files.drive(true);
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0], [240, 1, 90, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.tap(KeyCode::Char('1'), M::NONE);
    assert_eq!(drive.app.history.len(), 1);
    let corrected = drive.app.pads.pattern.clone().unwrap();
    let path = drive.app.session_file();
    let occupied = path.with_extension("toml.tmp");
    std::fs::write(&occupied, "occupied").unwrap();
    assert!(drive.app.save_session().is_err());
    assert_eq!(drive.app.pads.pattern, Some(corrected.clone()));
    assert_eq!(drive.app.history.len(), 1);
    std::fs::remove_file(&occupied).unwrap();
    drive.app.save_session().unwrap();
    let saved = session::load_existing(&path).unwrap();
    assert_eq!(saved.version, 5);
    assert_eq!(saved.patterns, vec![corrected]);
    drive.app.apply_session(saved);
    assert!(!drive.app.pattern_view.edit);
    assert!(!drive.app.pattern_view.overview);
    assert_eq!(
        drive.app.pattern_view.division.grid(),
        engine::pattern::Grid::Sixteenth
    );
}

/// Scenario "Step removal survives publication pressure".
#[test]
fn two_step_removals_keep_order_behind_a_full_audio_queue() {
    use std::sync::atomic::Ordering::Acquire;
    let mut drive = Drive::offline();
    let raw = pattern(vec![[0, 0, 100, 0], [240, 1, 90, 0]]);
    drive.app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    drive.app.pads.pattern = Some(raw.clone());
    drive.render_blocks(1);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    sounds(&mut drive);
    let epoch = drive.project.epoch.load(Acquire);
    for _ in 0..1024 {
        drive
            .app
            .audio
            .as_mut()
            .unwrap()
            .commands
            .push(ProjectCommand {
                epoch,
                ready_at_send: true,
                command: ProjectMessage::Command(Command::SetPadGain {
                    pad: 127,
                    gain: 1.0,
                }),
            })
            .unwrap();
    }
    drive.tap(KeyCode::Char('1'), M::NONE);
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.tap(KeyCode::Char('2'), M::NONE);
    assert!(drive.app.pads.pattern.as_ref().unwrap().hits.is_empty());
    assert_eq!(drive.app.history.len(), 2);
    assert_eq!(drive.app.pending_audio.len(), 2);
    for _ in 0..512 {
        drive.render_blocks(1);
        drive.app.flush_audio();
        if drive.app.pending_audio.is_empty() {
            break;
        }
    }
    assert!(drive.app.pending_audio.is_empty());
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(
        drive.app.pads.pattern.as_ref().unwrap().hits,
        vec![[240, 1, 90, 0]]
    );
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(drive.app.pads.pattern, Some(raw));
}

#[test]
fn step_correction_render_removal_and_undo_keep_other_pad_playing() {
    use engine::checks::{first_non_finite, max_step, peak};
    let tone = |hz: f32| {
        let len = 24_000;
        let wave: Vec<f32> = (0..len)
            .map(|i| {
                let fade = ((len - i) as f32 / 2400.0).min(1.0);
                0.35 * fade * (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin()
            })
            .collect();
        Arc::new(Sample::mono(wave))
    };
    let mut drive = Drive::offline();
    let mut raw = pattern(vec![[0, 0, 127, 960], [1920, 1, 100, 480]]);
    raw.bars = 1;
    for (pad, hz) in [(0, 220.0), (1, 660.0)] {
        let sound = tone(hz);
        drive.load_pad(pad, sound.clone(), "generated");
        drive.app.send(Command::SetPadSound {
            pad,
            sound: Some(sound),
        });
    }
    drive.app.pads.gate[0] = true;
    drive.app.send(Command::SetPadMode {
        pad: 0,
        mode: engine::PadMode::Gate,
    });
    drive.app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    drive.app.pads.pattern = Some(raw);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(7), M::NONE);
    drive.app.send(Command::TransportPlay);
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut add = |part: Stereo| {
        left.extend(part.0);
        right.extend(part.1);
    };
    const BAR_BLOCKS: usize = 750;
    const EXTRA_BLOCKS: usize = 32;
    add(drive.render_blocks(BAR_BLOCKS + EXTRA_BLOCKS));
    assert_eq!(drive.app.pattern_view.cursor_cell, 0);
    drive.tap(KeyCode::Char('1'), M::NONE);
    add(drive.render_blocks(BAR_BLOCKS));
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    add(drive.render_blocks(BAR_BLOCKS));
    let bar = 96_000;
    for channel in [&left, &right] {
        assert_eq!(first_non_finite(channel), None);
        assert!(peak(channel) < 1.0);
        assert!(max_step(channel) < 0.05, "click: {}", max_step(channel));
    }
    assert!(
        peak(&left[bar..bar + 4000]) > 0.02,
        "a started voice keeps playing: {}",
        peak(&left[bar..bar + 4000])
    );
    assert!(
        peak(&left[bar + 4096..bar + 8096]) > 0.02,
        "a Gate that started before removal keeps its tail"
    );
    assert!(
        peak(&left[2 * bar + 30_000..2 * bar + 34_000]) < 1e-4,
        "the removed hit leaves its next loop silent"
    );
    assert!(
        peak(&left[2 * bar + 48_000..2 * bar + 52_000]) > 0.02,
        "the other pad keeps its hit"
    );
    assert!(
        peak(&left[3 * bar..3 * bar + 4000]) > 0.02,
        "Undo restores the next onset"
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/98a-step-correction.wav");
    engine::offline::write_wav(&path, 48_000, &left, &right).unwrap();
}

/// Scenario "Detail line names the cell content".
#[test]
fn detail_line_names_the_cell_content() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![
        [240, 0, 127, 0],
        [492, 0, 100, 0],
        [720, 0, 60, 0],
        [780, 0, 80, 0],
    ]));
    drive.tap(KeyCode::F(5), M::NONE);
    let before = drive.app.pads.pattern.clone();
    let detail = |drive: &Drive| drive.app.pattern_overview(&drive.keymap).detail.unwrap();
    assert!(detail(&drive).ends_with("· no hit"), "{}", detail(&drive));
    for expected in ["loud (vel 127)", "off grid +12 ticks", "· 2 hits"] {
        drive.tap(KeyCode::Right, M::NONE);
        assert!(
            detail(&drive).contains(expected),
            "{expected}: {}",
            detail(&drive)
        );
    }
    assert!(
        detail(&drive).starts_with("step 1.4 · "),
        "{}",
        detail(&drive)
    );
    assert_eq!(drive.app.pads.pattern, before);
}

/// Scenario "Pattern keys act on the Pattern screen".
#[test]
fn pattern_keys_act_on_the_pattern_screen() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    let hidden = drive.app.pattern_view.hide_empty_banks;
    drive.tap(KeyCode::Char('h'), M::ALT);
    assert_ne!(drive.app.pattern_view.hide_empty_banks, hidden);
    let division = drive.app.pattern_view.division;
    drive.tap(KeyCode::Up, M::ALT);
    assert_ne!(drive.app.pattern_view.division, division);
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(drive.app.pattern_view.edit);
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(!drive.app.pattern_view.edit);
    drive.tap(KeyCode::Char('n'), M::ALT);
    assert!(drive.app.pattern_panel.is_some());
    drive.tap(KeyCode::Char('n'), M::ALT);
    assert!(drive.app.pattern_panel.is_none());
    assert!(
        drive.app.pattern_view.overview,
        "the Pattern screen stays open"
    );
    drive.tap(KeyCode::F(2), M::NONE);
    assert!(!drive.app.pattern_view.overview);
    assert_eq!(drive.app.screen, input::Screen::Pads);
    for (key, screen) in [(4, input::Screen::Fx), (6, input::Screen::Files)] {
        drive.tap(KeyCode::F(5), M::NONE);
        drive.tap(KeyCode::F(key), M::NONE);
        assert_eq!(drive.app.screen, screen);
        assert!(!drive.app.pattern_view.overview);
    }
}

/// Scenario "Setup line focus selects and changes a field".
#[test]
fn setup_line_focus_selects_and_changes_a_field() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    let setup = |drive: &Drive| drive.app.pattern_overview(&drive.keymap).setup;
    drive.tap(KeyCode::Char('n'), M::NONE);
    assert_eq!(drive.app.pattern_panel, Some(0));
    for (row, field) in [
        (0, "[bars 2]"),
        (1, "[record quantize Off]"),
        (2, "[strength 50 %]"),
        (3, "[clear]"),
    ] {
        while drive.app.pattern_panel != Some(row) {
            drive.tap(KeyCode::Char('k'), M::NONE);
        }
        assert!(setup(&drive).contains(field), "{field}: {}", setup(&drive));
        assert!(drive.app.pattern_side_panel(&drive.keymap).is_none());
    }
    while drive.app.pattern_panel != Some(0) {
        drive.tap(KeyCode::Char('i'), M::NONE);
    }
    drive.tap(KeyCode::Char('l'), M::NONE);
    assert_eq!(drive.app.pads.pattern.as_ref().unwrap().bars, 3);
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(drive.app.pattern_panel.is_none());
    assert!(drive.app.pattern_view.overview);
    assert!(
        setup(&drive).starts_with("bars 3 · tempo "),
        "{}",
        setup(&drive)
    );
}

/// The pad presses of a frame, as (pad, velocity).
fn presses(frame: &Frame) -> Vec<(usize, f32)> {
    frame
        .commands()
        .iter()
        .filter_map(|command| match command {
            Command::PadPress { pad, velocity } => Some((*pad, *velocity)),
            _ => None,
        })
        .collect()
}

/// Scenario "Four kicks need four pad hits".
#[test]
fn four_kicks_need_four_pad_hits() {
    let mut drive = Drive::offline();
    let tone = || Arc::new(Sample::mono(vec![0.2; 4096]));
    drive.load_pad(0, tone(), "kick");
    drive.load_pad(1, tone(), "snare");
    drive.app.pads.gate[0] = false;
    drive.app.pads.gate[1] = false;
    drive.app.pads.pattern = Some(pattern(vec![[240, 1, 90, 0]]));
    drive.render_blocks(1);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(
        drive.app.pattern_view.pads_steps,
        "Step Edit opens in pads = steps"
    );
    // pads 1, 3, Q and E are steps 1, 3, 5 and 7
    for (index, tick) in [(0, 0), (2, 480), (4, 960), (6, 1440)] {
        assert_eq!(
            presses(&pad(&mut drive, index, M::NONE)),
            [(0, 80.0 / 127.0)],
            "pad {index}: the kick row sounds once"
        );
        assert_eq!(
            hits(&drive).last(),
            Some(&[tick, 0, 80, 0]),
            "pad {index} is step {}",
            index + 1
        );
    }
    assert_eq!(
        hits(&drive),
        vec![
            [240, 1, 90, 0],
            [0, 0, 80, 0],
            [480, 0, 80, 0],
            [960, 0, 80, 0],
            [1440, 0, 80, 0]
        ],
        "the snare row does not change"
    );
    assert_eq!(
        drive.app.pattern_view.cursor_cell, 0,
        "the time cursor stays"
    );
    assert_eq!(drive.app.pads.selected_abs(), 0, "the row stays the kick");
    assert_eq!(drive.app.history.len(), 4, "each new hit is one Undo step");
}

/// Scenario "Pads as steps keep the hit velocity".
#[test]
fn pads_as_steps_keep_the_hit_velocity() {
    const PORT: &str = "SINCO SMC-PAD-Master 28:1";
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    // a keyboard pad, Shift with a keyboard pad, device pad P13 softly and P15 hard:
    // steps 1, 2, 13 and 15
    pad(&mut drive, 0, M::NONE);
    assert_eq!(hits(&drive), vec![[0, 0, 80, 0]]);
    pad(&mut drive, 1, M::SHIFT);
    assert_eq!(hits(&drive), vec![[0, 0, 80, 0], [240, 0, 127, 0]]);
    for (note, tick, velocity) in [(36, 2880, 40), (38, 3360, 120)] {
        drive.bytes(PORT, &[0x99, note, velocity]);
        // a repeat of the same press edits nothing
        drive.bytes(PORT, &[0x99, note, velocity]);
        drive.bytes(PORT, &[0x89, note, 0]);
        assert_eq!(
            presses(&drive.frame()),
            [(0, f32::from(velocity) / 127.0)],
            "device pad with note {note}"
        );
        assert_eq!(
            hits(&drive).last(),
            Some(&[tick, 0, u32::from(velocity), 0]),
            "device pad with note {note}"
        );
    }
    let written = hits(&drive);
    assert_eq!(drive.app.history.len(), 4);
    // a second hit on each step removes it, without sound
    for index in [0, 1] {
        assert!(presses(&pad(&mut drive, index, M::NONE)).is_empty());
    }
    for note in [36, 38] {
        drive.bytes(PORT, &[0x99, note, 127]);
        drive.bytes(PORT, &[0x89, note, 0]);
        assert!(
            presses(&drive.frame()).is_empty(),
            "device pad with note {note}"
        );
    }
    assert!(hits(&drive).is_empty(), "{written:?}");
    assert_eq!(drive.app.history.len(), 8);
}

/// Scenario "Pads as steps follow fine and short pages".
#[test]
fn pads_as_steps_follow_fine_and_short_pages() {
    const PORT: &str = "SINCO SMC-PAD-Master 28:1";
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    drive.app.pads.pattern = Some(pattern(vec![]));
    // 1/32: one page of 80 columns is half a bar, 16 cells of 120 ticks
    for _ in 0..2 {
        drive.app.pattern_view.division.change(true);
    }
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    pad(&mut drive, 15, M::NONE);
    assert_eq!(
        hits(&drive),
        vec![[1800, 0, 80, 0]],
        "pad V reaches step 16"
    );
    assert_eq!(
        drive.app.pattern_overview(&drive.keymap).first_cell,
        0,
        "the pads are the first 16 cells of the page"
    );
    // RIGHT moves to the next bar: the same pads edit the cells of that page
    drive.bytes(PORT, &[0xb0, 26, 127]);
    drive.bytes(PORT, &[0xb0, 26, 0]);
    drive.frame();
    assert_eq!(drive.app.pattern_view.cursor_cell, 32);
    assert_eq!(drive.app.pattern_overview(&drive.keymap).first_cell, 32);
    pad(&mut drive, 0, M::NONE);
    assert_eq!(
        hits(&drive),
        vec![[1800, 0, 80, 0], [32 * 120, 0, 80, 0]],
        "pad 1 is now the first step of bar 2"
    );
    // 1/32T: one page of 80 columns is one beat, 12 cells of 80 ticks
    drive.app.pattern_view.division.change(true);
    assert_eq!(drive.app.pattern_overview(&drive.keymap).first_cell, 24);
    drive.app.pattern_view.cursor_cell = 0;
    let history = drive.app.history.len();
    pad(&mut drive, 11, M::NONE);
    assert_eq!(
        hits(&drive).last(),
        Some(&[11 * 80, 0, 80, 0]),
        "pad F edits"
    );
    pad(&mut drive, 12, M::NONE);
    assert_eq!(
        drive.app.history.len(),
        history + 1,
        "pad Z has no step here"
    );
    assert_eq!(hits(&drive).len(), 3, "pad Z edits nothing");
    // 120 columns show two beats: 24 cells, and the pads reach the first 16
    drive.app.resize_help(120, 40);
    assert_eq!(drive.app.pattern_overview(&drive.keymap).first_cell, 0);
    pad(&mut drive, 12, M::NONE);
    assert_eq!(
        hits(&drive).last(),
        Some(&[12 * 80, 0, 80, 0]),
        "pad Z edits"
    );
    assert_eq!(drive.app.history.len(), history + 2);
}

/// Scenario "Pads mode switch keeps the pattern".
#[test]
fn pads_mode_switch_keeps_the_pattern() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 1, 90, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    let dirty = drive.app.session_dirty;
    sounds(&mut drive);
    assert_eq!(
        drive.app.session_dirty, dirty,
        "the switch marks nothing dirty"
    );
    assert!(drive.app.history.is_empty(), "the switch adds no Undo step");
    assert_eq!(
        hits(&drive),
        vec![[0, 1, 90, 0]],
        "the switch changes no hit"
    );
    // pads = sounds: pad Q is its own row at the time cursor
    assert!(presses(&pad(&mut drive, 4, M::NONE)).is_empty());
    assert_eq!(hits(&drive), vec![[0, 1, 90, 0], [0, 4, 80, 0]]);
    drive.tap(KeyCode::Esc, M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(
        !drive.app.pattern_view.pads_steps,
        "Step Edit opens in pads = sounds again"
    );
    assert_eq!(
        hits(&drive),
        vec![[0, 1, 90, 0], [0, 4, 80, 0]],
        "the edit stays"
    );
    pad(&mut drive, 4, M::NONE);
    assert_eq!(
        hits(&drive),
        vec![[0, 1, 90, 0]],
        "a pad is still its own row"
    );
    // a project change returns Step Edit to pads = steps
    drive.app.apply_session(session::Session::default());
    drive.app.pads.pattern = Some(pattern(vec![]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.pattern_view.pads_steps);
    pad(&mut drive, 4, M::NONE);
    assert_eq!(
        hits(&drive),
        vec![[960, 0, 80, 0]],
        "pad Q is step 5 of pad 1"
    );
}

/// One key press through the keyboard route, with or without the kitty protocol. A
/// terminal with key releases also reports the release.
fn key_event(drive: &mut Drive, code: KeyCode, modifiers: M, kitty: bool) -> Frame {
    let press = KeyEvent::new(code, modifiers);
    assert!(!drive.app.keyboard_event(
        &drive.keymap,
        &press,
        kitty,
        &mut drive.down,
        &mut drive.held,
        &mut drive.mods,
    ));
    let frame = drive.frame();
    if kitty {
        assert!(!drive.app.keyboard_event(
            &drive.keymap,
            &KeyEvent::new_with_kind(code, modifiers, KeyEventKind::Release),
            kitty,
            &mut drive.down,
            &mut drive.held,
            &mut drive.mods,
        ));
        drive.frame();
    }
    frame
}

/// Scenario "Tab switches the pads mode in Step Edit".
#[test]
fn tab_switches_the_pads_mode_in_step_edit() {
    for kitty in [true, false] {
        let mut drive = Drive::new();
        drive.app.pads.pattern = Some(pattern(vec![]));
        drive.tap(KeyCode::F(5), M::NONE);
        drive.tap(KeyCode::Enter, M::NONE);
        key_event(&mut drive, KeyCode::Tab, M::NONE, kitty);
        assert!(
            !drive.app.pattern_view.pads_steps,
            "Tab selects pads = sounds, kitty {kitty}"
        );
        key_event(&mut drive, KeyCode::Tab, M::NONE, kitty);
        assert!(
            drive.app.pattern_view.pads_steps,
            "Tab selects pads = steps, kitty {kitty}"
        );
        // Shift+Tab is the previous group: with two modes it is the same switch
        let (code, modifiers) = if kitty {
            (KeyCode::Tab, M::SHIFT)
        } else {
            (KeyCode::BackTab, M::SHIFT)
        };
        key_event(&mut drive, code, modifiers, kitty);
        assert!(
            !drive.app.pattern_view.pads_steps,
            "Shift+Tab switches too, kitty {kitty}"
        );
        // outside Step Edit, Tab does not change the pads mode
        drive.tap(KeyCode::Esc, M::NONE);
        drive.tap(KeyCode::Tab, M::NONE);
        assert!(!drive.app.pattern_view.pads_steps, "kitty {kitty}");
        // on Pads with the pad edit closed, Tab keeps the panel blocks
        drive.tap(KeyCode::F(2), M::NONE);
        let block = drive.app.pads.param;
        drive.tap(KeyCode::Tab, M::NONE);
        assert_ne!(drive.app.pads.param, block, "Tab turns the panel blocks");
        drive.tap(KeyCode::Tab, M::SHIFT);
        assert_eq!(drive.app.pads.param, block, "Shift+Tab turns them back");
    }
}

/// Scenario "Pads as steps beat plays on its steps".
#[test]
fn pads_as_steps_beat_plays_on_its_steps() {
    use engine::checks::{first_loud, first_non_finite, max_step, peak};
    const PORT: &str = "SINCO SMC-PAD-Master 28:1";
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    let wave = (0..8_000)
        .map(|index| {
            let attack = (index as f32 / 64.0).min(1.0);
            let release = ((8_000 - index) as f32 / 256.0).min(1.0);
            0.2 * attack * release
        })
        .collect();
    let tone = Arc::new(Sample::mono(wave));
    drive.load_pad(0, tone.clone(), "generated");
    drive.app.send(Command::SetPadSound {
        pad: 0,
        sound: Some(tone),
    });
    let mut raw = pattern(vec![]);
    raw.bars = 1;
    drive.app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    drive.app.pads.pattern = Some(raw);
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(
        drive.app.pattern_view.pads_steps,
        "Step Edit opens in pads = steps"
    );
    // Four beats of one bar, written only with SMC-PAD pads 1, 5, 9 and 13:
    // loud, medium, soft and loud, with the hit velocity.
    for (note, velocity) in [(48, 127), (44, 70), (40, 30), (36, 127)] {
        drive.bytes(PORT, &[0x99, note, velocity]);
        drive.bytes(PORT, &[0x89, note, 0]);
        drive.frame();
    }
    let velocities = drive
        .app
        .pads
        .pattern
        .as_ref()
        .unwrap()
        .hits
        .iter()
        .map(|hit| hit[2])
        .collect::<Vec<_>>();
    assert_eq!(velocities.len(), 4, "{velocities:?}");
    // Let the auditions of the new steps ring out before the transport starts.
    drive.render_blocks(750);
    drive.app.send(Command::TransportPlay);
    const BAR_BLOCKS: usize = 750;
    const BEAT: usize = 24_000;
    let (left, right) = drive.render_blocks(BAR_BLOCKS);
    let mut levels = Vec::new();
    for channel in [&left, &right] {
        assert_eq!(first_non_finite(channel), None);
        assert!(peak(channel) < 1.0, "no clipping");
        assert!(max_step(channel) < 0.05, "click: {}", max_step(channel));
        for beat in 0..4 {
            let at = beat * BEAT;
            let onset = first_loud(channel, at.saturating_sub(64)..at + 128, 1e-6).unwrap();
            assert!(onset.abs_diff(at) <= 1, "beat {beat}: onset {onset}");
        }
    }
    for beat in 0..4 {
        levels.push(peak(&left[beat * BEAT..beat * BEAT + 8_000]));
    }
    assert!(
        levels[2] < levels[1] && levels[1] < levels[0],
        "soft < medium < loud: {levels:?}"
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/176-pattern-steps.wav");
    engine::offline::write_wav(&path, 48_000, &left, &right).unwrap();
}
