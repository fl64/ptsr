//! Change 219: the walk of every mode on SMC-PAD preset 3, where one PAD BANK tap latches the
//! panel and the next tap returns to play. Each way back is device pad 1 of the shown panel.

use super::*;

/// A verified SMC-PAD on preset 3 with offline audio.
pub(super) fn latch_drive() -> Drive {
    let mut drive = Drive::smc_offline();
    drive.midi().recorded_bank_preset(SMC);
    drive.frame();
    drive
}

fn walk_drive(state: usize, files: &TransitionFiles) -> Drive {
    let mut drive = state_drive_from(latch_drive(), state, files);
    drive.app.paths.projects = files.0.clone();
    drive.app.project = Some(Project {
        name: "A".into(),
        folder: files.0.join("A"),
    });
    drive.app.user_path = Some(files.0.join("config.toml"));
    drive.app.publish_midi(&drive.shared);
    drive
}

/// Taps PAD BANK to latch the panel, presses device pad 1 and taps PAD BANK back to play.
/// `lamp_on` is true when the mode leaves the controller in bank B with the panel hidden:
/// the first tap then only turns the lamp off. A panel that already shows needs no first tap. Returns the P1 label, or why the route failed.
fn leave_by_latch(drive: &mut Drive, lamp_on: bool) -> Result<String, String> {
    if !drive.app.panel.visible() {
        if lamp_on {
            hold(drive, false);
        }
        hold(drive, true);
    }
    if !drive.app.panel.visible() {
        return Err("the PAD BANK tap shows no panel".into());
    }
    let label = drive
        .app
        .panel_snapshot()
        .and_then(|panel| panel.labels[12].clone())
        .ok_or("P1 has no label")?;
    cell(drive, panel_note(13));
    audio_block(drive);
    // The editor hides the panel when it closes and leaves the lamp on: the tap below then
    // only turns the lamp off.
    if !drive.app.panel.visible() && !lamp_on {
        return Err(format!("P1 {label} closes the latched panel"));
    }
    hold(drive, false);
    if drive.app.panel.visible() {
        return Err("the second PAD BANK tap leaves the panel open".into());
    }
    Ok(label)
}

/// Lets the audio thread take the queued commands, as the running program does.
pub(super) fn audio_block(drive: &mut Drive) {
    drive.app.flush_audio();
    drive.render_blocks(1);
    drive.frame();
}

pub(super) fn phase(drive: &Drive) -> Option<engine::capture::Phase> {
    drive.app.pattern_record_state().map(|state| state.phase)
}

/// The Pattern screen with a count-in started by a RECORD tap.
pub(super) fn count_in(drive: &mut Drive) {
    screens_cell(drive, "pattern");
    smc_button(drive, 29);
    audio_block(drive);
}

pub(super) fn record_pass(drive: &mut Drive) {
    count_in(drive);
    for _ in 0..4096 {
        if phase(drive) == Some(engine::capture::Phase::Recording) {
            return;
        }
        drive.app.flush_audio();
        drive.render_blocks(8);
        drive.frame();
    }
}

/// A mode of the walk: its entry, its open test and whether the entry leaves the lamp on.
struct Walk {
    name: &'static str,
    enter: fn(&mut Drive),
    open: fn(&Drive) -> bool,
    lamp_on: bool,
}

fn walks() -> Vec<Walk> {
    let mut walks: Vec<Walk> = mode_cases()
        .into_iter()
        // The raw entry of the editor hits two second-layer notes without a PAD BANK tap.
        .filter(|(name, ..)| *name != "MIDI editor")
        .map(|(name, enter, open)| Walk {
            name,
            enter,
            open,
            lamp_on: false,
        })
        .collect();
    walks.push(Walk {
        name: "MIDI editor",
        enter: |d| {
            hold(d, true);
            cell(d, 55);
            cell(d, 56);
        },
        open: |d| d.app.help_overlay.controller.editor.is_some(),
        lamp_on: true,
    });
    walks.push(Walk {
        name: "project list",
        enter: |d| screens_cell(d, "project"),
        open: |d| d.app.project_picker.is_some(),
        lamp_on: false,
    });
    walks
}

