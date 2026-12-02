//! Loop changes while a Chop preview plays (231).

use super::*;

/// Scenario "Loop starts and ends during Chop playback" (chopping).
/// This writes `renders/231-loop-during-playback.wav` for the owner.
#[test]
fn loop_starts_and_ends_during_chop_playback() {
    use engine::checks::{first_non_finite, max_step, peak};

    // One frame above the seam limit of the engine; change 188 covers shorter loops.
    let slice_frames = 481;
    let sound = Arc::new(Sample::mono(
        (0..2 * slice_frames)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / 48_000.0).sin() * 0.4)
            .collect(),
    ));
    let mut reference = None;
    for controller in [None, Some(true), Some(false)] {
        let mut drive = match controller {
            Some(true) => hold_drive(),
            // Preset 3: one PAD BANK tap latches the panel, the next one hides it.
            Some(false) => super::preset_walk::latch_drive(),
            None => Drive::offline(),
        };
        drive.prepare_chop(sound.clone(), 2);
        assert_eq!(drive.app.chop.as_ref().unwrap().play, chop::PlayMode::Slice);
        drive.app.publish_midi(&drive.shared);
        let play_stop = |drive: &mut Drive, play: bool| {
            if controller.is_some() {
                smc_button(drive, if play { 27 } else { 28 });
            } else {
                drive.tap(KeyCode::Char(' '), M::NONE);
            }
        };
        let toggle = |drive: &mut Drive| match controller {
            Some(_) => {
                hold(drive, true);
                assert!(drive.app.panel.visible());
                let frame = labelled_press(drive, panel::View::ChopEdit, "loop");
                hold(drive, false);
                assert!(!drive.app.panel.visible());
                assert_eq!(drive.app.screen, Screen::Chop);
                frame
            }
            None => drive.tap(KeyCode::Char('o'), M::ALT),
        };
        assert!(!drive.app.chop.as_ref().unwrap().looping);
        play_stop(&mut drive, true);
        let mut wave = drive.render_blocks(1);
        assert!(peak(&wave.0) > 0.05);
        assert_eq!(drive.app.playhead(), Some(RENDER_BLOCK));
        let frame = toggle(&mut drive);
        assert!(drive.app.chop.as_ref().unwrap().looping);
        assert!(
            !frame
                .ui
                .iter()
                .any(|command| matches!(command, Command::Preview { sound: Some(_), .. })),
            "Loop On does not restart the turn"
        );
        append_stereo(&mut wave, drive.render_blocks(160));
        assert!(peak(&wave.0[150 * RENDER_BLOCK..]) > 0.05, "{controller:?}");
        assert!(drive.app.playhead().is_some());

        toggle(&mut drive);
        assert!(!drive.app.chop.as_ref().unwrap().looping);
        let end = drive.render_blocks(8);
        assert!(peak(&end.0[..RENDER_BLOCK]) > 0.01);
        assert_eq!(peak(&end.0[6 * RENDER_BLOCK..]), 0.0, "the turn ends");
        assert_eq!(drive.app.playhead(), None);
        append_stereo(&mut wave, end);
        assert_eq!(peak(&drive.render_blocks(8).0), 0.0);

        toggle(&mut drive);
        assert!(drive.app.chop.as_ref().unwrap().looping);
        append_stereo(&mut wave, drive.render_blocks(8));
        assert_eq!(
            peak(&wave.0[wave.0.len() - 8 * RENDER_BLOCK..]),
            0.0,
            "idle Loop stays silent"
        );
        play_stop(&mut drive, true);
        append_stereo(&mut wave, drive.render_blocks(160));
        play_stop(&mut drive, false);
        let stop = drive.render_blocks(8);
        assert_eq!(peak(&stop.0[6 * RENDER_BLOCK..]), 0.0, "Stop ends the loop");
        assert_eq!(drive.app.playhead(), None);
        append_stereo(&mut wave, stop);
        for channel in [&wave.0, &wave.1] {
            assert_eq!(first_non_finite(channel), None);
            assert!(peak(channel) < 1.0);
            assert!(max_step(channel) < 0.08);
        }
        if let Some(reference) = &reference {
            assert_eq!(&wave, reference, "keyboard and SMC-PAD sound the same");
        } else {
            reference = Some(wave);
        }
    }
    let (left, right) = reference.unwrap();
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/231-loop-during-playback.wav");
    engine::offline::write_wav(&path, 48_000, &left, &right).unwrap();
}
