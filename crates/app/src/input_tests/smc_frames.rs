//! Change 219: apps for the screen catalogue that raw SMC-PAD input through the shipped
//! profile has brought into a mode, with the preset-3 panel latched or released.

use super::preset_walk::{audio_block, count_in, latch_drive, phase, record_pass};
use super::*;

/// The modes that the catalogue draws after SMC-PAD input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    PadEdit,
    FileInHand,
    Copy,
    Swap,
    Mark,
    Recording,
    Project,
    Learn,
    PatternRecord,
    CountIn,
    Erase,
    Finishing,
    StepEdit,
}

fn sound() -> Arc<Sample> {
    Arc::new(Sample::mono(
        (0..48_000)
            .map(|i| ((i % 128) as f32 - 64.0) / 256.0)
            .collect(),
    ))
}

/// The controller drive for `kind`, in its mode. `latched` taps PAD BANK once more.
fn drive_in(kind: Kind, latched: bool, files: &TransitionFiles) -> Drive {
    let view = match kind {
        Kind::FileInHand => panel::View::Files,
        _ => panel::View::Pads,
    };
    let mut drive = reach_drive_from(latch_drive(), view, sound());
    for (pad, name) in [(1, "snare"), (2, "tom")] {
        drive.load_pad(pad, sound(), name);
    }
    drive.app.browser.dir = "/offline/samples".into();
    drive.app.browser.entries = ["Drums", "kick.wav", "snare.wav"]
        .iter()
        .map(|name| browser::Entry {
            name: (*name).into(),
            is_dir: *name == "Drums",
            favorite: None,
        })
        .collect();
    drive.app.browser.selected = 1;
    drive.app.paths.projects = files.0.clone();
    drive.app.project = Some(Project {
        name: "A".into(),
        folder: files.0.join("A"),
    });
    drive.app.user_path = Some(files.0.join("config.toml"));
    drive.app.publish_midi(&drive.shared);
    if matches!(
        kind,
        Kind::PatternRecord | Kind::CountIn | Kind::Erase | Kind::Finishing | Kind::StepEdit
    ) {
        drive.app.apply_session(session::Session {
            pattern: Some("A1".into()),
            patterns: vec![session::PatternState {
                slot: "A1".into(),
                bars: 1,
                quantize: "1/16".into(),
                strength: 100,
                hits: vec![[0, 0, 100, 0], [960, 1, 100, 0]],
            }],
            ..Default::default()
        });
        for _ in 0..512 {
            audio_block(&mut drive);
            if drive.app.pending_audio.is_empty()
                && drive
                    .project
                    .ready
                    .load(std::sync::atomic::Ordering::Acquire)
                    == drive
                        .project
                        .epoch
                        .load(std::sync::atomic::Ordering::Acquire)
            {
                break;
            }
        }
    }
    // The catalogue frame draws the Chop data, so a chop exists; the screen stays as it was.
    let screen = drive.app.screen;
    drive.prepare_chop(sound(), 4);
    drive.app.screen = screen;
    match kind {
        Kind::PadEdit => {
            hold(&mut drive, true);
            list_button(&mut drive, true);
            assert_eq!(drive.app.panel_snapshot().unwrap().view, "PAD EDIT");
            labelled_press(&mut drive, panel::View::PadEdit, "envelope");
            // The page cell sets the knob page; it does not open keyboard pad edit.
            assert_eq!(drive.app.pads.param, pads::Param::Attack);
            hold(&mut drive, false);
        }
        Kind::FileInHand => {
            labelled_cell(&mut drive, panel::View::Files, "take file");
            assert!(drive.app.browser.in_hand.is_some());
        }
        Kind::Copy => {
            labelled_cell(&mut drive, panel::View::Pads, "copy pad");
            assert!(drive.app.copy_in_hand.is_some());
        }
        Kind::Swap => {
            labelled_cell(&mut drive, panel::View::Pads, "swap pads");
            assert!(drive.app.pad_in_hand.is_some());
        }
        Kind::Mark => {
            labelled_cell(&mut drive, panel::View::Pads, "mark pads");
            assert!(drive.app.pads.marking);
        }
        Kind::Recording => {
            drive.app.routed.input = Some("offline microphone".into());
            drive.app.paths.samples = files.0.join("samples");
            labelled_cell(&mut drive, panel::View::Pads, "rec mic");
            assert!(drive.app.recording.is_some());
        }
        Kind::Project => {
            screens_cell(&mut drive, "project");
            assert!(drive.app.project_picker.is_some());
        }
        Kind::Learn => {
            // Learn opens from the keyboard only; a knob turn is the next raw input.
            drive.tap(KeyCode::F(10), M::NONE);
            turn(&mut drive, 31, 65);
            assert!(drive.app.screen_learn.is_some());
        }
        Kind::CountIn => {
            count_in(&mut drive);
            assert_eq!(phase(&drive), Some(engine::capture::Phase::CountIn));
        }
        Kind::PatternRecord | Kind::Erase | Kind::Finishing => {
            record_pass(&mut drive);
            assert_eq!(phase(&drive), Some(engine::capture::Phase::Recording));
            if kind == Kind::Erase {
                labelled_cell(&mut drive, panel::View::Pattern, "erase hits");
                audio_block(&mut drive);
                assert!(drive.app.pattern_record_state().unwrap().erasing);
            } else if kind == Kind::Finishing {
                smc_button(&mut drive, 29);
                drive.render_blocks(1);
                drive.frame();
                assert_eq!(phase(&drive), Some(engine::capture::Phase::Finishing));
            }
        }
        Kind::StepEdit => {
            screens_cell(&mut drive, "pattern");
            labelled_cell(&mut drive, panel::View::Pattern, "place hits");
            assert!(drive.app.pattern_view.edit);
        }
    }
    if latched {
        hold(&mut drive, true);
        assert!(
            drive.app.panel.visible(),
            "{kind:?}: the tap shows the panel"
        );
    }
    drive
}

/// The app after the raw input, and a time shortly after it. The controller is the last input.
pub(crate) fn app(kind: Kind, latched: bool) -> (App, Instant) {
    let files = TransitionFiles::new();
    let mut drive = drive_in(kind, latched, &files);
    let midi = drive.app.midi.take();
    let app = std::mem::replace(&mut drive.app, tests::test_app());
    // The writer thread ends when the recorded MIDI handle drops; the drive joins it.
    drop(midi);
    let now = Instant::now();
    assert!(
        app.input_sources.last_is_smc(),
        "{kind:?}: SMC-PAD is the last input"
    );
    (app, now)
}
