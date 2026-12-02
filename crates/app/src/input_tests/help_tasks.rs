//! F1 by tasks (178): recipes, KEYS groups and the details line, through real input.

use super::*;
use crate::help::Page;

const PORT: &str = "SINCO SMC-PAD-Master 28:1";

fn pattern(hits: Vec<[u32; 4]>) -> session::PatternState {
    session::PatternState {
        slot: "A1".into(),
        bars: 1,
        quantize: "1/16".into(),
        strength: 100,
        hits,
    }
}

fn recipe_titles(drive: &Drive) -> Vec<&'static str> {
    drive
        .app
        .recipes()
        .iter()
        .map(|recipe| recipe.title)
        .collect()
}

/// The control column of the steps of a recipe. Only the selected recipe shows its
/// steps (220), so the helper reads them with that recipe selected.
fn step_keys(drive: &Drive, title: &str) -> Vec<String> {
    let recipes = drive.app.recipes();
    let index = recipes
        .iter()
        .position(|recipe| recipe.title == title)
        .unwrap();
    let rows = drive.app.task_rows_selected(&drive.keymap, index);
    let at = rows
        .iter()
        .position(|(key, text)| key.is_empty() && text.ends_with(title))
        .unwrap();
    rows[at + 1..]
        .iter()
        .take_while(|(key, _)| !key.is_empty())
        .map(|(key, _)| key.clone())
        .collect()
}

/// The heading above the row whose text is `text`.
fn heading_of(rows: &[(String, String)], text: &str) -> Option<String> {
    let at = rows.iter().position(|(_, row)| row == text)?;
    rows[..at]
        .iter()
        .rev()
        .find(|(key, _)| key.is_empty())
        .map(|(_, heading)| heading.clone())
}

/// Scenario "F1 opens on the tasks of the current screen".
#[test]
fn f1_opens_on_the_tasks_of_the_current_screen() {
    for screen in Screen::ALL {
        let mut drive = Drive::new();
        drive.app.goto(screen);
        drive.tap(KeyCode::F(1), M::NONE);
        assert!(drive.app.help_open);
        assert_eq!(drive.app.help_overlay.page, Page::Tasks, "{screen:?}");
        let rows = drive.app.task_rows(&drive.keymap);
        let first = recipe_titles(&drive)[0];
        assert_eq!(rows[0], (String::new(), format!("▸ {first}")), "{screen:?}");
    }
    let mut drive = Drive::new();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(1), M::NONE);
    assert_eq!(drive.app.help_overlay.page, Page::Tasks);
    assert_eq!(
        recipe_titles(&drive),
        [
            "Record a beat",
            "Write steps",
            "Change one hit",
            "Erase a pad",
            "Bars, tempo, grid",
            "Undo"
        ]
    );
}

/// Scenario "Recipes follow the effective bindings".
#[test]
fn recipes_follow_the_effective_bindings() {
    let mut drive = Drive::new();
    drive
        .keymap
        .overlay("[global]\n\"Ctrl+R\" = \"none\"\nF9 = \"pattern.record\"\n")
        .unwrap();
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(1), M::NONE);
    let keys = step_keys(&drive, "Record a beat");
    assert_eq!(keys[0], "F9");
    assert_eq!(keys[2], "F9");
    let rows = drive.app.task_rows(&drive.keymap);
    assert!(
        rows.iter().all(|(key, _)| !key.contains("Ctrl+R")),
        "{rows:?}"
    );
}

