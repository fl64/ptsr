//! Loop pads (235) and reverse pads (236) through the production engine, without devices.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use engine::checks::{first_non_finite, max_step, peak};
use engine::offline::write_wav;
use engine::pad_shape::{HOLD_NO_END, Shape};
use engine::pattern::{Grid, Hit, RawPattern};
use engine::performance::{Method, Settings};
use engine::{Command, Engine, PadMode, Sample};

const SR: u32 = 48_000;
const MS: usize = SR as usize / 1000;

fn engine(pads: Vec<Vec<f32>>) -> Engine {
    Engine::with_sounds(SR, vec![], pads)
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

fn looped(e: &mut Engine, pad: usize, shape: Shape) {
    e.handle(
        0,
        Command::SetPadShape {
            pad,
            shape: Shape {
                looped: true,
                ..shape
            },
        },
    );
}

fn reverse(e: &mut Engine, pad: usize, shape: Shape) {
    e.handle(
        0,
        Command::SetPadShape {
            pad,
            shape: Shape {
                reverse: true,
                ..shape
            },
        },
    );
}

fn env(e: &mut Engine, pad: usize, attack_ms: u16, decay_ms: u16, release_ms: u16) {
    e.handle(
        0,
        Command::SetPadEnvelope {
            pad,
            attack_ms,
            decay_ms,
            release_ms,
        },
    );
}

fn tone(frames: usize, hz: f32, level: f32) -> Vec<f32> {
    (0..frames)
        .map(|i| (i as f32 * std::f32::consts::TAU * hz / SR as f32).sin() * level)
        .collect()
}

/// A level-steady sound that does not match itself at a seam, as a drum loop does not.
fn noise(frames: usize, level: f32) -> Vec<f32> {
    let mut seed = 0x2357_u32;
    let mut last = 0.0;
    (0..frames)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let white = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
            last += (white - last) * 0.2;
            last * level
        })
        .collect()
}

/// Commands at frames: each one before its frame renders.
fn draw(e: &mut Engine, frames: usize, mut events: Vec<(usize, Command)>) -> Vec<f32> {
    events.sort_by_key(|(at, _)| *at);
    let mut left = vec![0.0; frames];
    let mut right = vec![0.0; frames];
    let mut at = 0;
    let mut events = events.into_iter().peekable();
    while at < frames {
        while let Some((_, cmd)) = events.next_if(|(when, _)| *when <= at) {
            e.handle(0, cmd);
        }
        let next = events.peek().map_or(frames, |(when, _)| *when);
        let end = (at + 256).min(next).min(frames).max(at + 1);
        e.process(&mut left[at..end], &mut right[at..end]);
        at = end;
    }
    assert_eq!(first_non_finite(&left), None);
    assert!(peak(&left) < 1.0, "peak {}", peak(&left));
    left
}

fn rms(signal: &[f32]) -> f32 {
    (signal.iter().map(|s| s * s).sum::<f32>() / signal.len().max(1) as f32).sqrt()
}

fn db(a: f32, b: f32) -> f32 {
    20.0 * (a / b).log10()
}

fn hit(pad: usize) -> Command {
    Command::PadPress { pad, velocity: 1.0 }
}

fn silent(signal: &[f32]) -> bool {
    peak(signal) < 1e-6
}

fn wav(name: &str, signal: &[f32]) {
    assert_eq!(first_non_finite(signal), None);
    assert!(peak(signal) < 1.0);
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../renders")
        .join(name);
    write_wav(&path, SR, signal, signal).unwrap();
}

/// Scenario "A one-shot loop plays past its region end".
#[test]
fn a_one_shot_loop_plays_past_its_region_end() {
    let mut e = engine(vec![tone(500 * MS, 220.0, 0.3)]);
    looped(&mut e, 0, Shape::default());
    let out = draw(&mut e, 2100 * MS, vec![(MS, hit(0))]);
    for window in out[50 * MS..2050 * MS].chunks(10 * MS) {
        assert!(rms(window) > 0.15, "a silent stretch in the loop");
    }
}

