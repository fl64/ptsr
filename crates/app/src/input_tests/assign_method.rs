//! Keyboard Assign plans keep their method, questions and controller apply.

use super::*;

/// A first-layer hit on the device pad printed `number` (1 bottom left, 16 top right).
fn hit(drive: &mut Drive, number: u8) -> Frame {
    drive.bytes(SMC, &[0x99, 35 + number, 100]);
    drive.bytes(SMC, &[0x89, 35 + number, 0]);
    drive.frame()
}

/// The pad index under the device pad printed `number`.
fn abs(number: usize) -> usize {
    let (row, column) = (3 - (number - 1) / 4, (number - 1) % 4);
    row * 4 + column
}

/// A keyboard Assign plan with raw SMC-PAD target hits.
fn assigning() -> Drive {
    let mut drive = hold_drive();
    drive.prepare_chop(Arc::new(Sample::mono(vec![0.2; 48_000])), 5);
    drive.tap(KeyCode::Char('p'), M::NONE);
    assert!(matches!(drive.app.plan, Some(chop::Plan::ByHand(_))));
    drive
}

fn method_label(drive: &Drive) -> String {
    let panel = drive.app.panel_snapshot().unwrap();
    if panel.view.contains("by hand") {
        "by hand"
    } else {
        "in order"
    }
    .into()
}

fn linked(drive: &Drive) -> usize {
    (0..PADS)
        .filter(|&pad| drive.app.pads.link[pad].is_some())
        .count()
}

/// Scenario "Assign shows its method" (command-panel).
#[test]
fn assign_shows_its_method() {
    let mut drive = assigning();
    hold(&mut drive, true);
    assert_eq!(method_label(&drive), "by hand");
    drive.tap(KeyCode::Tab, M::NONE);
    assert!(matches!(drive.app.plan, Some(chop::Plan::InOrder(None))));
    assert_eq!(method_label(&drive), "in order");
}

/// Scenario "Apply waits for the start pad" (command-panel).
/// Scenario "A keyboard plan keeps apply on pad 4" (command-panel).
#[test]
fn apply_waits_for_the_start_pad() {
    let mut drive = assigning();
    hold(&mut drive, true);
    drive.tap(KeyCode::Tab, M::NONE); // The keyboard plan still selects In order.
    assert!(drive.app.panel_snapshot().unwrap().dim[15], "apply is grey");
    cell(&mut drive, panel_note(16));
    hold(&mut drive, false);
    assert_eq!(linked(&drive), 0, "no slice is placed");
    assert!(drive.app.plan.is_some());
    assert_eq!(drive.last_notice().text, "hit the start pad first");
}

/// Scenario "A switch with placed slices asks" (chopping): an in-order plan that waits for
/// apply goes only after a question, and one undo brings it back.
#[test]
fn a_switch_with_placed_slices_asks() {
    // The keyboard method switch, answered with device pad 4.
    let mut drive = assigning();
    drive.tap(KeyCode::Tab, M::NONE);
    hit(&mut drive, 13);
    assert_eq!(drive.app.placed_slices(), 5);
    hold(&mut drive, true);
    drive.tap(KeyCode::Tab, M::NONE);
    let question = drive.app.ask.as_ref().expect("a question").lines()[0].clone();
    assert!(question.contains("5 placed slices go"), "{question}");
    cell(&mut drive, panel_note(16));
    assert!(matches!(drive.app.plan, Some(chop::Plan::ByHand(_))));
    assert_eq!(drive.app.placed_slices(), 0);
    assert_eq!(drive.last_notice().text, "by hand · P2 undo brings 5 back");
    cell(&mut drive, panel_note(14));
    hold(&mut drive, false);
    assert!(matches!(drive.app.plan, Some(chop::Plan::InOrder(Some(_)))));
    assert_eq!(
        drive.app.placed_slices(),
        5,
        "one undo brings the plan back"
    );
    assert_eq!(linked(&drive), 0, "nothing was on a pad");
}

