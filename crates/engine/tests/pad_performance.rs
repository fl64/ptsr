//! Held-pad sound and ownership through the production audio engine (217).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

use engine::checks::{first_non_finite, max_step, onsets, peak};
use engine::pad_shape::Shape;
use engine::performance::{Method, Settings, Window};
use engine::{Command, Engine, Region, Sample};

const SR: u32 = 48_000;
const SESSION: u64 = 217;
const FADE: usize = 240;

fn engine(bpm: f64, method: Method) -> Engine {
    let mut e = Engine::with_sounds(SR, vec![], vec![vec![]]);
    e.handle(0, Command::SetTempo { bpm });
    e.handle(0, Command::PerformanceSession { session: SESSION });
    settings(&mut e, method, Window::default());
    e
}

fn settings(e: &mut Engine, method: Method, window: Window) {
    e.handle(
        0,
        Command::PerformanceSettings {
            session: SESSION,
            revision: e.performance().revision + 1,
            settings: Settings { method, window },
        },
    );
}

fn sound(e: &mut Engine, pad: usize, data: Vec<f32>) {
    e.handle(
        0,
        Command::SetPadSound {
            pad,
            sound: Some(Arc::new(Sample::mono(data))),
        },
    );
}

fn press(e: &mut Engine, offset: usize, id: u64, pad: usize, one_bar: bool) -> Arc<AtomicBool> {
    let released = Arc::new(AtomicBool::new(false));
    e.handle(
        offset,
        Command::PerformancePress {
            session: SESSION,
            id,
            pad,
            velocity: 1.0,
            released: released.clone(),
            one_bar,
        },
    );
    released
}

fn draw(e: &mut Engine, frames: usize, blocks: &[usize]) -> (Vec<f32>, Vec<f32>) {
    let mut left = vec![0.0; frames];
    let mut right = vec![0.0; frames];
    let mut at = 0;
    let mut index = 0;
    while at < frames {
        let end = (at + blocks[index % blocks.len()]).min(frames);
        e.process(&mut left[at..end], &mut right[at..end]);
        at = end;
        index += 1;
    }
    for channel in [&left, &right] {
        assert_eq!(first_non_finite(channel), None);
        assert!(peak(channel) < 1.0, "peak {}", peak(channel));
    }
    (left, right)
}

fn tone(frames: usize, hz: f32, level: f32) -> Vec<f32> {
    (0..frames)
        .map(|i| (i as f32 * std::f32::consts::TAU * hz / SR as f32).sin() * level)
        .collect()
}

/// Scenarios "A short grid window waits for the next hit" and
/// "A grid press sounds at once".
#[test]
fn grid_onsets_and_short_holds_are_independent_of_callback_size() {
    for bpm in [40.0, 120.0, 172.0, 300.0] {
        for method in Method::ALL.into_iter().filter(|m| *m != Method::Free) {
            let period = method.ticks().unwrap() * 60.0 * f64::from(SR) / (bpm * 960.0);
            for blocks in [&[1][..], &[128], &[1024], &[3, 127, 1, 991, 47, 1024]] {
                let mut e = engine(bpm, method);
                sound(&mut e, 0, vec![0.2; 32]);
                let release_at = (period * 3.4).round() as usize;
                press(&mut e, 17, 1, 0, false);
                e.handle(release_at, Command::PerformanceRelease { id: 1 });
                let audio = draw(&mut e, release_at + 1024, blocks).0;
                let got = onsets(&audio, 1e-6, 32);
                let expected: Vec<_> = std::iter::once(17)
                    .chain((1..=3).map(|i| (period * f64::from(i)).round() as usize))
                    .collect();
                assert_eq!(
                    got.len(),
                    expected.len(),
                    "{bpm}/{method:?}/{blocks:?}: {got:?}"
                );
                for (got, expected) in got.into_iter().zip(expected) {
                    assert!(
                        got.abs_diff(expected) <= 1,
                        "{bpm}/{method:?}: {got} != {expected}"
                    );
                }
                let mut short = engine(bpm, method);
                sound(&mut short, 0, vec![0.2; 32]);
                press(&mut short, 17, 1, 0, false);
                short.handle(91, Command::PerformanceRelease { id: 1 });
                let audio = draw(&mut short, period.ceil() as usize + 64, blocks).0;
                assert_eq!(onsets(&audio, 1e-6, 32), vec![17], "{bpm}/{method:?}");
            }
        }
    }
}