/// Scenario "A gate loop plays while the owner holds the pad".
#[test]
fn a_gate_loop_plays_while_the_owner_holds_the_pad() {
    let mut e = engine(vec![tone(300 * MS, 220.0, 0.3)]);
    e.handle(
        0,
        Command::SetPadMode {
            pad: 0,
            mode: PadMode::Gate,
        },
    );
    looped(&mut e, 0, Shape::default());
    env(&mut e, 0, 0, 0, 50);
    let out = draw(
        &mut e,
        1700 * MS,
        vec![(0, hit(0)), (1500 * MS, Command::PadRelease { pad: 0 })],
    );
    assert!(rms(&out[1400 * MS..1490 * MS]) > 0.15);
    let fade = &out[1500 * MS..1550 * MS];
    assert!(rms(&fade[..10 * MS]) > rms(&fade[40 * MS..]));
    assert!(silent(&out[1560 * MS..]));
    assert!(max_step(&out) < 0.05);
    wav("235-pad-loop-gate.wav", &out);
}

/// Scenario "A second hit stops a one-shot loop".
#[test]
fn a_second_hit_stops_a_one_shot_loop() {
    let mut e = engine(vec![tone(300 * MS, 220.0, 0.3)]);
    looped(&mut e, 0, Shape::default());
    env(&mut e, 0, 0, 0, 50);
    let out = draw(&mut e, 2000 * MS, vec![(0, hit(0)), (1000 * MS, hit(0))]);
    assert!(rms(&out[900 * MS..990 * MS]) > 0.15);
    assert!(rms(&out[1000 * MS..1010 * MS]) > rms(&out[1040 * MS..1050 * MS]));
    assert!(silent(&out[1060 * MS..]), "the second hit started a loop");
}

/// Scenario "A mute group stops a loop".
#[test]
fn a_mute_group_stops_a_loop() {
    let mut e = engine(vec![tone(300 * MS, 220.0, 0.3), vec![0.0; 10 * MS]]);
    looped(&mut e, 0, Shape::default());
    for pad in [0, 1] {
        e.handle(0, Command::SetPadGroup { pad, group: 1 });
    }
    let out = draw(&mut e, 1000 * MS, vec![(0, hit(0)), (500 * MS, hit(1))]);
    assert!(rms(&out[400 * MS..490 * MS]) > 0.15);
    assert!(silent(&out[520 * MS..]));
}

/// Scenario "The seam has no click".
#[test]
fn the_seam_has_no_click() {
    let mut render = Vec::new();
    for xfade_ms in [0, 10, 100] {
        // 217 Hz over 300 ms ends near a peak: a hard seam would jump.
        let mut e = engine(vec![tone(300 * MS, 217.0, 0.3)]);
        looped(
            &mut e,
            0,
            Shape {
                xfade_ms,
                ..Shape::default()
            },
        );
        let out = draw(&mut e, 2500 * MS, vec![(MS, hit(0))]);
        let step = max_step(&out[2 * MS..]);
        assert!(step < 0.02, "xfade {xfade_ms} ms: step {step}");
        render.extend_from_slice(&out);

        let mut e = engine(vec![noise(300 * MS, 0.5)]);
        looped(
            &mut e,
            0,
            Shape {
                xfade_ms,
                ..Shape::default()
            },
        );
        let out = draw(&mut e, 2500 * MS, vec![(0, hit(0))]);
        let xfade = (xfade_ms as usize).max(2) * MS;
        let lap = 300 * MS - xfade;
        let first = rms(&out[..lap]);
        for k in 1..8 {
            let level = rms(&out[k * lap..(k + 1) * lap]);
            let change = db(level, first).abs();
            assert!(change < 0.5, "xfade {xfade_ms} ms lap {k}: {change} dB");
        }
    }
    wav("235-pad-loop-seams.wav", &render);
}

/// Scenario "The region length limits a long crossfade".
#[test]
fn the_region_length_limits_a_long_crossfade() {
    let mut e = engine(vec![tone(300 * MS, 217.0, 0.3)]);
    looped(
        &mut e,
        0,
        Shape {
            xfade_ms: 1000,
            ..Shape::default()
        },
    );
    let out = draw(&mut e, 1200 * MS, vec![(0, hit(0))]);
    assert!(max_step(&out) < 0.02);
    assert!(rms(&out[200 * MS..1100 * MS]) > 0.1);
}