/// Scenario "Recipes name SMC-PAD controls after a controller input".
#[test]
fn recipes_name_smc_pad_controls_after_a_controller_input() {
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_smc_setup();
    drive.app.pads.pattern = Some(pattern(vec![[0, 0, 100, 0]]));
    drive.tap(KeyCode::F(5), M::NONE);
    drive.tap(KeyCode::F(1), M::NONE);
    assert_eq!(step_keys(&drive, "Record a beat")[0], "Ctrl+R");
    // A knob turn makes the SMC-PAD the last input; on THIS SCREEN it selects a recipe.
    drive.bytes(PORT, &[0xb0, 30, 65]);
    drive.frame();
    assert!(drive.app.input_sources.last_is_smc());
    assert_eq!(drive.app.help_overlay.recipe, 1);
    let record = step_keys(&drive, "Record a beat");
    assert_eq!(record, ["RECORD", "pads", "RECORD"]);
    let length = step_keys(&drive, "Bars, tempo, grid");
    assert!(length.iter().any(|key| key.contains("knob")), "{length:?}");
    // A key press makes the keyboard the last input again.
    drive.tap(KeyCode::Up, M::NONE);
    assert_eq!(drive.app.help_overlay.recipe, 0);
    assert_eq!(step_keys(&drive, "Record a beat")[0], "Ctrl+R");
}

/// Scenario "Pitch Gate details open under its recipe".
#[test]
fn pitch_gate_details_open_under_its_recipe() {
    let more = |drive: &Drive| {
        drive
            .app
            .task_rows(&drive.keymap)
            .iter()
            .any(|(key, text)| key == "more" && text.contains("linked slices"))
    };
    // Keyboard: Down to the recipe, Enter opens and closes the details.
    let mut drive = Drive::new();
    drive.tap(KeyCode::F(1), M::NONE);
    assert!(!more(&drive), "closed when F1 opens");
    let index = recipe_titles(&drive)
        .iter()
        .position(|title| *title == "Pad setup")
        .unwrap();
    for _ in 0..index {
        drive.tap(KeyCode::Down, M::NONE);
    }
    let before = drive.seen();
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(more(&drive));
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(!more(&drive));
    assert_eq!(drive.seen(), before);
    drive.tap(KeyCode::Enter, M::NONE);
    drive.tap(KeyCode::Esc, M::NONE);
    drive.tap(KeyCode::F(1), M::NONE);
    assert!(!more(&drive), "closed again on the next opening");

    // SMC-PAD: knob 1 selects the recipe, P4 opens and closes the details.
    // With PAD BANK `Off`, second-layer notes are panel cells without a hold.
    let mut drive = Drive::smc_offline();
    drive.app.midi_gestures.smc_pad_bank_opens_panel = false;
    drive.midi().set_pad_bank_shortcut(false);
    drive.midi().recorded_smc_setup();
    drive.frame();
    drive.tap(KeyCode::F(1), M::NONE);
    for _ in 0..index {
        drive.bytes(PORT, &[0xb0, 30, 65]);
        drive.frame();
    }
    assert_eq!(drive.app.help_overlay.recipe, index);
    let p4 = |drive: &mut Drive| {
        // P4 is panel cell 16, the second-layer note 55.
        drive.bytes(PORT, &[0x99, 55, 100]);
        drive.bytes(PORT, &[0x89, 55, 0]);
        drive.frame();
    };
    p4(&mut drive);
    assert!(more(&drive));
    p4(&mut drive);
    assert!(!more(&drive));
    assert!(drive.app.help_open);
}

/// Scenario "Undo and tap tempo sit in their task groups".
#[test]
fn undo_and_tap_tempo_sit_in_their_task_groups() {
    let undo = crate::describe(Action::Undo);
    let tap = crate::describe(Action::TapTempo);
    let mut drive = Drive::new();
    let rows = drive.app.full_help_keys(&drive.keymap, true);
    assert_eq!(
        heading_of(&rows, &undo).as_deref(),
        Some("ALL SCREENS · EDIT")
    );
    assert_eq!(
        heading_of(&rows, &tap),
        None,
        "Pads does not list a Pattern key"
    );
    drive.tap(KeyCode::F(5), M::NONE);
    let rows = drive.app.full_help_keys(&drive.keymap, true);
    assert_eq!(
        heading_of(&rows, &undo).as_deref(),
        Some("ALL SCREENS · EDIT")
    );
    assert_eq!(heading_of(&rows, &tap).as_deref(), Some("PATTERN · PLAY"));
}

