//! Change 234: each SMC-PAD knob that the strip names acts, and each knob that acts has a name.

use super::*;

/// The state that a knob turn can change, as the owner sees it on the screen or hears it.
fn fingerprint(drive: &Drive, frame: &Frame) -> String {
    let (seen, extra, commands) = reach_result(drive, frame);
    let app = &drive.app;
    format!(
        "{seen:?} {extra} {commands:?} {:?}",
        (
            app.master_db,
            app.browser.selected,
            &app.browser.dir,
            app.value_popup.is_some(),
            app.fx_slot,
            app.pads.page().0,
            app.transport.bpm,
            app.pads
                .pattern
                .as_ref()
                .map(|p| (p.bars, p.quantize.clone(), p.strength)),
            app.chop.as_ref().map(|c| {
                format!(
                    "{:?} {:?} {:?} {} {:?} {}",
                    c.view, c.range, c.markers, c.threshold_db, c.parts, c.page
                )
            }),
            app.panel_snapshot().map(|p| p.page),
            (
                app.pattern_view.division,
                app.pattern_view.cursor_cell,
                app.pattern_view.browse_cell,
                app.pattern_view.selected_event.is_some(),
                app.fx_param,
                app.help_overlay.recipe,
            ),
        )
    )
}

/// A screen or mode to walk: a name and the entry from the base state.
type Case = (String, Box<dyn Fn(&mut Drive)>);

fn cases() -> Vec<Case> {
    let mut cases: Vec<Case> = vec![
        ("pads".into(), Box::new(|_| {})),
        (
            "pattern".into(),
            Box::new(|d| {
                d.app.pattern_view.overview = true;
                d.app.publish_midi(&d.shared);
            }),
        ),
        (
            "files".into(),
            Box::new(|d| {
                d.tap(KeyCode::F(6), M::NONE);
            }),
        ),
        (
            "chop".into(),
            Box::new(|d| {
                d.app.screen = Screen::Chop;
                d.app.publish_midi(&d.shared);
            }),
        ),
        (
            "fx".into(),
            Box::new(|d| {
                d.app.screen = Screen::Fx;
                d.app.publish_midi(&d.shared);
            }),
        ),
        (
            "projects".into(),
            Box::new(|d| {
                d.app.project_picker = Some(ProjectPicker::new(&d.app.paths.projects));
                d.app.publish_midi(&d.shared);
            }),
        ),
        (
            "help".into(),
            Box::new(|d| {
                d.tap(KeyCode::F(1), M::NONE);
            }),
        ),
        (
            "question".into(),
            Box::new(|d| {
                d.app.ask = Some(Ask::ClearPads {
                    pads: vec![0],
                    lines: vec!["Clear pad 1?".into()],
                });
                d.app.publish_midi(&d.shared);
            }),
        ),
    ];
    for tab in 0..4 {
        cases.push((
            format!("settings tab {tab}"),
            Box::new(move |d| {
                d.app.screen = Screen::Settings;
                d.app.settings_tab = tab;
                d.app.publish_midi(&d.shared);
            }),
        ));
    }
    cases.push((
        "path picker".into(),
        Box::new(|d| {
            d.app.screen = Screen::Settings;
            d.app.settings_tab = 3;
            d.app.publish_midi(&d.shared);
            d.tap(KeyCode::Enter, M::NONE);
            assert!(d.app.path_picker.is_some());
        }),
    ));
    for (name, enter, _) in mode_cases() {
        cases.push((name.into(), Box::new(enter)));
    }
    cases
}

/// Scenario "A knob name matches its turn over lists, questions and modes" (controller-reach).
/// The walk turns 16 knobs both ways in 27 states, so it uses the slow group.
#[test]
fn a_knob_name_matches_its_turn_over_lists_questions_and_modes() {
    let files = TransitionFiles::new();
    let mut failures = Vec::new();
    let mut checked = 0;
    for (name, enter) in cases() {
        for (bank, base) in [(0usize, 30u8), (1, 38)] {
            for knob in 0..8u8 {
                let build = || {
                    let mut d = state_drive(0, &files);
                    d.app.paths.projects = files.0.clone();
                    enter(&mut d);
                    // the last input is the SMC-PAD, as after a knob turn
                    d.bytes(SMC, &[0xB0, 20, 0]);
                    d.frame();
                    d
                };
                let mut drive = build();
                let roles = drive.app.smc_knob_strip(Instant::now()).map(|s| s.roles);
                let Some(roles) = roles else { continue };
                let (label, shown) = roles[bank][usize::from(knob)];
                checked += 1;
                // the owner's report: pad knobs named in the project list
                if name == "projects" {
                    let own = matches!(knob, 0 | 7);
                    assert_eq!(shown, own, "projects B{} K{} «{label}»", bank + 1, knob + 1);
                }
                let frame = drive.frame();
                let before = fingerprint(&drive, &frame);
                let mut acted = false;
                for value in [65u8, 63] {
                    let mut d = build();
                    let _ = d.frame();
                    d.bytes(SMC, &[0xB0, base + knob, value]);
                    let frame = d.frame();
                    if fingerprint(&d, &frame) != before {
                        acted = true;
                    }
                }
                if acted != shown {
                    failures.push(format!(
                        "{name}: B{} K{} «{label}» shown {shown}, acts {acted}",
                        bank + 1,
                        knob + 1
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    // 27 states with a strip, 16 knobs each: screen learn draws no strip
    assert!(checked >= 26 * 16, "only {checked} knobs checked");
}
