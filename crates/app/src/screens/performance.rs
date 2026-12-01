use super::*;

pub(super) fn add(app: &mut App, mode: Mode, now: Instant) {
    if mode == Mode::RepeatPattern {
        add_pattern_overview(app, Mode::PatternOverviewStraight);
    }
    let (audio, mut realtime) = audio::offline(48_000);
    app.audio = Some(audio);
    if matches!(
        mode,
        Mode::RepeatGroup | Mode::RepeatPanel | Mode::RepeatPattern
    ) {
        fixture_smc_knob_strip(app, now);
    }
    let pattern = app
        .pads
        .pattern
        .get_or_insert_with(|| session::PatternState {
            slot: "A1".into(),
            bars: 1,
            quantize: "1/16".into(),
            strength: 100,
            hits: vec![[0, 0, 100, 0]],
        });
    let pattern = Arc::new(pattern.checked().unwrap().compile());
    app.send(Command::SetPattern {
        pattern: Some(pattern),
    });
    if mode == Mode::RepeatPattern {
        app.send(Command::TransportPlay);
    }
    for pad in 0..3 {
        app.send(Command::SetPadSound {
            pad,
            sound: app.pads.sound[pad].clone(),
        });
    }
    let (mut left, mut right) = ([0.0; 128], [0.0; 128]);
    app.flush_audio();
    realtime.process(&mut left, &mut right);
    app.toggle_performance();
    assert!(app.performance_active());
    if mode != Mode::RepeatGrid && mode != Mode::RepeatFallback {
        app.performance_step(input::midi::Param::RepeatMethod, -2, false);
    }
    if mode == Mode::RepeatFallback {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        app.keyboard_event(
            &keymap,
            &event::KeyEvent::new(event::KeyCode::Char('1'), event::KeyModifiers::SHIFT),
            false,
            &mut input::HeldKeys::default(),
            &mut HeldPads::default(),
            &mut input::HeldModifiers::default(),
        );
    } else {
        let count = if matches!(
            mode,
            Mode::RepeatGroup | Mode::RepeatPanel | Mode::RepeatPattern
        ) {
            3
        } else {
            1
        };
        for pad in 0..count {
            app.performance_keyboard_press(pad, 1.0);
        }
    }
    for _ in 0..8 {
        app.flush_audio();
        realtime.process(&mut left, &mut right);
        app.finish_audio_feedback();
        app.audio.as_mut().unwrap().free_garbage();
    }
    assert!(app.performance_snapshot().contains(0));
    if matches!(mode, Mode::RepeatPanel | Mode::RepeatPattern) {
        app.panel.reveal("SMC-PAD-Master offline");
    }
    app.pads.hit_at.fill(None);
    app.notices = Notices::new(now);
}
