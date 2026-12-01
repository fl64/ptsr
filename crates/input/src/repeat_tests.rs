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
fn temporary_repeat_roles_preserve_screen_and_pattern_assignments() {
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
    for (cc, param, name) in [
        (32, Param::RepeatStart, "e3"),
        (33, Param::RepeatEnd, "e4"),
        (36, Param::RepeatMethod, "e7"),
    ] {
        assert!(
            matches!(turn(&profile, repeat, cc), Some(Resolved::Step { target: StepTarget::Param(found), steps: 1, .. }) if found == param)
        );
        assert_eq!(
            profile.control_action_mode(Screen::Pads, repeat, name),
            Some(match param {
                Param::RepeatStart => "repeat.start",
                Param::RepeatEnd => "repeat.end",
                _ => "repeat.method",
            })
        );
    }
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
        [(Key::Cc(32), Binding::Press("repeat.end".into()))].into(),
    );
    assert!(matches!(
        turn(&profile, repeat, 32),
        Some(Resolved::Step {
            target: StepTarget::Param(Param::RepeatEnd),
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
fn repeat_roles_leave_master_bank_two_and_overlay_priorities_intact() {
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
    for cc in 38..45 {
        assert_eq!(turn(&profile, repeat, cc), None);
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
                    target: StepTarget::Param(
                        Param::RepeatStart | Param::RepeatEnd | Param::RepeatMethod
                    ),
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
fn repeat_parameters_can_be_learned_on_an_unnamed_absolute_control() {
    let mut profile = Profile::default_for("other controller");
    profile.set_bindings(
        Scope::Repeat,
        [(Key::Cc(71), Binding::Press("repeat.start".into()))].into(),
    );
    let msg = Msg::Cc {
        ch: 1,
        cc: 71,
        value: 64,
    };
    assert!(
        matches!(profile.resolve_input_mode(Screen::Pads, Mode { repeat: true, ..Mode::default() }, false, msg).0, Some(Resolved::Param { param: Param::RepeatStart, value, .. }) if (value - 64.0 / 127.0).abs() < 1e-6)
    );
    assert_eq!(
        profile
            .resolve_input_mode(Screen::Pads, Mode::default(), false, msg)
            .0,
        None
    );
}