/// Scenarios "FREE loops without transport" and
/// "A one-shot decay cannot stop a held FREE loop".
#[test]
fn free_sustains_a_one_shot_until_its_release() {
    let mut e = engine(172.0, Method::Free);
    sound(&mut e, 0, tone(2400, 220.0, 0.2));
    e.handle(
        0,
        Command::SetPadShape {
            pad: 0,
            shape: Shape {
                hold_ms: 10,
                ..Shape::default()
            },
        },
    );
    e.handle(
        0,
        Command::SetPadEnvelope {
            pad: 0,
            attack_ms: 0,
            decay_ms: 10,
            release_ms: 0,
        },
    );
    let released = press(&mut e, 0, 1, 0, false);
    let audio = draw(&mut e, 24_000, &[128]).0;
    for section in audio[2400..].chunks(2400) {
        assert!(peak(section) > 0.15);
    }
    assert!(!e.transport().playing);
    assert_eq!(e.transport().ticks, 0.0);
    released.store(true, SeqCst);
    let tail = draw(&mut e, 1024, &[128]).0;
    assert_eq!(peak(&tail[FADE..]), 0.0);
    assert!(max_step(&audio) < 0.02);
    assert!(max_step(&tail) < 0.02);
    assert!(!e.performance().contains(0));
}

/// Scenario "A press near a boundary makes no double hit".
#[test]
fn a_press_near_a_boundary_skips_that_boundary() {
    for method in Method::ALL.into_iter().filter(|m| *m != Method::Free) {
        let period = method.ticks().unwrap() * 60.0 * f64::from(SR) / (172.0 * 960.0);
        for (at, skipped) in [(0.4, false), (0.75, true)] {
            let mut e = engine(172.0, method);
            sound(&mut e, 0, vec![0.2; 32]);
            let press_at = (period * at).round() as usize;
            press(&mut e, press_at, 1, 0, false);
            let release_at = (period * 2.5).round() as usize;
            e.handle(release_at, Command::PerformanceRelease { id: 1 });
            let audio = draw(&mut e, release_at + 1024, &[128]).0;
            let grid = if skipped { vec![2.0] } else { vec![1.0, 2.0] };
            let expected: Vec<_> = std::iter::once(press_at)
                .chain(grid.into_iter().map(|i| (period * i).round() as usize))
                .collect();
            let got = onsets(&audio, 1e-6, 32);
            assert_eq!(got.len(), expected.len(), "{method:?}/{at}: {got:?}");
            for (got, expected) in got.into_iter().zip(expected) {
                assert!(
                    got.abs_diff(expected) <= 1,
                    "{method:?}/{at}: {got} != {expected}"
                );
            }
        }
    }
}

/// Scenario "Set the window before a hold".
#[test]
fn a_window_set_before_a_hold_applies_to_the_next_hold() {
    let mut e = engine(172.0, Method::Free);
    let mut data = vec![0.8; 4800];
    data[1200..3600].fill(0.1);
    sound(&mut e, 0, data);
    let window = Window {
        start: 0.25,
        end: 0.75,
    };
    settings(&mut e, Method::Free, window);
    assert_eq!(e.performance().settings.window, window);
    let held = press(&mut e, 0, 1, 0, false);
    let audio = draw(&mut e, 4096, &[128]).0;
    // The entry fade lasts 20 ms. No sample reads the louder part outside the window.
    assert!(audio.iter().all(|&s| s <= 0.1 + 1e-6));
    assert!(audio[1024..].iter().all(|&s| (s - 0.1).abs() < 1e-6));
    held.store(true, SeqCst);
    draw(&mut e, 1024, &[128]);
    assert_eq!(e.performance().settings.window, window);
}