/// Scenario "A switch from by hand asks nothing" (chopping).
#[test]
fn a_switch_from_by_hand_asks_nothing() {
    let mut drive = assigning();
    hit(&mut drive, 1);
    hit(&mut drive, 2);
    assert_eq!(linked(&drive), 2, "each hit is on its pad");
    drive.tap(KeyCode::Tab, M::NONE);
    assert!(drive.app.ask.is_none());
    assert_eq!(drive.app.plan, Some(chop::Plan::InOrder(None)));
    assert_eq!(linked(&drive), 2, "the pads keep their slices");
}

/// Scenario "Enter before the start pad places nothing" (chopping).
#[test]
fn enter_before_the_start_pad_places_nothing() {
    let mut keys = Drive::new();
    keys.prepare_chop(Arc::new(Sample::mono(vec![0.2; 48_000])), 5);
    keys.tap(KeyCode::Char('p'), M::NONE);
    keys.tap(KeyCode::Tab, M::NONE);
    assert_eq!(keys.app.plan, Some(chop::Plan::InOrder(None)));
    keys.tap(KeyCode::Enter, M::NONE);
    assert_eq!(keys.app.plan, Some(chop::Plan::InOrder(None)));
    assert_eq!(linked(&keys), 0);
    assert_eq!(keys.last_notice().text, "hit the start pad first");
}

/// Scenario "Enter after the start pad applies the plan" (chopping).
#[test]
fn enter_after_the_start_pad_applies_the_plan() {
    let mut drive = assigning();
    hold(&mut drive, true);
    drive.tap(KeyCode::Tab, M::NONE); // The keyboard plan still selects In order.
    hold(&mut drive, false);
    hit(&mut drive, 9);
    drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.plan.is_none(), "applied");
    let start = abs(9);
    for slice in 0..5 {
        assert!(
            drive.app.pads.link[start + slice].is_some(),
            "slice {} follows from pad 9",
            slice + 1
        );
    }
}

/// Scenario "Each hit is one undo step" (command-panel): undo by keyboard and by P2 gives
/// back the replaced pad with its trim and selects the slice of the hit; redo puts it back.
#[test]
fn each_hit_is_one_undo_step() {
    for smc_undo in [false, true] {
        let mut drive = assigning();
        let kick = Arc::new(Sample::mono(vec![0.5; 9_600]));
        drive.load_pad(abs(10), kick.clone(), "kick");
        let trim = Region {
            start: 1_000,
            end: 5_000,
        };
        drive.app.pads.region[abs(10)] = trim;
        hit(&mut drive, 13);
        hit(&mut drive, 10);
        assert_eq!(drive.app.pads.slice[abs(13)], Some(1));
        assert_eq!(drive.app.pads.slice[abs(10)], Some(2));
        let undo = |drive: &mut Drive| {
            if smc_undo {
                hold(drive, true);
                cell(drive, panel_note(14));
                hold(drive, false);
            } else {
                drive.tap(KeyCode::Char('z'), M::CONTROL);
            }
        };
        undo(&mut drive);
        let sound = drive.app.pads.sound[abs(10)].as_ref().unwrap();
        assert!(Arc::ptr_eq(sound, &kick), "kick is back, smc {smc_undo}");
        assert_eq!(drive.app.pads.region[abs(10)], trim, "with its trim");
        assert_eq!(
            drive.app.chop.as_ref().unwrap().selected,
            1,
            "slice 2 again"
        );
        assert_eq!(drive.app.pads.slice[abs(13)], Some(1), "one step only");
        assert!(drive.app.by_hand(), "the placement stays open");
        undo(&mut drive);
        assert!(
            drive.app.pads.file[abs(13)].is_none(),
            "pad 13 is empty again"
        );
        hold(&mut drive, true);
        cell(&mut drive, panel_note(15));
        hold(&mut drive, false);
        assert_eq!(drive.app.pads.slice[abs(13)], Some(1), "redo puts it back");
        assert_eq!(drive.app.plan.as_ref().unwrap().targets(5).len(), 1);
    }
}

/// A save during a placement by hand keeps the slices on their pads: nothing waits (222).
#[test]
fn a_save_during_a_placement_by_hand_keeps_the_slices() {
    let mut drive = assigning();
    hit(&mut drive, 13);
    let saved = drive.app.pads.to_session(None, 48_000);
    let pad = &saved.pads[&abs(13).to_string()];
    assert!(pad.file.is_some() && pad.slice == Some(1), "{pad:?}");
}
