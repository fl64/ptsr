//! The Pattern screen keys of change 176 through the real keyboard paths.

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

fn hits(drive: &Drive) -> Vec<[u32; 4]> {
    drive.app.pads.pattern.as_ref().unwrap().hits.clone()
}

fn cursor(drive: &Drive) -> usize {
    drive.app.pattern_overview(&drive.keymap).cursor.unwrap()
}

/// Scenario "Pattern screen keys act with the right hand".
#[test]
fn pattern_screen_keys_act_with_the_right_hand() {
    for russian in [false, true] {
        let key = |en: char, ru: char| KeyCode::Char(if russian { ru } else { en });
        let mut drive = Drive::new();
        drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0], [240, 1, 90, 0]]));
        drive.tap(KeyCode::F(5), M::NONE);
        let pad = drive.app.pads.snapshot(0);
        let per_bar = drive.app.pattern_view.division.cells_per_bar() as usize;
        drive.tap(key('l', 'д'), M::NONE);
        assert_eq!(cursor(&drive), 1, "L steps right ({russian})");
        drive.tap(key('j', 'о'), M::NONE);
        assert_eq!(cursor(&drive), 0, "J steps left ({russian})");
        drive.tap(key('k', 'л'), M::NONE);
        assert_eq!(
            drive.app.pads.selected, 1,
            "K selects the next row ({russian})"
        );
        drive.tap(key('i', 'ш'), M::NONE);
        assert_eq!(
            drive.app.pads.selected, 0,
            "I selects the row above ({russian})"
        );
        drive.tap(key('o', 'щ'), M::NONE);
        assert_eq!(cursor(&drive), per_bar, "O moves a bar page ({russian})");
        drive.tap(key('u', 'г'), M::NONE);
        assert_eq!(cursor(&drive), 0, "U moves a bar page back ({russian})");
        let division = drive.app.pattern_view.division;
        drive.tap(key('y', 'н'), M::NONE);
        assert_ne!(
            drive.app.pattern_view.division, division,
            "Y is a finer view"
        );
        drive.tap(key('h', 'р'), M::NONE);
        assert_eq!(
            drive.app.pattern_view.division, division,
            "H is a coarser view"
        );
        let taps = drive.app.transport.taps.len();
        let frame = drive.tap(key('b', 'и'), M::ALT);
        assert_eq!(
            drive.app.transport.taps.len(),
            taps + 1,
            "Alt+B taps ({russian})"
        );
        assert!(!frame.commands().iter().any(|command| matches!(
            command,
            Command::PadPress { .. } | Command::PadRelease { .. }
        )));
        assert_eq!(drive.app.pads.bank, 0);
        assert!(
            drive.app.pads.snapshot(0) == pad,
            "no pad parameter changes"
        );
        assert_eq!(hits(&drive), vec![[0, 0, 100, 0], [240, 1, 90, 0]]);
    }
}

/// Scenario "Pattern screen keys follow owner bindings".
#[test]
fn pattern_screen_keys_follow_owner_bindings() {
    let mut drive = Drive::new();
    drive
        .keymap
        .overlay("[screens.pads]\nP = \"bank.next\"\n\"Alt+B\" = \"none\"\n")
        .unwrap();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    let per_bar = drive.app.pattern_view.division.cells_per_bar() as usize;
    drive.tap(KeyCode::Char('p'), M::NONE);
    assert_eq!(cursor(&drive), per_bar, "the owner key moves the bar page");
    assert_eq!(drive.app.pads.bank, 0);
    let taps = drive.app.transport.taps.len();
    drive.tap(KeyCode::Char('b'), M::ALT);
    assert_eq!(drive.app.transport.taps.len(), taps, "Alt+B is none");
    let next = drive.app.help_bindings(&drive.keymap, Action::BankNext);
    assert!(next.iter().any(|key| key == "P"), "{next:?}");
    assert!(
        drive
            .app
            .help_bindings(&drive.keymap, Action::TapTempo)
            .is_empty()
    );
}

/// Scenario "Old pattern keys act and name the new key".
#[test]
fn old_pattern_keys_act_and_name_the_new_key() {
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Char('n'), M::ALT);
    assert!(drive.app.pattern_panel.is_some(), "Alt+N still opens setup");
    assert_eq!(drive.last_notice().text, "setup moved to N");
    drive.tap(KeyCode::Char('n'), M::ALT);
    let division = drive.app.pattern_view.division;
    drive.tap(KeyCode::Up, M::ALT);
    assert_ne!(
        drive.app.pattern_view.division, division,
        "Alt+Up still changes the view"
    );
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(drive.app.pattern_view.edit, "F7 still opens Step Edit");
    assert_eq!(drive.last_notice().text, "step edit moved to Enter");
}