/// Scenario "Independent sources retain their holds".
#[test]
fn independent_sources_and_stale_releases_keep_the_remaining_hold() {
    let mut e = engine(172.0, Method::Free);
    sound(&mut e, 0, vec![0.1; 600]);
    let a = press(&mut e, 0, 10, 0, false);
    let b = press(&mut e, 0, 11, 0, false);
    draw(&mut e, 2048, &[128]);
    a.store(true, SeqCst);
    assert!(
        draw(&mut e, 2048, &[128])
            .0
            .iter()
            .all(|&s| (s - 0.1).abs() < 1e-6)
    );
    b.store(true, SeqCst);
    draw(&mut e, 1024, &[128]);
    press(&mut e, 0, 12, 0, false);
    e.handle(0, Command::PerformanceRelease { id: 10 });
    e.handle(0, Command::PerformanceRelease { id: 11 });
    assert!(peak(&draw(&mut e, 2048, &[128]).0) > 0.09);
    assert!(e.performance().contains(0));
}

/// Scenarios "Hold several pads as a group", "Group windows use each sound's duration"
/// and "Finish a temporary gesture".
#[test]
fn grouped_windows_and_releases_preserve_original_regions() {
    let configured = || {
        let mut e = engine(172.0, Method::Free);
        for (pad, length) in [2400, 4800, 9600].into_iter().enumerate() {
            let mut data = vec![0.8; length];
            data[length / 4..length * 3 / 4].fill(0.05 * (pad + 1) as f32);
            sound(&mut e, pad, data);
            e.handle(
                0,
                Command::SetPadRegion {
                    pad,
                    region: Region {
                        start: length / 4,
                        end: length * 3 / 4,
                    },
                },
            );
        }
        e
    };
    let mut e = configured();
    let holds: Vec<_> = (0..3)
        .map(|pad| press(&mut e, 0, pad as u64 + 1, pad, false))
        .collect();
    draw(&mut e, 2048, &[128]);
    settings(
        &mut e,
        Method::Free,
        Window {
            start: 0.25,
            end: 0.75,
        },
    );
    let group = draw(&mut e, 2048, &[128]).0;
    assert!((group[1024] - 0.3).abs() < 1e-6);
    holds[1].store(true, SeqCst);
    let two = draw(&mut e, 2048, &[128]).0;
    assert!((two[1024] - 0.2).abs() < 1e-6);
    assert_eq!(
        e.performance().settings.window,
        Window {
            start: 0.25,
            end: 0.75
        }
    );
    for hold in holds {
        hold.store(true, SeqCst);
    }
    assert_eq!(peak(&draw(&mut e, 1024, &[128]).0[FADE..]), 0.0);
    assert_eq!(
        e.performance().settings.window,
        Window {
            start: 0.25,
            end: 0.75
        }
    );
    e.handle(0, Command::PerformanceSession { session: 0 });
    assert_eq!(e.performance().settings.window, Window::default());
    let mut control = configured();
    control.handle(0, Command::PerformanceSession { session: 0 });
    for pad in 0..3 {
        e.handle(0, Command::PadPress { pad, velocity: 1.0 });
        control.handle(0, Command::PadPress { pad, velocity: 1.0 });
    }
    assert_eq!(draw(&mut e, 6000, &[128]), draw(&mut control, 6000, &[128]));
}

/// Scenario "A keyboard without releases ends its gesture".
#[test]
fn one_bar_fallback_does_not_limit_a_midi_hold() {
    for one_bar in [false, true] {
        let mut e = engine(120.0, Method::Free);
        sound(&mut e, 0, vec![0.1; 100]);
        let released = press(&mut e, 0, 1, 0, one_bar);
        let audio = draw(&mut e, 96_000 + 1024, &[3, 127, 991]).0;
        assert!(audio[95_999] > 0.09);
        assert_eq!(
            peak(&audio[96_000 + FADE..]),
            if one_bar { 0.0 } else { 0.1 }
        );
        assert_eq!(released.load(SeqCst), one_bar);
    }
}

