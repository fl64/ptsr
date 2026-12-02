//! The list controls pick the target pad while a file is in hand (232).

use super::*;

/// Files in `sub/` with three sounds; the file `a.wav` is in hand.
fn hand_drive(source: Source) -> (Drive, TransitionFiles) {
    let files = TransitionFiles::new();
    let folder = files.0.join("sub");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["a.wav", "b.wav", "c.wav"] {
        std::fs::copy(files.0.join("tone.wav"), folder.join(name)).unwrap();
    }
    let mut drive = reach_drive_from(
        hold_drive(),
        panel::View::Files,
        Arc::new(Sample::mono(vec![0.2; 4800])),
    );
    drive.app.preview_on = false;
    drive.app.browser = browser::Browser::new(Some(folder.clone()));
    drive.app.loader = Some(loader::start(48_000));
    drive.app.pads.selected = 0;
    drive.frame();
    match source {
        Source::Keyboard => {
            drive.tap(KeyCode::Enter, M::NONE);
        }
        _ => labelled_cell(&mut drive, panel::View::Files, "take file"),
    }
    assert_eq!(drive.app.browser.in_hand, Some(folder.join("a.wav")));
    (drive, files)
}

fn list_stays(drive: &Drive) {
    assert!(drive.app.browser.dir.ends_with("sub"));
    assert_eq!(drive.app.browser.current().unwrap().name, "a.wav");
}

/// Hits the first pad of the grid and waits until the file lies on it.
fn place_on_first_pad(drive: &mut Drive, source: Source) -> usize {
    let abs = drive.app.pads.bank * PADS_PER_BANK;
    match source {
        Source::Keyboard => {
            drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Press);
            drive.key(KeyCode::Char('1'), M::NONE, KeyEventKind::Release);
        }
        _ => {
            drive.bytes(SMC, &[0x99, 35 + 13, 100]);
            drive.bytes(SMC, &[0x89, 35 + 13, 0]);
        }
    }
    drive.frame();
    let deadline = Instant::now() + Duration::from_secs(2);
    while drive.app.pads.file[abs].is_none() || drive.app.pads.loading[abs].is_some() {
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
    abs
}

/// Scenario "A file in hand gives the arrows to the target pad" (sample-loading).
#[test]
fn a_file_in_hand_gives_the_arrows_to_the_target_pad() {
    for source in [Source::Keyboard, Source::Button] {
        let (mut drive, _files) = hand_drive(source);
        if matches!(source, Source::Keyboard) {
            drive.tap(KeyCode::Down, M::NONE);
            assert_eq!(drive.app.pads.selected, 4, "one row down");
            list_stays(&drive);
            drive.tap(KeyCode::Right, M::NONE);
        } else {
            list_button(&mut drive, true);
        }
        assert_eq!(drive.app.pads.bank, 1, "{source:?}");
        list_stays(&drive);
        assert!(drive.app.browser.in_hand.is_some(), "{source:?}");
        let abs = place_on_first_pad(&mut drive, source);
        assert_eq!(abs, PADS_PER_BANK, "{source:?}");
        assert!(
            drive.app.pads.file[abs]
                .as_ref()
                .unwrap()
                .ends_with("a.wav")
        );

        // After the file goes back, the list keys move the list again.
        let (mut drive, _files) = hand_drive(source);
        if matches!(source, Source::Keyboard) {
            drive.tap(KeyCode::Esc, M::NONE);
        } else {
            hold(&mut drive, true);
            cell(&mut drive, panel_note(13));
            hold(&mut drive, false);
        }
        assert!(drive.app.browser.in_hand.is_none(), "{source:?}");
        if matches!(source, Source::Keyboard) {
            drive.tap(KeyCode::Down, M::NONE);
        } else {
            turn(&mut drive, 30, 65);
        }
        assert_eq!(drive.app.browser.current().unwrap().name, "b.wav");
        if matches!(source, Source::Keyboard) {
            drive.tap(KeyCode::Left, M::NONE);
        } else {
            list_button(&mut drive, false);
        }
        assert!(!drive.app.browser.dir.ends_with("sub"), "{source:?}");
    }
}

/// Scenario "Knob 1 selects the target of the file in hand" (sample-loading).
#[test]
fn knob_1_selects_the_target_of_the_file_in_hand() {
    let (mut drive, _files) = hand_drive(Source::Button);
    let roles = drive.app.smc_knob_strip(Instant::now()).unwrap().roles;
    assert_eq!(roles[0][0], ("pad", true), "knob 1 names the target");
    assert!(!roles[0][1].1, "knob 2 is not available");
    turn(&mut drive, 30, 65);
    turn(&mut drive, 30, 65);
    assert_eq!(drive.app.pads.selected, 2, "two pads forward");
    turn(&mut drive, 31, 65);
    assert_eq!(drive.app.pads.selected, 2, "knob 2 does nothing");
    turn(&mut drive, 33, 65);
    assert_eq!(drive.app.pads.bank, 1, "knob 4 selects the bank");
    list_stays(&drive);
    assert!(drive.app.browser.in_hand.is_some());
    let abs = place_on_first_pad(&mut drive, Source::Button);
    assert_eq!(abs, PADS_PER_BANK);
    assert!(
        drive.app.pads.file[abs]
            .as_ref()
            .unwrap()
            .ends_with("a.wav")
    );
}