/// Scenario "Owner bindings hide the moved-key notice".
#[test]
fn owner_bindings_hide_the_moved_key_notice() {
    let mut drive = Drive::new();
    drive
        .keymap
        .overlay("[screens.pads]\nF7 = \"pattern.step_edit\"\n")
        .unwrap();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    let before = drive.app.notices.history().len();
    drive.tap(KeyCode::F(7), M::NONE);
    assert!(drive.app.pattern_view.edit);
    assert!(
        drive
            .app
            .notices
            .history()
            .iter()
            .take(drive.app.notices.history().len() - before)
            .all(|notice| !notice.text.contains(" moved to ")),
        "the owner binding shows no moved-key notice"
    );
}

/// Scenario "Step Edit help follows the pads mode".
#[test]
fn step_edit_help_follows_the_pads_mode() {
    const PORT: &str = "SINCO SMC-PAD-Master 28:1";
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Enter, M::NONE);
    let help = |drive: &Drive| {
        drive
            .app
            .pattern_help_groups(&drive.keymap, vec![], None, true)
            .into_iter()
            .flat_map(|group| group.items)
            .collect::<Vec<_>>()
    };
    let steps = help(&drive);
    assert!(
        steps
            .iter()
            .any(|(key, label)| key == "Tab" && label == "pads = steps")
    );
    assert!(
        steps
            .iter()
            .any(|(key, label)| key.contains("Enter") && label == "leave")
    );
    drive.tap(KeyCode::Tab, M::NONE);
    let sounds = help(&drive);
    assert!(
        sounds
            .iter()
            .any(|(key, label)| key == "Tab" && label == "pads = sounds")
    );
    // A playing-layer pad hit makes the SMC-PAD the last input.
    drive.bytes(PORT, &[0x99, 36, 100]);
    drive.bytes(PORT, &[0x89, 36, 0]);
    drive.frame();
    let smc = help(&drive);
    assert!(
        smc.iter()
            .any(|(key, label)| key == "PAD BANK P1" && label == "place off"),
        "{smc:?}"
    );
    let full = drive.app.full_help_keys(&drive.keymap, true);
    for key in ["J", "I", "U", "Y", "Bksp", "Ctrl+Bksp"] {
        assert!(
            full.iter()
                .any(|(keys, _)| keys.split([' ', '/']).any(|k| k == key)),
            "{key}: {full:?}"
        );
    }
}

/// Scenario "Backspace deletes one hit at the cursor".
#[test]
fn backspace_deletes_one_hit_at_the_cursor() {
    let mut drive = Drive::new();
    let rows = vec![[0, 0, 100, 0], [0, 1, 90, 0]];
    drive.app.pads.pattern = Some(pattern(rows.clone()));
    drive.app.pads.selected = 1;
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Backspace, M::NONE);
    assert_eq!(hits(&drive), vec![[0, 0, 100, 0]], "one snare hit goes");
    drive.tap(KeyCode::Char('l'), M::NONE);
    drive.tap(KeyCode::Backspace, M::NONE);
    assert_eq!(hits(&drive), vec![[0, 0, 100, 0]]);
    assert!(
        drive.last_notice().text.contains("no hit"),
        "{}",
        drive.last_notice().text
    );
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(hits(&drive), rows, "Ctrl+Z restores the hit");
}

/// Scenario "Clear a row after a question".
#[test]
fn clear_a_row_after_a_question() {
    let mut drive = Drive::new();
    let rows = vec![
        [0, 2, 60, 0],
        [240, 2, 60, 0],
        [480, 2, 60, 0],
        [0, 0, 100, 0],
    ];
    drive.app.pads.pattern = Some(pattern(rows.clone()));
    drive.app.pads.selected = 2;
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::Backspace, M::CONTROL);
    assert!(drive.app.ask.is_some(), "Ctrl+Backspace asks first");
    drive.tap(KeyCode::Esc, M::NONE);
    assert!(drive.app.ask.is_none());
    assert_eq!(hits(&drive), rows, "No keeps the hat row");
    drive.tap(KeyCode::Backspace, M::CONTROL);
    drive.tap(KeyCode::Enter, M::NONE);
    assert_eq!(
        hits(&drive),
        vec![[0, 0, 100, 0]],
        "Yes clears only the hat row"
    );
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(hits(&drive), rows, "one Ctrl+Z restores the row");
}
