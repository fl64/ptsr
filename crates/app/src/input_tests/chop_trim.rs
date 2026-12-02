//! Change 218: a new chop of a trimmed pad covers the trim, and the trimmed pad keeps it.

use super::*;

const TRIM: Region = Region {
    start: 20_000,
    end: 70_000,
};

/// A recording on pad 1, trimmed to `TRIM`, selected on Pads.
fn trimmed_pad(preset: bool) -> Drive {
    let mut drive = if preset {
        bank_preset_drive()
    } else {
        hold_drive()
    };
    drive.prepare_chop(Arc::new(Sample::mono(vec![0.2; 96_000])), 1);
    drive.app.chop = None;
    drive.load_pad(0, Arc::new(Sample::mono(vec![0.2; 96_000])), "take");
    drive.app.pads.region[0] = TRIM;
    drive.app.pads.bank = 0;
    drive.app.pads.selected = 0;
    drive.app.goto(Screen::Pads);
    drive.frame();
    drive
}

fn open_chop(drive: &mut Drive, preset: bool) {
    if preset {
        hold(drive, true);
        labelled_press(drive, panel::View::Pads, "chop pad");
        hold(drive, false);
    } else {
        drive.tap(KeyCode::F(3), M::NONE);
    }
    assert_eq!(drive.app.screen, Screen::Chop);
}

/// Scenario "Chop inside the trim".
#[test]
fn chop_inside_the_trim() {
    for preset in [false, true] {
        let mut drive = trimmed_pad(preset);
        open_chop(&mut drive, preset);
        let c = drive.app.chop.as_ref().unwrap();
        assert_eq!(c.range, TRIM, "the region is the trim, preset {preset}");
        assert!(
            c.markers.is_empty(),
            "no cuts at the trim edges, preset {preset}"
        );
        assert_eq!(c.slices()[0].start, TRIM.start, "preset {preset}");
    }
}

/// Scenario "The trimmed pad keeps its trim after the slices go to other pads".
#[test]
fn the_trimmed_pad_keeps_its_trim_after_the_slices_go_to_other_pads() {
    for preset in [false, true] {
        let mut drive = trimmed_pad(preset);
        open_chop(&mut drive, preset);
        let c = drive.app.chop.as_mut().unwrap();
        for cut in [32_500, 45_000, 57_500] {
            c.ensure_cut(cut);
        }
        if preset {
            hold(&mut drive, true);
            labelled_press(&mut drive, panel::View::Chop, "to pads");
            assert_silent_target(&cell(&mut drive, panel_note(5)));
            hold(&mut drive, false);
        } else {
            drive.tap(KeyCode::Char('p'), M::NONE);
            drive.tap(KeyCode::Tab, M::NONE);
            drive.tap(KeyCode::Char('q'), M::NONE);
            drive.tap(KeyCode::Enter, M::NONE);
        }
        assert!(drive.app.ask.is_none(), "empty targets, preset {preset}");
        assert_eq!(
            drive.app.pads.region[0], TRIM,
            "pad 1 keeps its trim, preset {preset}"
        );
        assert!(drive.app.pads.link[0].is_none(), "preset {preset}");
        for pad in 4..8 {
            let r = drive.app.pads.region[pad];
            assert!(
                drive.app.pads.link[pad].is_some(),
                "pad {pad}, preset {preset}"
            );
            assert!(
                r.start >= TRIM.start && r.end <= TRIM.end,
                "pad {pad} plays inside the trim: {r:?}, preset {preset}"
            );
        }
    }
}

/// An existing chop of the file keeps its region and its cuts (218, task 1.3).
#[test]
fn an_existing_chop_keeps_its_region_and_cuts() {
    let mut drive = hold_drive();
    drive.prepare_chop(Arc::new(Sample::mono(vec![0.2; 96_000])), 4);
    let (range, cuts) = {
        let c = drive.app.chop.as_ref().unwrap();
        (c.range, c.markers.clone())
    };
    let file = drive.app.chop.as_ref().unwrap().file.clone();
    let sound = drive.app.chop.as_ref().unwrap().sound.clone();
    drive.app.pads.sound[0] = Some(sound);
    drive.app.pads.file[0] = Some(file);
    drive.app.pads.region[0] = TRIM;
    drive.app.pads.selected = 0;
    drive.app.goto(Screen::Pads);
    drive.frame();
    drive.tap(KeyCode::F(3), M::NONE);
    let c = drive.app.chop.as_ref().unwrap();
    assert_eq!(c.range, range);
    assert_eq!(c.markers, cuts);
}