/// Scenario "Every mode on preset 3 has a way back on the latched panel" (controller-reach):
/// every mode, in each starting state, with Help and the exit question opened over it.
/// The matrix starts about 150 MIDI routes, so it uses the slow group.
#[test]
fn every_mode_on_preset_three_has_a_way_back_on_the_latched_panel() {
    let files = TransitionFiles::new();
    let mut failures = Vec::new();
    for state in 0..3 {
        for walk in walks() {
            let (name, open) = (walk.name, walk.open);
            for overlay in ["none", "help", "exit question"] {
                let case = format!("state {state}, {name}, overlay {overlay}");
                let mut drive = walk_drive(state, &files);
                if state == 2 {
                    let _ = leave_by_latch(&mut drive, false);
                }
                (walk.enter)(&mut drive);
                if !open(&drive) {
                    failures.push(format!("{case}: the mode does not open"));
                    continue;
                }
                // The project list takes F1 itself: only its exit question opens over it.
                if overlay != "none"
                    && name != "help"
                    && name != "screen learn"
                    && !(name == "project list" && overlay == "help")
                {
                    if name == "MIDI editor" {
                        if overlay == "help" {
                            drive.tap(KeyCode::F(1), M::NONE);
                        } else {
                            drive.app.midi_row = drive.app.midi_list().iter().position(|row| {
                                matches!(row, MidiListRow::Reset { name, .. } if name == "SMC-PAD")
                            }).unwrap();
                            drive.tap(KeyCode::Enter, M::NONE);
                        }
                    } else if overlay == "help" {
                        drive.tap(KeyCode::F(1), M::NONE);
                    } else {
                        drive.app.keyboard_event(
                            &drive.keymap,
                            &KeyEvent::new_with_kind(
                                KeyCode::Char('q'),
                                M::CONTROL,
                                KeyEventKind::Press,
                            ),
                            true,
                            &mut drive.down,
                            &mut drive.held,
                            &mut drive.mods,
                        );
                    }
                    let shown = if overlay == "help" {
                        drive.app.help_open
                    } else {
                        drive.app.ask.is_some()
                    };
                    if !shown {
                        failures.push(format!("{case}: the overlay does not open"));
                        continue;
                    }
                    if let Err(reason) = leave_by_latch(&mut drive, walk.lamp_on) {
                        failures.push(format!("{case}: over the mode, {reason}"));
                    }
                    if drive.app.help_open || drive.app.ask.is_some() {
                        failures.push(format!("{case}: pad 1 does not close the overlay"));
                        continue;
                    }
                    if !open(&drive) {
                        failures.push(format!("{case}: closing the overlay also left the mode"));
                        continue;
                    }
                    if let Err(reason) = leave_by_latch(&mut drive, walk.lamp_on) {
                        failures.push(format!("{case}: {reason}"));
                    }
                    if open(&drive) {
                        failures.push(format!("{case}: pad 1 does not leave the mode"));
                    }
                    continue;
                }
                if let Err(reason) = leave_by_latch(&mut drive, walk.lamp_on) {
                    failures.push(format!("{case}: {reason}"));
                }
                if open(&drive) {
                    failures.push(format!("{case}: pad 1 does not leave the mode"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Scenario "A recorded pass has a way back on the latched panel" (controller-reach): P1
/// cancels the count-in and closes the erase mode, and the RECORD button stops the pass that
/// its mode line names. The exit question is left out: Ctrl+Q ends a running pass itself.
#[test]
fn a_recorded_pass_has_a_way_back_on_the_latched_panel() {
    use engine::capture::Phase;
    let files = TransitionFiles::new();

    let mut drive = walk_drive(0, &files);
    count_in(&mut drive);
    assert_eq!(phase(&drive), Some(Phase::CountIn));
    leave_by_latch(&mut drive, false).unwrap();
    assert_eq!(phase(&drive), Some(Phase::Idle), "P1 cancels the count-in");

    let mut drive = walk_drive(0, &files);
    record_pass(&mut drive);
    assert_eq!(phase(&drive), Some(Phase::Recording));
    let line = drive.app.mode_line(Instant::now()).unwrap();
    assert!(line.contains("RECORD stop"), "{line}");
    labelled_cell(&mut drive, panel::View::Pattern, "erase hits");
    audio_block(&mut drive);
    assert!(drive.app.pattern_record_state().unwrap().erasing);
    assert_eq!(leave_by_latch(&mut drive, false).unwrap(), "erase off");
    assert!(!drive.app.pattern_record_state().unwrap().erasing);
    assert_eq!(phase(&drive), Some(Phase::Recording), "the pass goes on");
    smc_button(&mut drive, 29);
    audio_block(&mut drive);
    assert!(
        matches!(phase(&drive), Some(Phase::Finishing | Phase::Idle)),
        "RECORD stops the pass"
    );
}

/// Scenario "A microphone take has a way back on the latched panel" (controller-reach): the
/// `rec mic` cell on the shown panel stops the take. P1 shows `screens` during the take.
#[test]
fn a_microphone_take_stops_with_its_cell_on_the_latched_panel() {
    let files = TransitionFiles::new();
    let mut drive = walk_drive(0, &files);
    drive.app.routed.input = Some("offline microphone".into());
    drive.app.paths.samples = files.0.join("samples");
    labelled_cell(&mut drive, panel::View::Pads, "rec mic");
    assert!(drive.app.recording.is_some());
    assert_eq!(leave_by_latch(&mut drive, false).unwrap(), "screens");
    assert!(drive.app.recording.is_some(), "P1 does not stop the take");
    labelled_cell(&mut drive, panel::View::Pads, "rec mic");
    assert!(drive.app.recording.is_none(), "the cell stops the take");
}