/// Scenario "Stop or replacement clears a performance".
#[test]
fn stop_panic_replacement_and_session_changes_reject_old_holds() {
    for command in [
        Command::TransportStop,
        Command::Panic,
        Command::SetPadSound {
            pad: 0,
            sound: Some(Arc::new(Sample::mono(vec![0.3; 200]))),
        },
        Command::PerformanceSession {
            session: SESSION + 1,
        },
    ] {
        let mut e = engine(172.0, Method::Free);
        sound(&mut e, 0, vec![0.1; 100]);
        let released = press(&mut e, 0, 1, 0, false);
        draw(&mut e, 2048, &[128]);
        e.handle(0, command);
        let tail = draw(&mut e, 4096, &[128]).0;
        assert_eq!(peak(&tail[1024..]), 0.0);
        assert!(!e.performance().contains(0));
        e.handle(
            0,
            Command::PerformancePress {
                session: SESSION,
                id: 1,
                pad: 0,
                velocity: 1.0,
                released,
                one_bar: false,
            },
        );
        assert_eq!(
            peak(&draw(&mut e, 4096, &[128]).0),
            0.0,
            "a late duplicate cannot restart the cancelled source"
        );
    }
}

/// Scenario "Refuse incompatible pattern recording".
#[test]
fn pattern_capture_and_performance_preserve_the_active_operation() {
    let mut repeat = engine(172.0, Method::Free);
    let pattern = Arc::new(
        engine::pattern::RawPattern::new(1, engine::pattern::Grid::Off, 0, vec![])
            .unwrap()
            .compile(),
    );
    let _repeat_events = repeat.enable_capture();
    repeat.handle(
        0,
        Command::SetPattern {
            pattern: Some(pattern.clone()),
        },
    );
    repeat.handle(0, Command::PatternRecordStart { pass: 1 });
    assert_eq!(repeat.recording().phase, engine::capture::Phase::Idle);
    assert_eq!(repeat.performance().session, SESSION);
    let mut capture = Engine::with_sounds(SR, vec![], vec![vec![]]);
    let _capture_events = capture.enable_capture();
    capture.handle(
        0,
        Command::SetPattern {
            pattern: Some(pattern),
        },
    );
    capture.handle(0, Command::PatternRecordStart { pass: 1 });
    assert_ne!(capture.recording().phase, engine::capture::Phase::Idle);
    capture.handle(0, Command::PerformanceSession { session: SESSION });
    assert_eq!(capture.performance().session, 0);
    assert_eq!(capture.recording().pass, 1);
}

/// Scenario "Group windows use each sound's duration".
#[test]
fn group_windows_use_each_sources_period() {
    let mut e = engine(172.0, Method::Free);
    for (pad, length) in [2400, 4800].into_iter().enumerate() {
        sound(
            &mut e,
            pad,
            (0..length)
                .map(|i| 0.05 + 0.1 * i as f32 / length as f32)
                .collect(),
        );
        e.handle(
            0,
            Command::SetPadRegion {
                pad,
                region: Region {
                    start: length / 4,
                    end: 3 * length / 4,
                },
            },
        );
        e.handle(
            0,
            Command::SetPadShape {
                pad,
                shape: Shape {
                    pan: if pad == 0 { -100 } else { 100 },
                    ..Shape::default()
                },
            },
        );
        press(&mut e, 0, pad as u64 + 1, pad, false);
    }
    draw(&mut e, 128, &[128]);
    settings(
        &mut e,
        Method::Free,
        Window {
            start: 0.25,
            end: 0.75,
        },
    );
    let (left, right) = draw(&mut e, 24_000, &[3, 127, 991]);
    for (channel, period) in [(&left, 600), (&right, 1200)] {
        let part = &channel[12_000..18_000];
        let min = part.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(
            peak(part) - min > 0.02,
            "the signal must retain its changing source"
        );
        for i in 12_000..18_000 {
            assert!(
                (channel[i] - channel[i + period]).abs() < 1e-5,
                "period {period}, frame {i}"
            );
        }
    }
}

