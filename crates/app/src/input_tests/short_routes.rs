//! Short routes (223): the Files knobs, a new project and tap tempo from the panel.

use super::*;
use std::time::Duration;

/// A Files screen on an SMC-PAD that lists `names` from a new folder.
/// The folder lives while the returned `TransitionFiles` lives.
fn files_drive(names: &[&str]) -> (Drive, TransitionFiles) {
    let files = TransitionFiles::new();
    let folder = files.0.join("letters");
    std::fs::create_dir_all(&folder).unwrap();
    for name in names {
        std::fs::copy(files.0.join("tone.wav"), folder.join(name)).unwrap();
    }
    let mut drive = reach_drive_from(
        hold_drive(),
        panel::View::Files,
        Arc::new(Sample::mono(vec![0.2; 4800])),
    );
    drive.app.preview_on = false;
    drive.app.browser = browser::Browser::new(Some(folder));
    drive.app.loader = Some(loader::start(48_000));
    (drive, files)
}

/// Scenario "Knob 2 jumps to a letter" (sample-loading).
#[test]
fn knob_2_jumps_to_a_letter() {
    let (mut drive, _files) = files_drive(&["amen.wav", "bass.wav", "bell.wav", "drum.wav"]);
    let name = |drive: &Drive| drive.app.browser.current().unwrap().name.clone();
    assert_eq!(name(&drive), "amen.wav");
    turn(&mut drive, 31, 65);
    assert_eq!(name(&drive), "bass.wav");
    assert_eq!(drive.last_notice().text, "letter B");
    turn(&mut drive, 31, 65);
    assert_eq!(name(&drive), "drum.wav");
    // back: the start of the B rows, then the A row
    turn(&mut drive, 31, 63);
    assert_eq!(name(&drive), "bass.wav");
    turn(&mut drive, 31, 63);
    assert_eq!(name(&drive), "amen.wav");
}

/// Scenario "Load to the pad that knob 3 selects" (sample-loading).
#[test]
fn load_to_the_pad_that_knob_3_selects() {
    let (mut drive, _files) = files_drive(&["kick.wav"]);
    drive.app.pads.selected = 0;
    turn(&mut drive, 32, 65);
    assert_eq!(drive.app.pads.selected, 1, "knob 3 selects pad 2");
    turn(&mut drive, 33, 65);
    assert_eq!(drive.app.pads.bank, 1, "knob 4 selects bank 2");
    turn(&mut drive, 33, 63);
    let target = drive.app.pads.selected_abs();
    assert_eq!(target, 1);
    labelled_cell(&mut drive, panel::View::Files, "load to pad");
    let deadline = Instant::now() + Duration::from_secs(2);
    while drive.app.pads.sound[target].is_none() {
        let replies: Vec<_> = drive.app.loader.as_ref().unwrap().1.try_iter().collect();
        for reply in replies {
            drive.app.loader_reply(reply);
        }
        drive.app.flush_audio();
        assert!(Instant::now() < deadline, "the file loads");
        drive.render_blocks(1);
        drive.frame();
        std::thread::yield_now();
    }
    assert_eq!(drive.app.screen, Screen::Pads);
    assert_eq!(drive.app.pads.selected_abs(), target, "Pads shows pad 2");
}

/// Scenario "New project with projects in the list" (projects).
#[test]
fn new_project_with_projects_in_the_list() {
    let files = TransitionFiles::new();
    let root = files.0.join("listed");
    std::fs::create_dir_all(root.join("beats")).unwrap();
    session::save_project(
        &root.join("beats/project.toml"),
        &session::Session::default(),
    )
    .unwrap();
    let mut drive = hold_drive();
    drive.app.paths.projects = root.clone();
    screens_cell(&mut drive, "project");
    assert!(
        !drive
            .app
            .project_picker
            .as_ref()
            .unwrap()
            .entries
            .is_empty()
    );
    hold(&mut drive, true);
    let panel = drive.app.panel_snapshot().unwrap();
    assert_eq!(panel.labels[0].as_deref(), Some("new project"));
    assert_eq!(panel.labels[15].as_deref(), Some("open"));
    cell(&mut drive, panel_note(1));
    hold(&mut drive, false);
    let name = format!(
        "{}-1",
        crate::browser::local_date(std::time::SystemTime::now())
    );
    assert_eq!(
        drive.app.project.as_ref().map(|p| p.name.clone()),
        Some(name.clone())
    );
    assert!(root.join(&name).join("project.toml").is_file());
    assert!(drive.app.project_picker.is_none());
}

/// Scenario "Tap tempo from the panel" (command-panel).
#[test]
fn tap_tempo_from_the_panel() {
    let mut drive = reach_drive_from(
        hold_drive(),
        panel::View::Pattern,
        Arc::new(Sample::mono(vec![0.2; 4800])),
    );
    let (page, slot) = panel::State::default()
        .label_slot(panel::View::Pattern, "tap tempo")
        .unwrap();
    hold(&mut drive, true);
    panel_page(&mut drive, page);
    let note = panel_note(slot);
    let start = Instant::now();
    for tap in 0..4 {
        let at = start + Duration::from_millis(500 * tap);
        drive
            .midi()
            .recorded_bytes_at(SMC, &[0x99, note, 100], &drive.project, at);
        drive
            .midi()
            .recorded_bytes_at(SMC, &[0x89, note, 0], &drive.project, at);
        drive.frame();
    }
    hold(&mut drive, false);
    assert!(
        (drive.app.transport.bpm - 120.0).abs() < 0.5,
        "{}",
        drive.app.transport.bpm
    );
}
