//! The loop on the chop screen (49): the preview plays a region over and over, takes a new
//! region at the next turn, fades at every seam. Spec scenarios: "The slice over and over",
//! "No click at the seam", "Move a bound while it loops". The render goes to
//! `renders/49-loop.wav` for the owner's ears.

use std::path::Path;
use std::sync::Arc;

use engine::checks::{first_non_finite, max_step, peak};
use engine::offline::{Event, Scenario, render, write_wav};
use engine::{Command, Engine, Region, Sample};

const SR: u32 = 48_000;

/// A tone loud to its last sample: a seam without a fade would click.
fn tone() -> Arc<Sample> {
    Arc::new(Sample::mono(
        (0..48_000)
            .map(|i| 0.5 * (std::f32::consts::TAU * 220.0 * i as f32 / SR as f32).sin())
            .collect(),
    ))
}

fn at(frame: usize, cmd: Command) -> Event {
    Event { frame, cmd }
}

fn run(frames: usize, events: Vec<Event>) -> Vec<f32> {
    let sc = Scenario {
        sample_rate: SR,
        frames,
        events,
    };
    render(&mut Engine::new(SR), &sc, 128).0
}

fn slice(start: usize, end: usize) -> Region {
    Region { start, end }
}

/// The start of a preview of `region` with the loop on.
fn looping(sound: &Arc<Sample>, region: Region) -> Vec<Event> {
    vec![
        at(
            0,
            Command::PreviewLoop {
                region: Some(region),
            },
        ),
        at(
            0,
            Command::Preview {
                sound: Some(sound.clone()),
                region,
            },
        ),
    ]
}

/// The output frames where the sound dips to near silence: the seams of the loop.
fn seams(buf: &[f32]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for (w, chunk) in buf.chunks(48).enumerate() {
        let rms = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
        let at = w * 48;
        if rms < 0.05 && out.last().is_none_or(|&l| at > l + 1_000) {
            out.push(at);
        }
    }
    out
}

/// "The slice over and over": 10 000 frames looped plays on past three turns; with the
/// loop off it plays once.
#[test]
fn the_slice_over_and_over() {
    let sound = tone();
    let region = slice(10_000, 20_000);
    let buf = run(35_000, looping(&sound, region));
    for turn in 0..3 {
        let part = &buf[turn * 10_000 + 1_000..turn * 10_000 + 9_000];
        assert!(peak(part) > 0.4, "turn {} sounds", turn + 1);
    }
    assert!(peak(&buf[30_500..34_500]) > 0.4, "and goes on");
    let once = run(
        35_000,
        vec![at(
            0,
            Command::Preview {
                sound: Some(sound),
                region,
            },
        )],
    );
    assert_eq!(peak(&once[11_000..]), 0.0, "off: once");
}

/// "No click at the seam": the loop's steps are no larger than the tone's own.
#[test]
fn no_click_at_the_seam() {
    let sound = tone();
    let buf = run(35_000, looping(&sound, slice(10_000, 20_000)));
    assert_eq!(first_non_finite(&buf), None);
    assert!(peak(&buf) < 1.0, "no clipping");
    let own = max_step(&sound.left[10_000..20_000]);
    let step = max_step(&buf);
    assert!(step <= own * 1.01, "step {step}, the tone's own {own}");
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/49-loop.wav");
    write_wav(&out, SR, &buf, &buf).unwrap();
}

/// "Move a bound while it loops": the end moved left in the middle of the second turn
/// shortens the third, and the sound does not stop in between.
#[test]
fn move_a_bound_while_it_loops() {
    let sound = tone();
    let mut events = looping(&sound, slice(10_000, 20_000));
    events.push(at(
        15_000,
        Command::PreviewLoop {
            region: Some(slice(10_000, 15_000)),
        },
    ));
    let buf = run(36_000, events);
    let found = seams(&buf);
    let near = |want: usize| found.iter().any(|&s| s.abs_diff(want) < 200);
    assert!(near(10_000) && near(20_000), "the full turns: {found:?}");
    assert!(
        near(25_000) && near(30_000),
        "the short turns after the move: {found:?}"
    );
    assert!(
        peak(&buf[15_000..20_000]) > 0.4,
        "the second turn plays to its old end"
    );
}

#[test]
fn start_a_short_chop_loop() {
    let sound = Arc::new(Sample::mono(vec![0.4; 1024]));
    for length in [1, 2, 47, 48, 479, 480, 481] {
        let region = slice(1024 - length, 1024);
        let mut events = looping(&sound, region);
        events.push(at(
            4096,
            Command::Preview {
                sound: None,
                region,
            },
        ));
        let output = run(5120, events);
        assert_eq!(first_non_finite(&output), None);
        for turn in output[..4096].chunks_exact(length).skip(1) {
            assert!(peak(turn) >= 0.39, "{length} frames must sound each turn");
            if length > 1 {
                assert_eq!(turn[0], 0.0, "the seam is on time");
            }
        }
        assert_eq!(peak(&output[4608..]), 0.0);
    }
}

#[test]
fn short_chop_loops_follow_both_edges() {
    let sound = tone();
    let long = slice(1200, 2160);
    let medium = slice(1200, 1680);
    let short = slice(1632, 1680);
    let mut events = looping(&sound, long);
    let stage = 24_576;
    for (index, region) in [medium, short, long].into_iter().enumerate() {
        events.push(at(
            (index + 1) * stage,
            Command::PreviewLoop {
                region: Some(region),
            },
        ));
    }
    events.push(at(
        4 * stage,
        Command::Preview {
            sound: None,
            region: long,
        },
    ));
    let output = run(4 * stage + 4096, events);
    assert_eq!(first_non_finite(&output), None);
    assert!(peak(&output) < 1.0);
    assert!(
        max_step(&output) < 0.04,
        "largest step {}",
        max_step(&output)
    );
    for window in output[..4 * stage].as_chunks::<960>().0 {
        assert!(peak(window) > 0.08, "sound across edits");
    }
    // At frame 24,960 the last 960-frame turn ends. Later turns use each new span.
    let mut seam = 960;
    while seam < 4 * stage {
        assert_eq!(output[seam], 0.0, "seam at {seam}");
        seam += match seam / stage {
            0 | 3 => 960,
            1 => 480,
            _ => 48,
        };
    }
    assert_eq!(peak(&output[4 * stage + 1024..]), 0.0);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/212-short-chop-loop.wav");
    write_wav(&path, SR, &output, &output).unwrap();
}