/// Scenario "A loop decays once from the hit".
#[test]
fn a_loop_decays_once_from_the_hit() {
    let mut e = engine(vec![noise(400 * MS, 0.5)]);
    looped(
        &mut e,
        0,
        Shape {
            hold_ms: 1000,
            ..Shape::default()
        },
    );
    env(&mut e, 0, 0, 2000, 0);
    let out = draw(&mut e, 3500 * MS, vec![(0, hit(0))]);
    let full = rms(&out[..400 * MS]);
    for window in out[..1000 * MS].chunks(50 * MS) {
        assert!(db(rms(window), full).abs() < 1.5, "a dip before the decay");
    }
    let middle = rms(&out[1950 * MS..2050 * MS]);
    assert!(db(middle, full) < -4.0 && db(middle, full) > -8.0);
    assert!(silent(&out[3010 * MS..]));
}

/// Scenario "A loop with no end hold plays until the stop".
#[test]
fn a_loop_with_no_end_hold_plays_until_the_stop() {
    let mut e = engine(vec![noise(300 * MS, 0.5)]);
    looped(
        &mut e,
        0,
        Shape {
            hold_ms: HOLD_NO_END,
            ..Shape::default()
        },
    );
    env(&mut e, 0, 0, 500, 100);
    let out = draw(
        &mut e,
        40_500 * MS,
        vec![(0, hit(0)), (40_000 * MS, hit(0))],
    );
    let early = rms(&out[1000 * MS..2000 * MS]);
    let late = rms(&out[38_900 * MS..39_900 * MS]);
    assert!(db(late, early).abs() < 1.0);
    assert!(silent(&out[40_110 * MS..]));
    wav("235-pad-loop-no-end.wav", &out[38_000 * MS..]);
}

/// Scenario "Loop off limits the saved hold" (sound part).
#[test]
fn loop_off_limits_the_saved_hold() {
    for (loop_on, until_ms) in [(false, 2000), (true, 10_000)] {
        let mut e = engine(vec![noise(12_000 * MS, 0.5)]);
        e.handle(
            0,
            Command::SetPadShape {
                pad: 0,
                shape: Shape {
                    looped: loop_on,
                    hold_ms: 10_000,
                    ..Shape::default()
                },
            },
        );
        env(&mut e, 0, 0, 100, 0);
        let out = draw(&mut e, 11_000 * MS, vec![(0, hit(0))]);
        assert!(rms(&out[(until_ms - 200) * MS..(until_ms - 100) * MS]) > 0.05);
        assert!(silent(&out[(until_ms + 110) * MS..]), "loop {loop_on}");
    }
}

fn pattern(bars: u8, rows: &[[u32; 4]]) -> Arc<engine::pattern::Pattern> {
    Arc::new(
        RawPattern::new(
            bars,
            Grid::Sixteenth,
            0,
            rows.iter()
                .map(|&[t, p, v, g]| Hit::new(t, p as usize, v as u8, g).unwrap())
                .collect(),
        )
        .unwrap()
        .compile(),
    )
}

fn frames(ticks: f64, bpm: f64) -> usize {
    (ticks * 60.0 * f64::from(SR) / (bpm * 960.0)).round() as usize
}

fn first_loud(signal: &[f32], from: usize) -> usize {
    from + signal[from..].iter().position(|s| s.abs() > 1e-4).unwrap()
}

fn last_loud(signal: &[f32], before: usize) -> usize {
    signal[..before]
        .iter()
        .rposition(|s| s.abs() > 1e-4)
        .unwrap()
}

/// Scenario "A loop note plays the same on every lap".
#[test]
fn a_loop_note_plays_the_same_on_every_lap() {
    let mut render = Vec::new();
    for bpm in [120.0, 172.0] {
        let mut e = engine(vec![]);
        sound(&mut e, 0, vec![0.3; 100 * MS]);
        looped(&mut e, 0, Shape::default());
        e.handle(0, Command::SetTempo { bpm });
        e.handle(
            0,
            Command::SetPattern {
                pattern: Some(pattern(1, &[[0, 0, 127, 1920]])),
            },
        );
        e.handle(0, Command::TransportPlay);
        let bar = frames(3840.0, bpm);
        let out = draw(&mut e, 4 * bar, vec![]);
        for lap in 0..4 {
            let start = lap * bar;
            assert!(
                first_loud(&out, start).abs_diff(start) <= 1,
                "{bpm} lap {lap} start"
            );
            let release = start + frames(1920.0, bpm);
            assert!(
                rms(&out[release - 20 * MS..release]) > 0.2,
                "{bpm} lap {lap}"
            );
            // The next lap can start one frame before the rounded bar length.
            let end = last_loud(&out, start + bar - 2);
            assert!(
                end >= release && end <= release + 5 * MS + 1,
                "{bpm} lap {lap} end {end} release {release}"
            );
        }
        render.extend_from_slice(&out);
    }
    wav("235-pad-loop-pattern.wav", &render);
}