/// Scenario "Release returns a pad to its running pattern".
#[test]
fn held_priority_preserves_other_pattern_hits_and_returns_at_the_next_hit() {
    use engine::pattern::{Grid, Hit, RawPattern};
    let configured = || {
        let mut e = engine(120.0, Method::Free);
        for pad in 0..2 {
            sound(&mut e, pad, vec![0.1; 600]);
            e.handle(
                0,
                Command::SetPadShape {
                    pad,
                    shape: Shape {
                        pan: if pad == 0 { -100 } else { 100 },
                        ..Shape::default()
                    },
                },
            );
        }
        let rows = [0, 240, 480, 720]
            .into_iter()
            .flat_map(|tick| (0..2).map(move |pad| Hit::new(tick, pad, 127, 0).unwrap()))
            .collect();
        e.handle(
            0,
            Command::SetPattern {
                pattern: Some(Arc::new(
                    RawPattern::new(1, Grid::Off, 0, rows).unwrap().compile(),
                )),
            },
        );
        e.handle(0, Command::TransportPlay);
        e
    };
    let mut e = configured();
    let mut control = configured();
    draw(&mut e, 4000, &[128]);
    draw(&mut control, 4000, &[128]);
    let released = press(&mut e, 0, 1, 0, false);
    let held = draw(&mut e, 10_000, &[128]);
    let ordinary = draw(&mut control, 10_000, &[128]);
    assert_eq!(held.1, ordinary.1, "the other pattern pad is unchanged");
    assert!(
        held.0[2000..]
            .iter()
            .all(|v| (*v - 0.1 * 2f32.sqrt()).abs() < 1e-6)
    );
    released.store(true, SeqCst);
    let tail = draw(&mut e, 7000, &[128]);
    let ordinary = draw(&mut control, 7000, &[128]);
    assert_eq!(tail.1, ordinary.1);
    assert_eq!(peak(&tail.0[FADE..4000]), 0.0);
    assert_eq!(&tail.0[4000..], &ordinary.0[4000..]);
    assert_eq!(e.transport().ticks, control.transport().ticks);
}

/// Scenario "Shorten a held FREE loop". The render contains rolls, then a continuous
/// window sweep into a short tonal loop. Generated sources need no external sample.
#[test]
fn render_rolls_and_a_smooth_free_window_sweep() {
    let mut e = engine(172.0, Method::Sixteenth);
    let drum: Vec<_> = (0..12_000)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let attack = (t / 0.002).min(1.0);
            attack
                * (-t * 15.0).exp()
                * ((std::f32::consts::TAU * (90.0 * t + 6.0 * (1.0 - (-t * 40.0).exp()))).sin()
                    * 0.25)
        })
        .collect();
    sound(&mut e, 0, drum);
    let mut audio = draw(&mut e, 4800, &[128]);
    let roll = press(&mut e, 0, 1, 0, false);
    let part = draw(&mut e, 72_000, &[128]);
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    roll.store(true, SeqCst);
    let part = draw(&mut e, 4800, &[128]);
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    settings(&mut e, Method::Free, Window::default());
    let free = press(&mut e, 0, 2, 0, false);
    let part = draw(&mut e, 24_000, &[128]);
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    for i in 0..400 {
        let end = 0.004 + 0.996 * (1.0 - (i + 1) as f32 / 400.0).powi(3);
        settings(&mut e, Method::Free, Window { start: 0.0, end });
        let part = draw(&mut e, 480, &[128]);
        audio.0.extend(part.0);
        audio.1.extend(part.1);
    }
    let part = draw(&mut e, 24_000, &[128]);
    assert!(peak(&part.0) > 0.01, "the short loop must still sound");
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    free.store(true, SeqCst);
    let part = draw(&mut e, 4800, &[128]);
    assert_eq!(peak(&part.0[FADE..]), 0.0);
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    sound(&mut e, 1, tone(7200, 110.0, 0.08));
    sound(&mut e, 2, tone(4800, 330.0, 0.08));
    let group: Vec<_> = (0..3)
        .map(|pad| press(&mut e, 0, pad as u64 + 10, pad, false))
        .collect();
    settings(
        &mut e,
        Method::Free,
        Window {
            start: 0.02,
            end: 0.2,
        },
    );
    for (index, hold) in group.into_iter().enumerate() {
        settings(
            &mut e,
            Method::Free,
            Window {
                start: 0.02,
                end: 0.2 - index as f32 * 0.06,
            },
        );
        let part = draw(&mut e, 24_000, &[128]);
        assert!(peak(&part.0) > 0.01);
        audio.0.extend(part.0);
        audio.1.extend(part.1);
        hold.store(true, SeqCst);
    }
    let part = draw(&mut e, 4800, &[128]);
    assert_eq!(peak(&part.0[FADE..]), 0.0);
    audio.0.extend(part.0);
    audio.1.extend(part.1);
    for channel in [&audio.0, &audio.1] {
        assert_eq!(first_non_finite(channel), None);
        assert!(peak(channel) < 0.5);
        let (frame, pair) = channel
            .windows(2)
            .enumerate()
            .max_by(|(_, a), (_, b)| (a[1] - a[0]).abs().total_cmp(&(b[1] - b[0]).abs()))
            .unwrap();
        assert!(
            max_step(channel) < 0.025,
            "step {} at {frame}: {pair:?}",
            max_step(channel)
        );
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../renders/217-pad-performance.wav");
    engine::offline::write_wav(&path, SR, &audio.0, &audio.1).unwrap();
}

