//! One SMC-PAD project from an empty folder to reopened playback.

use super::*;
use engine::capture::Phase;
use std::sync::atomic::Ordering::Acquire;
use std::time::Duration;

fn start(config: &Path, projects: &Path, samples: &Path) -> Drive {
    let mut drive = Drive::with_saved_bindings_and_smc(true, Some(config), true);
    drive.app.paths.projects = projects.into();
    drive.app.paths.samples = samples.into();
    drive.app.browser = browser::Browser::new(Some(samples.into()));
    drive.app.loader = Some(loader::start(48_000));
    drive.midi().recorded_smc_setup();
    drive.frame();
    drive
}

fn ready(drive: &Drive) -> bool {
    !drive.app.restoring_project
        && drive.app.pending_audio.is_empty()
        && drive.project.ready.load(Acquire) == drive.project.epoch.load(Acquire)
}

fn advance_until(drive: &mut Drive, name: &str, predicate: impl Fn(&Drive) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let replies: Vec<_> = drive.app.loader.as_ref().unwrap().1.try_iter().collect();
        for reply in replies {
            drive.app.loader_reply(reply);
        }
        drive.app.finish_project_restore();
        drive.app.flush_audio();
        if predicate(drive) {
            break;
        }
        assert!(Instant::now() < deadline, "waiting for {name}");
        drive.render_blocks(1);
        drive.frame();
        std::thread::yield_now();
    }
    drive.frame();
}

fn button(drive: &mut Drive, cc: u8) {
    drive.bytes(SMC, &[0xb0, cc, 127]);
    drive.bytes(SMC, &[0xb0, cc, 0]);
    drive.frame();
}

fn exit(drive: &mut Drive, hold_panel: bool) {
    if hold_panel {
        screens_cell(drive, "exit");
    } else {
        cell(drive, panel_note(1));
        assert!(drive.app.panel.visible());
        list_button(drive, false);
        cell(drive, panel_note(12));
    }
    assert!(matches!(drive.app.ask, Some(Ask::Exit { .. })));
    cell(drive, 39);
    assert!(drive.app.quit_requested);
    assert!(drive.app.try_finish_exit());
}

