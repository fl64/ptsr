//! Thirty-two held voices with moving windows and the fastest grid method.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

use engine::performance::{Method, Settings, Window};
use engine::rt::{Realtime, Stats};
use engine::{Command, Engine, MAX_VOICES};

use crate::support::{Report, attribution::Trace};

pub fn run(
    budget: f64,
    trace: &mut Trace,
    blocks: usize,
    setup: impl Fn(&mut dyn FnMut(Command)),
) -> io::Result<bool> {
    let mut exceeded = false;
    for (method, label) in [
        (Method::Free, "32 held FREE voices and window sweep"),
        (
            Method::ThirtySecondTriplet,
            "32 held grid voices and window sweep",
        ),
    ] {
        let sound = (0..12_000)
            .map(|i| (i as f32 * 0.03).sin() * 0.001)
            .collect();
        let mut engine = Engine::with_sounds(48_000, engine::click(48_000), vec![sound]);
        engine.enable_master_output();
        setup(&mut |command| {
            if !matches!(command, Command::PadPress { .. }) {
                engine.handle(0, command);
            }
        });
        engine.handle(0, Command::PerformanceSession { session: 217 });
        engine.handle(
            0,
            Command::PerformanceSettings {
                session: 217,
                revision: 1,
                settings: Settings {
                    method,
                    window: Window::default(),
                },
            },
        );
        let holds: Vec<_> = (0..MAX_VOICES)
            .map(|pad| {
                let released = Arc::new(AtomicBool::new(false));
                engine.handle(
                    0,
                    Command::PerformancePress {
                        session: 217,
                        id: pad as u64 + 1,
                        pad,
                        velocity: 1.0,
                        released: released.clone(),
                        one_bar: false,
                    },
                );
                released
            })
            .collect();
        let (garbage, mut trash) = rtrb::RingBuffer::new(512);
        engine.set_garbage(garbage);
        let (mut tx, rx) = rtrb::RingBuffer::new(16);
        let mut realtime = Realtime::new(engine, vec![rx], Arc::new(Stats::default()), 48_000);
        let (mut left, mut right) = ([0.0; 128], [0.0; 128]);
        let mut samples = Vec::with_capacity(blocks);
        for block in 0..blocks {
            let phase = (block % 256) as f32 / 255.0;
            let start = 0.2 * phase;
            let end = start + 0.002 + 0.08 * (1.0 - phase);
            tx.push(Command::PerformanceSettings {
                session: 217,
                revision: block as u64 + 2,
                settings: Settings {
                    method,
                    window: Window { start, end },
                },
            })
            .unwrap();
            samples
                .push(trace.measure(label, 0, block, || realtime.process(&mut left, &mut right))?);
            while let Ok(retired) = trash.pop() {
                drop(retired);
            }
        }
        let report = Report::new(&samples, budget)?;
        report.write(label, &mut io::stdout().lock())?;
        exceeded |= report.wall.over_target != 0;
        for hold in holds {
            hold.store(true, SeqCst);
        }
        let release = trace.measure("performance release", 0, blocks, || {
            realtime.process(&mut left, &mut right)
        })?;
        let report = Report::new(&[release], budget)?;
        report.write("performance release", &mut io::stdout().lock())?;
        exceeded |= report.wall.over_target != 0;
    }
    Ok(exceeded)
}