/// Scenario "Record performance audio". The master tap must contain the same live
/// performance as the output when the monitor click is off.
#[test]
fn render_performance_audio_from_the_master_capture_tap() {
    let mut e = engine(172.0, Method::Free);
    sound(&mut e, 0, tone(2400, 190.0, 0.15));
    let released = press(&mut e, 0, 1, 0, false);
    let mut output = (vec![], vec![]);
    let mut captured = (vec![], vec![]);
    for block in 0..600 {
        if block == 500 {
            released.store(true, SeqCst);
        }
        if block % 20 == 0 && block < 500 {
            settings(
                &mut e,
                Method::Free,
                Window {
                    start: 0.0,
                    end: 1.0 - 0.95 * block as f32 / 500.0,
                },
            );
        }
        let (mut l, mut r) = ([0.0; 128], [0.0; 128]);
        e.process_with_master(&mut l, &mut r, |_, left, right| {
            captured.0.extend_from_slice(left);
            captured.1.extend_from_slice(right);
        });
        output.0.extend(l);
        output.1.extend(r);
    }
    assert_eq!(output, captured);
    assert!(peak(&captured.0[48_000..60_000]) > 0.1);
    assert_eq!(peak(&captured.0[65_000..]), 0.0);
    assert_eq!(first_non_finite(&captured.0), None);
    let (frame, pair) = captured
        .0
        .windows(2)
        .enumerate()
        .max_by(|(_, a), (_, b)| (a[1] - a[0]).abs().total_cmp(&(b[1] - b[0]).abs()))
        .unwrap();
    assert!(
        max_step(&captured.0) < 0.025,
        "step {} at {frame}: {pair:?}",
        max_step(&captured.0)
    );
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../renders/217-pad-performance-record.wav");
    engine::offline::write_wav(&path, SR, &captured.0, &captured.1).unwrap();
}

/// Scenario "Change timing during A1 playback".
#[test]
fn method_and_tempo_changes_keep_the_pattern_clock_and_single_onsets() {
    let mut e = engine(120.0, Method::Sixteenth);
    e.handle(
        0,
        Command::SetPattern {
            pattern: Some(Arc::new(
                engine::pattern::RawPattern::new(1, engine::pattern::Grid::Off, 0, vec![])
                    .unwrap()
                    .compile(),
            )),
        },
    );
    e.handle(0, Command::TransportPlay);
    sound(&mut e, 0, vec![0.2; 32]);
    press(&mut e, 0, 1, 0, false);
    assert_eq!(onsets(&draw(&mut e, 2048, &[128]).0, 1e-6, 32), vec![0]);
    let before = e.transport().ticks;
    settings(&mut e, Method::Eighth, Window::default());
    assert_eq!(e.transport().ticks, before);
    let next = draw(&mut e, 12_000 - 2048 + 64, &[3, 127, 991]).0;
    assert_eq!(onsets(&next, 1e-6, 32), vec![12_000 - 2048]);
    settings(&mut e, Method::Free, Window::default());
    let free = draw(&mut e, 2048, &[128]).0;
    assert!(free[1024..].iter().all(|&s| (s - 0.2).abs() < 1e-6));
    settings(&mut e, Method::SixteenthTriplet, Window::default());
    let next = draw(&mut e, 4000, &[128]).0;
    assert_eq!(
        onsets(&next[FADE..], 1e-6, 32),
        vec![16_000 - 14_112 - FADE]
    );
    let ticks = e.transport().ticks;
    e.handle(0, Command::SetTempo { bpm: 172.0 });
    assert_eq!(e.transport().ticks, ticks);
    let step = 172.0 * 960.0 / (60.0 * f64::from(SR));
    let target = 800.0;
    let expected = ((target - ticks) / step).round() as usize;
    let next = draw(&mut e, expected + 128, &[1024]).0;
    let got = onsets(&next, 1e-6, 32);
    assert_eq!(got.len(), 1);
    assert!(got[0].abs_diff(expected) <= 1, "{got:?} != {expected}");
}