/// Scenario "Stop releases a pattern loop note".
#[test]
fn stop_releases_a_pattern_loop_note() {
    let mut e = engine(vec![]);
    sound(&mut e, 0, vec![0.3; 100 * MS]);
    looped(&mut e, 0, Shape::default());
    env(&mut e, 0, 0, 0, 30);
    e.handle(
        0,
        Command::SetPattern {
            pattern: Some(pattern(1, &[[0, 0, 127, 0]])),
        },
    );
    e.handle(0, Command::TransportPlay);
    let out = draw(&mut e, 3000 * MS, vec![(500 * MS, Command::TransportStop)]);
    assert!(rms(&out[400 * MS..490 * MS]) > 0.2, "the open note plays");
    assert!(silent(&out[540 * MS..]), "a later lap started the loop");
}

/// Scenario "Roll restarts a loop and the release ends it".
#[test]
fn roll_restarts_a_loop_and_the_release_ends_it() {
    let bpm = 120.0;
    let mut e = engine(vec![]);
    e.handle(0, Command::SetTempo { bpm });
    e.handle(0, Command::PerformanceSession { session: 235 });
    e.handle(
        0,
        Command::PerformanceSettings {
            session: 235,
            revision: e.performance().revision + 1,
            settings: Settings {
                method: Method::Sixteenth,
            },
        },
    );
    // A falling ramp: each restart jumps back up to the loud start.
    sound(
        &mut e,
        0,
        (0..400 * MS).map(|i| 0.4 - i as f32 * 1e-6).collect(),
    );
    looped(&mut e, 0, Shape::default());
    env(&mut e, 0, 0, 0, 20);
    e.handle(
        0,
        Command::PerformancePress {
            session: 235,
            id: 1,
            pad: 0,
            velocity: 1.0,
            released: Arc::new(AtomicBool::new(false)),
            one_bar: false,
        },
    );
    let bar = frames(3840.0, bpm);
    let step = frames(240.0, bpm);
    let out = draw(
        &mut e,
        bar + 200 * MS,
        vec![(bar, Command::PerformanceRelease { id: 1 })],
    );
    for k in 1..15 {
        let at = k * step;
        assert!(out[at + MS] > out[at - MS], "no restart at step {k}");
    }
    assert!(silent(&out[bar + 40 * MS..]), "the loop kept playing");
}

fn ramp(frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|i| 0.05 + 0.4 * i as f32 / frames as f32)
        .collect()
}

/// Scenario "A reverse pad plays its region backward".
#[test]
fn a_reverse_pad_plays_its_region_backward() {
    let source = tone(300 * MS, 220.0, 0.3)
        .iter()
        .zip(ramp(300 * MS))
        .map(|(t, r)| t * r * 2.0)
        .collect::<Vec<_>>();
    let mut e = engine(vec![source.clone()]);
    let forward = draw(&mut e, 400 * MS, vec![(0, hit(0))]);
    let mut e = engine(vec![source.clone()]);
    reverse(&mut e, 0, Shape::default());
    let backward = draw(&mut e, 400 * MS, vec![(0, hit(0))]);
    let length = |s: &[f32]| s.iter().rposition(|x| x.abs() > 1e-6).unwrap();
    assert!(length(&forward).abs_diff(length(&backward)) <= 1);
    for k in (10 * MS..290 * MS).step_by(MS) {
        let expected = source[source.len() - 1 - k];
        assert!((backward[k] - expected).abs() < 1e-3, "frame {k}");
    }
}

/// Scenario "A reverse loop repeats from the region end".
#[test]
fn a_reverse_loop_repeats_from_the_region_end() {
    let mut e = engine(vec![ramp(200 * MS)]);
    reverse(
        &mut e,
        0,
        Shape {
            looped: true,
            xfade_ms: 20,
            ..Shape::default()
        },
    );
    let out = draw(&mut e, 800 * MS, vec![(0, hit(0))]);
    assert!(max_step(&out[3 * MS..]) < 0.02, "a click at a seam");
    let lap = 180 * MS;
    for k in 0..3 {
        let at = 25 * MS + k * lap;
        assert!(out[at] > out[at + 100 * MS], "lap {k} does not fall");
    }
}

