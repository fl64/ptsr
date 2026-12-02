use super::*;
use midi::{Binding, Key, Msg, Param, Profile, Resolved, Scope, StepTarget};

fn profile() -> Profile {
    Profile::from_toml(
        "smc-pad.toml",
        include_str!("../../../config/devices/smc-pad.toml"),
    )
    .unwrap()
}

fn turn(profile: &Profile, mode: Mode, cc: u8) -> Option<Resolved> {
    profile
        .resolve_input_mode(
            Screen::Pads,
            mode,
            mode.question,
            Msg::Cc {
                ch: 10,
                cc,
                value: 65,
            },
        )
        .0
}

#[test]
fn the_temporary_rate_role_preserves_screen_and_pattern_assignments() {
    let mut profile = profile();
    profile.set_bindings(
        Scope::Screen(Screen::Pads),
        [(Key::Cc(32), Binding::Press("pad.pitch".into()))].into(),
    );
    profile.set_bindings(
        Scope::Pattern,
        [(Key::Cc(32), Binding::Press("pattern.bars".into()))].into(),
    );
    profile.set_seeded(true);
    let repeat = Mode {
        repeat: true,
        pattern_controls: true,
        ..Mode::default()
    };
    assert!(matches!(
        turn(&profile, repeat, 36),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::RepeatMethod),
            steps: 1,
            ..
        })
    ));
    assert_eq!(
        profile.control_action_mode(Screen::Pads, repeat, "e7"),
        Some("repeat.method")
    );
    assert!(
        matches!(
            turn(&profile, repeat, 32),
            Some(Resolved::Step {
                target: StepTarget::Param(Param::PatternBars),
                ..
            })
        ),
        "knob 3 keeps its ordinary role in Roll"
    );
    assert!(matches!(
        turn(&profile, Mode::default(), 32),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::PadPitch),
            ..
        })
    ));
    assert!(matches!(
        turn(
            &profile,
            Mode {
                pattern_controls: true,
                ..Mode::default()
            },
            32
        ),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::PatternBars),
            ..
        })
    ));
    profile.set_bindings(
        Scope::Repeat,
        [(Key::Cc(32), Binding::Press("repeat.method".into()))].into(),
    );
    assert!(matches!(
        turn(&profile, repeat, 32),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::RepeatMethod),
            ..
        })
    ));
    assert!(matches!(
        turn(&profile, Mode::default(), 32),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::PadPitch),
            ..
        })
    ));
}

#[test]
fn the_rate_role_leaves_master_bank_two_and_overlay_priorities_intact() {
    let profile = profile();
    let repeat = Mode {
        repeat: true,
        ..Mode::default()
    };
    for cc in [37, 45] {
        assert!(matches!(
            turn(&profile, repeat, cc),
            Some(Resolved::Step {
                target: StepTarget::Param(Param::MasterVolume),
                ..
            })
        ));
    }
    // bank 2 knobs 1 to 7 repeat bank 1, also in Roll (221)
    let role = |cc: u8| match turn(&profile, repeat, cc) {
        Some(Resolved::Step { target, steps, .. }) => Some(format!("{target:?} {steps}")),
        other => other.map(|other| format!("{other:?}")),
    };
    for knob in 0..7u8 {
        assert_eq!(role(38 + knob), role(30 + knob), "knob {}", knob + 1);
    }
    for mode in [
        Mode {
            question: true,
            ..repeat
        },
        Mode {
            text: true,
            ..repeat
        },
        Mode {
            picker: true,
            ..repeat
        },
        Mode {
            screen_learn: true,
            ..repeat
        },
        Mode {
            midi_learn: true,
            ..repeat
        },
    ] {
        for cc in [32, 33, 36] {
            assert!(!matches!(
                turn(&profile, mode, cc),
                Some(Resolved::Step {
                    target: StepTarget::Param(Param::RepeatMethod),
                    ..
                })
            ));
        }
    }
}

#[test]
fn repeat_mode_survives_the_atomic_routing_snapshot() {
    for bank in 0..8 {
        let focus = Focus {
            screen: Screen::Pads,
            bank,
            mode: Mode {
                repeat: true,
                question: true,
                ..Mode::default()
            },
        };
        assert_eq!(Focus::unpack(focus.pack().unwrap()), Some(focus));
    }
}

#[test]
fn the_rate_can_be_learned_on_an_unnamed_absolute_control() {
    let mut profile = Profile::default_for("other controller");
    profile.set_bindings(
        Scope::Repeat,
        [(Key::Cc(71), Binding::Press("repeat.method".into()))].into(),
    );
    let msg = Msg::Cc {
        ch: 1,
        cc: 71,
        value: 64,
    };
    assert!(
        matches!(profile.resolve_input_mode(Screen::Pads, Mode { repeat: true, ..Mode::default() }, false, msg).0, Some(Resolved::Param { param: Param::RepeatMethod, value, .. }) if (value - 64.0 / 127.0).abs() < 1e-6)
    );
    assert_eq!(
        profile
            .resolve_input_mode(Screen::Pads, Mode::default(), false, msg)
            .0,
        None
    );
}
