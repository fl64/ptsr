//! Bound edits on a short pad region (230).

use super::*;

fn short_pad_drive(source: Source, frames: usize, region: Region) -> Drive {
    let mut drive = hold_drive();
    drive.load_pad(0, Arc::new(Sample::mono(vec![0.2; frames])), "sample");
    drive.app.pads.region[0] = region;
    drive.app.goto(Screen::Pads);
    drive.frame();
    match source {
        Source::Keyboard => {
            drive.tap(KeyCode::Enter, M::NONE);
            // SOURCE is the last page (237)
            drive.tap(KeyCode::BackTab, M::SHIFT);
            drive.tap(KeyCode::Down, M::NONE);
            drive.tap(KeyCode::Down, M::NONE);
            assert!(drive.app.edit);
            assert_eq!(drive.app.pads.param, pads::Param::End);
        }
        _ => {
            hold(&mut drive, true);
            labelled_press(&mut drive, panel::View::PadEdit, "source");
            hold(&mut drive, false);
        }
    }
    assert_eq!(drive.app.pads.page().0, "SOURCE");
    drive
}

/// Scenario "Edit the end of a short pad sound" (pad-playback).
#[test]
fn edit_the_end_of_a_short_pad_sound() {
    for source in [Source::Keyboard, Source::Button] {
        let mut drive = short_pad_drive(source, 240, Region::WHOLE);
        let (edit, before) = (drive.app.edit, drive.app.history.len());
        match source {
            Source::Keyboard => {
                drive.tap(KeyCode::Left, M::NONE);
            }
            _ => turn(&mut drive, 32, 63),
        }
        assert_eq!(drive.app.edit, edit, "{source:?}");
        assert_eq!(drive.app.pads.page().0, "SOURCE", "{source:?}");
        assert_eq!(drive.app.pads.region[0], Region::WHOLE, "{source:?}");
        assert_eq!(drive.app.history.len(), before, "{source:?}");
    }
}

/// Scenario "Keep a short stored pad region" (pad-playback).
#[test]
fn keep_a_short_stored_pad_region() {
    let region = Region {
        start: 1_000,
        end: 1_240,
    };
    for source in [Source::Keyboard, Source::Button] {
        let mut drive = short_pad_drive(source, 4_800, region);
        let (edit, before) = (drive.app.edit, drive.app.history.len());
        match source {
            Source::Keyboard => {
                drive.tap(KeyCode::Left, M::NONE);
                assert_eq!(drive.app.pads.region[0], region, "End, {source:?}");
                drive.tap(KeyCode::Up, M::NONE);
                drive.tap(KeyCode::Right, M::NONE);
            }
            _ => {
                turn(&mut drive, 32, 63);
                assert_eq!(drive.app.pads.region[0], region, "End, {source:?}");
                turn(&mut drive, 34, 65);
            }
        }
        assert_eq!(drive.app.edit, edit, "{source:?}");
        assert_eq!(drive.app.pads.region[0], region, "Start, {source:?}");
        assert_eq!(drive.app.history.len(), before, "{source:?}");
    }
}