/// Scenario "Keys tab uses two columns at 120 columns".
#[test]
fn keys_tab_uses_two_columns_at_120_columns() {
    let drive = Drive::new();
    let rows = drive.app.full_help_keys(&drive.keymap, true);
    assert_eq!(tui::help_key_layout(&rows, 118, false).1, 2);
    assert_eq!(tui::help_key_layout(&rows, 78, false).1, 1);
    assert_eq!(
        tui::help_key_layout(&rows, 118, true).1,
        1,
        "THIS SCREEN stays one column"
    );
    let headings: Vec<&str> = rows
        .iter()
        .filter(|(key, _)| key.is_empty())
        .map(|(_, text)| text.as_str())
        .collect();
    let first_shared = headings
        .iter()
        .position(|heading| heading.starts_with("ALL SCREENS"))
        .unwrap();
    assert!(
        headings[..first_shared]
            .iter()
            .all(|h| h.starts_with("PADS · "))
    );
    assert!(
        headings[first_shared..]
            .iter()
            .all(|h| !h.starts_with("PADS · ")),
        "{headings:?}"
    );
}

fn shown_keys(rows: &[(String, String)]) -> String {
    rows.iter()
        .map(|(key, _)| key.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn display(key: &str) -> String {
    key.replace("PageUp", "PgUp")
        .replace("PageDown", "PgDn")
        .replace("Backspace", "Bksp")
        .replace("Up", "↑")
        .replace("Down", "↓")
        .replace("Left", "←")
        .replace("Right", "→")
}

/// Scenario "Every current action appears in F1".
#[test]
fn every_current_action_appears_in_f1() {
    for screen in Screen::ALL {
        for overview in [false, true] {
            if overview && screen != Screen::Pads {
                continue;
            }
            let mut drive = Drive::new();
            drive.app.goto(screen);
            drive.app.pattern_view.overview = overview;
            // Settings help follows the active tab (157): an action shows on the tab where it acts.
            let tabs = if screen == Screen::Settings {
                0..4
            } else {
                0..1
            };
            let mut shown = String::new();
            for tab in tabs {
                if screen == Screen::Settings {
                    drive.app.settings_tab = tab;
                }
                let keys = drive.app.full_help_keys(&drive.keymap, true);
                let tasks = drive.app.task_rows(&drive.keymap);
                shown.push_str(&format!(" {} {}", shown_keys(&keys), shown_keys(&tasks)));
            }
            for (key, action) in drive.keymap.bindings(screen) {
                if matches!(action, Action::BankSelect(n) if n > 0)
                    || (!overview && crate::help_tasks::pattern_only(action))
                    || (overview && crate::pattern_view::is_pad_edit_action(action))
                    || key.chars().count() == 1 && "1234QWERASDFZXCV".contains(&key.to_uppercase())
                {
                    continue;
                }
                assert!(
                    shown.contains(&key) || shown.contains(&display(&key)),
                    "{screen:?} overview={overview}: {key} ({action:?}) is not in F1"
                );
            }
        }
    }
}

/// Scenario "No action appears under another screen".
#[test]
fn no_action_appears_under_another_screen() {
    for screen in Screen::ALL {
        let mut drive = Drive::new();
        drive.app.goto(screen);
        let rows = drive.app.full_help_keys(&drive.keymap, true);
        let mut heading = String::new();
        for (key, text) in &rows {
            if key.is_empty() {
                heading = text.clone();
                continue;
            }
            if !heading.starts_with(&format!("{} · ", screen.title())) {
                continue;
            }
            for action in [
                Action::TapTempo,
                Action::PatternStepEdit,
                Action::PatternOverviewEmptyToggle,
            ] {
                assert_ne!(
                    text,
                    &crate::describe(action),
                    "{screen:?}: a Pattern screen key under {heading}"
                );
            }
        }
    }
}