/// Scenario "Shorten a held FREE loop" at one-frame windows and pitched read rates.
#[test]
fn free_windows_stay_finite_at_the_source_edges_and_pitch_limits() {
    for pitch in [-24, 0, 24] {
        for length in [1, 2, 47, 48, 479, 480, 481] {
            let mut e = engine(300.0, Method::Free);
            sound(&mut e, 0, vec![0.1; 1024]);
            e.handle(
                0,
                Command::SetPadPitch {
                    pad: 0,
                    semitones: pitch,
                },
            );
            let released = press(&mut e, 0, 1, 0, false);
            draw(&mut e, 2048, &[128]);
            settings(
                &mut e,
                Method::Free,
                Window {
                    start: (1024 - length) as f32 / 1024.0,
                    end: 1.0,
                },
            );
            let audio = draw(&mut e, 4096, &[3, 127, 991]).0;
            assert!(
                audio.iter().all(|&s| (s - 0.1).abs() < 1e-6),
                "{length}/{pitch}"
            );
            released.store(true, SeqCst);
            assert_eq!(peak(&draw(&mut e, 1024, &[128]).0[FADE..]), 0.0);
        }
    }
}

/// A grid hit uses the ordinary pad envelope and sound controls within its window.
#[test]
fn grid_window_matches_an_ordinary_pad_with_the_same_region_and_controls() {
    for hold_ms in [0, 20] {
        let configured = || {
            let mut e = engine(120.0, Method::Sixteenth);
            sound(&mut e, 0, tone(10_000, 220.0, 0.1));
            for command in [
                Command::SetPadGain { pad: 0, gain: 0.45 },
                Command::SetPadPitch {
                    pad: 0,
                    semitones: 7,
                },
                Command::SetPadShape {
                    pad: 0,
                    shape: Shape {
                        pan: 50,
                        hold_ms,
                        ..Shape::default()
                    },
                },
                Command::SetPadEnvelope {
                    pad: 0,
                    attack_ms: 0,
                    decay_ms: 200,
                    release_ms: 0,
                },
                Command::SetPadDrive { pad: 0, drive: 0.3 },
                Command::SetPadFilter {
                    pad: 0,
                    settings: engine::filter::FilterSettings {
                        kind: engine::filter::FilterKind::LowPass,
                        cutoff_hz: 900.0,
                        resonance: 0.2,
                    },
                },
            ] {
                e.handle(0, command);
            }
            e
        };
        let mut ordinary = configured();
        ordinary.handle(
            0,
            Command::SetPadRegion {
                pad: 0,
                region: Region {
                    start: 3400,
                    end: 6600,
                },
            },
        );
        ordinary.handle(
            0,
            Command::PadPress {
                pad: 0,
                velocity: 1.0,
            },
        );
        let mut repeated = configured();
        repeated.handle(
            0,
            Command::SetPadRegion {
                pad: 0,
                region: Region {
                    start: 1000,
                    end: 9000,
                },
            },
        );
        press(&mut repeated, 0, 1, 0, false);
        settings(
            &mut repeated,
            Method::Sixteenth,
            Window {
                start: 0.3,
                end: 0.7,
            },
        );
        let actual = draw(&mut repeated, 4000, &[128]);
        let expected = draw(&mut ordinary, 4000, &[128]);
        for (actual, expected) in actual
            .0
            .iter()
            .chain(&actual.1)
            .zip(expected.0.iter().chain(&expected.1))
        {
            assert!(
                (actual - expected).abs() < 1e-5,
                "hold {hold_ms}: {actual} != {expected}"
            );
        }
    }
}
