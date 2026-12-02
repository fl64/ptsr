//! A swap keeps its source while the target loads (233).

use super::*;

/// Scenario "A swap can retry or cancel after a loading refusal" (pad-assignment).
#[test]
fn a_swap_can_retry_or_cancel_after_a_loading_refusal() {
    use std::sync::mpsc;
    let sound = Arc::new(Sample::mono(vec![0.25; 1024]));
    // None: keyboard; Some(false): SMC-PAD with the PAD BANK hold; Some(true): preset 3.
    for controller in [None, Some(false), Some(true)] {
        for cancel in [false, true] {
            let mut drive = match controller {
                Some(true) => super::preset_walk::latch_drive(),
                Some(false) => hold_drive(),
                None => Drive::offline(),
            };
            drive.load_pad(0, sound.clone(), "source");
            drive.load_pad(1, sound.clone(), "target");
            drive.app.pads.selected = 0;
            let (requests, pending) = mpsc::channel();
            let (_, replies) = mpsc::channel();
            drive.app.loader = Some((requests, replies));
            drive.app.load_pad(1, "new.wav".into(), Region::WHOLE);
            let load = pending.try_recv().unwrap();
            match controller {
                None => {
                    drive.tap(KeyCode::Char('x'), M::CONTROL);
                }
                Some(_) => labelled_cell(&mut drive, panel::View::Pads, "swap pads"),
            }
            assert_eq!(drive.app.pad_in_hand, Some(0), "{controller:?}");
            // Pad 2: key 2 or the device pad printed 14.
            let target_hit = |drive: &mut Drive| match controller {
                None => drive.tap(KeyCode::Char('2'), M::NONE),
                Some(_) => cell(drive, 35 + 14),
            };
            let refused = target_hit(&mut drive);
            assert_silent_target(&refused);
            assert_eq!(drive.app.pad_in_hand, Some(0), "{controller:?}");
            assert_eq!(drive.app.pads.selected_abs(), 0);
            assert_eq!(drive.app.pads.file[0], Some("source.wav".into()));
            assert_eq!(drive.app.pads.file[1], Some("target.wav".into()));
            assert!(drive.app.history.is_empty());
            let mode = drive.app.mode_line(Instant::now()).unwrap();
            assert!(mode.contains("SWAP") && mode.contains("cancel"), "{mode}");

            if cancel {
                match controller {
                    None => {
                        drive.tap(KeyCode::Esc, M::NONE);
                    }
                    Some(_) => action_cell(&mut drive, 13),
                }
                assert!(drive.app.pad_in_hand.is_none(), "{controller:?}");
            }
            drive.app.loader_reply(loader::Reply::Loaded {
                pad: load.pad,
                generation: load.generation,
                path: load.path,
                sound: sound.clone(),
            });
            let hit = target_hit(&mut drive);
            assert!(drive.app.pad_in_hand.is_none());
            if cancel {
                assert_eq!(drive.app.pads.file[0], Some("source.wav".into()));
                assert_eq!(drive.app.pads.file[1], Some("new.wav".into()));
            } else {
                assert_silent_target(&hit);
                assert_eq!(drive.app.pads.file[0], Some("new.wav".into()));
                assert_eq!(drive.app.pads.file[1], Some("source.wav".into()));
                assert_eq!(drive.app.pads.selected_abs(), 1);
            }
        }
    }
}