/// Scenario "The first project survives a controller-only cycle" (controller-reach).
#[test]
fn the_first_project_survives_a_controller_only_cycle() {
    let files = TransitionFiles::new();
    let projects = files.0.join("empty-projects");
    let samples = files.0.join("test-samples");
    std::fs::create_dir(&projects).unwrap();
    std::fs::create_dir(&samples).unwrap();
    std::fs::copy(files.0.join("tone.wav"), samples.join("tone.wav")).unwrap();
    let config = files.0.join("config.toml");
    std::fs::write(&config, "").unwrap();

    let mut drive = start(&config, &projects, &samples);
    assert!(drive.app.project.is_none());
    screens_cell(&mut drive, "project");
    assert!(
        drive
            .app
            .project_picker
            .as_ref()
            .unwrap()
            .entries
            .is_empty()
    );
    action_cell(&mut drive, 16);
    let project = drive
        .app
        .project
        .as_ref()
        .expect("P4 creates a project")
        .folder
        .clone();
    assert_eq!(project.parent(), Some(projects.as_path()));
    let file = project.join("project.toml");
    assert!(file.is_file());
    advance_until(&mut drive, "new project ready", ready);

    screens_cell(&mut drive, "files");
    assert_eq!(drive.app.screen, Screen::Files);
    assert_eq!(
        drive.app.browser.selected_file(),
        Some(samples.join("tone.wav"))
    );
    labelled_cell(&mut drive, panel::View::Files, "load to pad");
    advance_until(&mut drive, "file load", |d| d.app.pads.sound[0].is_some());
    screens_cell(&mut drive, "pads");
    labelled_cell(&mut drive, panel::View::Pads, "chop pad");
    assert_eq!(drive.app.screen, Screen::Chop);
    labelled_cell(&mut drive, panel::View::Chop, "auto cut");
    labelled_cell(&mut drive, panel::View::Chop, "auto cut");
    assert!(drive.app.chop.as_ref().unwrap().slices().len() > 1);
    manual_cell(&mut drive);
    assert!(drive.app.plan.is_some());
    cell(&mut drive, 49);
    assert!(drive.app.pads.link[1].is_some(), "on the pad at once");
    action_cell(&mut drive, 13);
    assert!(drive.app.plan.is_none());
    let region = drive.app.pads.region[1];
    assert!(drive.app.pads.link[1].is_some());

    screens_cell(&mut drive, "pads");
    cell(&mut drive, 49);
    labelled_cell(&mut drive, panel::View::PadEdit, "tone");
    labelled_cell(&mut drive, panel::View::PadEdit, "tone");
    let original = drive.app.pads.volume_db[1];
    turn(&mut drive, 36, 63);
    let level = drive.app.pads.volume_db[1];
    assert_ne!(level, original);
    action_cell(&mut drive, 13);

    screens_cell(&mut drive, "fx");
    assert_eq!(drive.app.screen, Screen::Fx);
    let original = drive.app.pads.fx[0].return_level;
    turn(&mut drive, 35, 63);
    let fx = drive.app.pads.fx[0].return_level;
    assert_ne!(fx, original);

    screens_cell(&mut drive, "pattern");
    assert!(drive.app.pattern_view.overview);
    assert!(drive.app.pads.pattern.is_none());
    button(&mut drive, 29);
    advance_until(&mut drive, "end of the A1 count-in", |d| {
        d.app
            .pattern_record_state()
            .is_some_and(|state| state.phase == Phase::Recording)
    });
    cell(&mut drive, 49);
    drive.render_blocks(2);
    drive.app.flush_audio();
    button(&mut drive, 29);
    advance_until(&mut drive, "one finished A1 hit", |d| {
        d.app
            .pads
            .pattern
            .as_ref()
            .is_some_and(|pattern| pattern.hits.len() == 1)
            && d.app
                .pattern_record_state()
                .is_none_or(|state| state.phase == Phase::Idle)
    });
    let pattern = drive.app.pads.pattern.clone();
    assert_eq!(pattern.as_ref().unwrap().hits[0][1], 1);
    button(&mut drive, 28);
    let before = std::fs::read(&file).unwrap();
    screens_cell(&mut drive, "save");
    advance_until(&mut drive, "saved project", |d| {
        d.app.session_dirty.is_none()
    });
    assert_ne!(std::fs::read(&file).unwrap(), before);
    assert_eq!(
        session::load_existing(&file).unwrap().patterns,
        vec![pattern.clone().unwrap()]
    );
    exit(&mut drive, true);
    let map = drive.app.learned["SMC-PAD"].clone();
    drop(drive);

    let mut gestures = config::load_from(&config).config.midi_gestures;
    gestures.smc_pad_bank_opens_panel = false;
    config::save_section(&config, "midi_gestures", &gestures).unwrap();
    let mut drive = start(&config, &projects, &samples);
    assert_eq!(drive.app.learned["SMC-PAD"], map);
    assert!(!drive.app.smc_panel_hold_available());
    assert!(drive.app.project.is_none());
    cell(&mut drive, panel_note(1));
    assert!(drive.app.panel.visible());
    list_button(&mut drive, false);
    cell(&mut drive, panel_note(6));
    assert!(drive.app.project_picker.is_some());
    cell(&mut drive, 55);
    assert_eq!(drive.app.project.as_ref().unwrap().folder, project);
    advance_until(&mut drive, "restored sounds", |d| {
        ready(d) && d.app.pads.sound[1].is_some()
    });
    assert_eq!(drive.app.pads.region[1], region);
    assert_eq!(drive.app.pads.volume_db[1], level);
    assert_eq!(drive.app.pads.fx[0].return_level, fx);
    assert_eq!(drive.app.pads.pattern, pattern);
    cell(&mut drive, 49);
    assert!(!drive.app.panel.visible());
    let (left, right) = drive.render_blocks(4);
    assert!(
        left.iter()
            .chain(&right)
            .all(|x| x.is_finite() && x.abs() <= 1.0)
    );
    assert!(
        left.iter().chain(&right).any(|x| x.abs() > 0.001),
        "a restored slice plays"
    );
    drive.render_blocks(64);
    cell(&mut drive, panel_note(1));
    list_button(&mut drive, false);
    cell(&mut drive, panel_note(3));
    assert!(drive.app.pattern_view.overview);
    cell(&mut drive, 51);
    let (left, right) = drive.render_blocks(2);
    assert!(left.iter().chain(&right).all(|x| x.abs() < 0.0001));
    button(&mut drive, 27);
    let (left, right) = drive.render_blocks(752);
    assert!(drive.app.transport_state().playing);
    assert!(
        left.iter()
            .chain(&right)
            .all(|x| x.is_finite() && x.abs() <= 1.0)
    );
    assert!(
        left.iter().chain(&right).any(|x| x.abs() > 0.001),
        "restored A1 plays"
    );
    exit(&mut drive, false);
}