/// Scenario "The first reverse frame does not click".
#[test]
fn the_first_reverse_frame_does_not_click() {
    let mut e = engine(vec![vec![0.5; 300 * MS]]);
    reverse(&mut e, 0, Shape::default());
    let out = draw(&mut e, 400 * MS, vec![(MS, hit(0))]);
    let start = &out[MS..4 * MS];
    assert!(
        max_step(start) < 0.5 / (2 * MS) as f32 * 1.1,
        "{}",
        max_step(start)
    );
    assert!((out[3 * MS] - 0.5).abs() < 1e-3, "full level after 2 ms");
}

/// Scenario "The attack starts at the first heard frame".
#[test]
fn the_attack_starts_at_the_first_heard_frame() {
    let mut e = engine(vec![ramp(1000 * MS)]);
    reverse(&mut e, 0, Shape::default());
    env(&mut e, 0, 200, 100, 0);
    let out = draw(&mut e, 1100 * MS, vec![(0, hit(0))]);
    // The first heard frame is the loud region end: half level after half the attack.
    let heard = 0.45 - 0.4 * 100.0 / 1000.0;
    assert!(
        (out[100 * MS] - heard * 0.5).abs() < 0.01,
        "{}",
        out[100 * MS]
    );
    assert!(out[300 * MS] > 0.3);
    assert!(
        out[950 * MS] < out[900 * MS] * 0.6,
        "the end fades toward the region start"
    );
}

/// A decaying noise hit, as a snare.
fn snare(frames: usize) -> Vec<f32> {
    noise(frames, 1.0)
        .iter()
        .enumerate()
        .map(|(i, n)| n * (-(i as f32) / (60 * MS) as f32).exp())
        .collect()
}

/// The owner render of 236: each sound forward, backward with attack 0 and with 200 ms, then
/// a reverse loop over four laps that a second hit stops.
#[test]
fn the_reverse_render_has_each_case() {
    let chord: Vec<f32> = [220.0, 277.2, 329.6]
        .iter()
        .map(|&hz| tone(600 * MS, hz, 0.15))
        .fold(vec![0.0; 600 * MS], |sum, t| {
            sum.iter().zip(t).map(|(a, b)| a + b).collect()
        })
        .iter()
        .enumerate()
        .map(|(i, s)| s * (1.0 - i as f32 / (600 * MS) as f32))
        .collect();
    let mut out = Vec::new();
    for source in [snare(400 * MS), chord] {
        for (backward, attack) in [(false, 0), (true, 0), (true, 200)] {
            let mut e = engine(vec![source.clone()]);
            if backward {
                reverse(&mut e, 0, Shape::default());
            }
            env(&mut e, 0, attack, 0, 0);
            let part = draw(&mut e, 900 * MS, vec![(0, hit(0))]);
            // a backward start fades in from silence; a forward one starts as the sample does
            if backward {
                assert!(part[0].abs() < 0.01, "a click at the start: {}", part[0]);
            }
            assert!(rms(&part[..300 * MS]) > 0.01, "the hit is heard");
            assert!(silent(&part[700 * MS..]), "silence after the sound");
            out.extend(part);
        }
    }
    let drums = noise(250 * MS, 0.6);
    let mut e = engine(vec![drums.clone()]);
    reverse(
        &mut e,
        0,
        Shape {
            looped: true,
            ..Shape::default()
        },
    );
    env(&mut e, 0, 0, 0, 80);
    let lap = 250 * MS - 10 * MS;
    let part = draw(
        &mut e,
        4 * lap + 500 * MS,
        vec![(0, hit(0)), (4 * lap, hit(0))],
    );
    // a seam steps no more than the sound itself does
    let steps = max_step(&part[3 * MS..4 * lap]);
    assert!(
        steps <= max_step(&drums) * 1.1,
        "a click at a seam: {steps}"
    );
    for k in 0..4 {
        let lap_rms = rms(&part[k * lap + 20 * MS..(k + 1) * lap - 20 * MS]);
        assert!(lap_rms > 0.05, "lap {k} is heard");
    }
    assert!(
        silent(&part[4 * lap + 200 * MS..]),
        "the second hit stops the loop"
    );
    out.extend(part);
    wav("236-pad-reverse.wav", &out);
}
