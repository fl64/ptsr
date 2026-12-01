//! Callback allocation and retirement checks for held performances (217).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

use engine::performance::{Method, Settings, Window};
use engine::rt::{Realtime, Stats};
use engine::{Command, Engine, Retired, Sample};

struct Counting;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.with(|calls| calls.set(calls.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        CALLS.with(|calls| calls.set(calls.get() + 1));
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn process(rt: &mut Realtime) -> [f32; 128] {
    let (mut left, mut right) = ([0.0; 128], [0.0; 128]);
    let before = CALLS.with(Cell::get);
    rt.process(&mut left, &mut right);
    assert_eq!(
        CALLS.with(Cell::get),
        before,
        "callback allocates or frees memory"
    );
    assert!(
        left.iter()
            .chain(&right)
            .all(|s| s.is_finite() && s.abs() < 1.0)
    );
    left
}

fn press(id: u64, pad: usize, released: Arc<AtomicBool>) -> Command {
    Command::PerformancePress {
        session: 217,
        id,
        pad,
        velocity: 1.0,
        released,
        one_bar: false,
    }
}

fn settings(method: Method, end: f32, revision: u64) -> Command {
    Command::PerformanceSettings {
        session: 217,
        revision,
        settings: Settings {
            method,
            window: Window { start: 0.0, end },
        },
    }
}

/// Scenario "A paused interface cannot hold a MIDI performance open".
/// A full retirement queue cannot delay the source's release signal.
#[test]
fn release_remains_independent_of_ui_and_full_retirement() {
    let (mut tx, rx) = rtrb::RingBuffer::new(16);
    let (mut garbage, mut trash) = rtrb::RingBuffer::new(1);
    garbage
        .push(Retired::Sample(Arc::new(Sample::default())))
        .unwrap();
    let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.1; 1000]]);
    e.set_garbage(garbage);
    let stats = Arc::new(Stats::default());
    let mut rt = Realtime::new(e, vec![rx], stats.clone(), 48_000);
    let released = Arc::new(AtomicBool::new(false));
    let weak = Arc::downgrade(&released);
    tx.push(Command::PerformanceSession { session: 217 })
        .unwrap();
    tx.push(settings(Method::Free, 1.0, 1)).unwrap();
    tx.push(press(1, 0, released.clone())).unwrap();
    for _ in 0..10 {
        process(&mut rt);
    }
    assert!(stats.performance(0).unwrap().contains(0));
    released.store(true, SeqCst);
    drop(released);
    for _ in 0..4 {
        process(&mut rt);
    }
    assert!(process(&mut rt).iter().all(|&s| s == 0.0));
    assert!(!stats.performance(0).unwrap().contains(0));
    assert!(
        weak.upgrade().is_some(),
        "last reference must wait for retirement space"
    );
    drop(trash.pop().unwrap());
    process(&mut rt);
    assert!(
        weak.upgrade().is_some(),
        "last reference is now in the retirement queue"
    );
    drop(trash.pop().unwrap());
    assert!(
        weak.upgrade().is_none(),
        "the worker frees it outside the callback"
    );
}

/// Scenario "Performance stays independent of redraws" at the bounded hold limit,
/// with 32 voices, window edits, method changes and stop.
#[test]
fn bounded_holds_and_window_changes_do_not_allocate_or_free() {
    let (mut tx, rx) = rtrb::RingBuffer::new(512);
    let (garbage, mut trash) = rtrb::RingBuffer::new(1024);
    let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.001; 1200]]);
    e.set_garbage(garbage);
    let stats = Arc::new(Stats::default());
    let mut rt = Realtime::new(e, vec![rx], stats.clone(), 48_000);
    tx.push(Command::PerformanceSession { session: 217 })
        .unwrap();
    tx.push(settings(Method::Free, 1.0, 1)).unwrap();
    let holds: Vec<_> = (0..256)
        .map(|id| {
            let hold = Arc::new(AtomicBool::new(false));
            tx.push(press(id + 1, id as usize % 32, hold.clone()))
                .unwrap();
            hold
        })
        .collect();
    for _ in 0..10 {
        process(&mut rt);
    }
    tx.push(press(257, 0, Arc::new(AtomicBool::new(false))))
        .unwrap();
    process(&mut rt);
    assert_eq!(stats.performance(0).unwrap().refused, 1);
    for (revision, method) in Method::ALL.into_iter().enumerate() {
        tx.push(settings(
            method,
            0.01 * (revision + 1) as f32,
            revision as u64 + 2,
        ))
        .unwrap();
        for _ in 0..40 {
            process(&mut rt);
        }
    }
    for hold in &holds {
        hold.store(true, SeqCst);
    }
    drop(holds);
    for _ in 0..4 {
        process(&mut rt);
    }
    assert!(process(&mut rt).iter().all(|&s| s == 0.0));
    tx.push(Command::Panic).unwrap();
    tx.push(Command::PerformanceSession { session: 0 }).unwrap();
    process(&mut rt);
    assert_eq!(stats.performance(0).unwrap().session, 0);
    while let Ok(retired) = trash.pop() {
        drop(retired);
    }
}

/// A rejected source owns its last Arc reference until retirement has space.
#[test]
fn stale_and_invalid_presses_wait_without_freeing_on_the_callback() {
    for (session, pad, released_at_send) in [(216, 0, false), (217, 128, false), (217, 0, true)] {
        let (mut tx, rx) = rtrb::RingBuffer::new(4);
        let (mut garbage, mut trash) = rtrb::RingBuffer::new(1);
        garbage
            .push(Retired::Sample(Arc::new(Sample::default())))
            .unwrap();
        let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.1; 1000]]);
        e.set_garbage(garbage);
        let stats = Arc::new(Stats::default());
        let mut rt = Realtime::new(e, vec![rx], stats.clone(), 48_000);
        tx.push(Command::PerformanceSession { session: 217 })
            .unwrap();
        process(&mut rt);
        let released = Arc::new(AtomicBool::new(released_at_send));
        let weak = Arc::downgrade(&released);
        tx.push(Command::PerformancePress {
            session,
            id: 1,
            pad,
            velocity: 1.0,
            released,
            one_bar: false,
        })
        .unwrap();
        for _ in 0..4 {
            process(&mut rt);
        }
        assert_eq!(tx.slots(), 3, "rejected command waits in its input queue");
        drop(trash.pop().unwrap());
        process(&mut rt);
        assert_eq!(tx.slots(), 4);
        assert!(weak.upgrade().is_some());
        assert_eq!(stats.performance(0).unwrap().refused, 1);
        drop(trash.pop().unwrap());
        assert!(weak.upgrade().is_none());
    }
}

/// A MIDI release can arrive between queue admission and command execution.
#[test]
fn release_between_admission_and_execution_needs_no_retirement_slot() {
    let (mut garbage, mut trash) = rtrb::RingBuffer::new(1);
    garbage
        .push(Retired::Sample(Arc::new(Sample::default())))
        .unwrap();
    let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.1; 1000]]);
    e.handle(0, Command::PerformanceSession { session: 217 });
    e.set_garbage(garbage);
    let released = Arc::new(AtomicBool::new(false));
    let command = press(1, 0, released.clone());
    assert!(e.can_handle(&command));
    released.store(true, SeqCst);
    let before = CALLS.with(Cell::get);
    e.handle(0, command);
    let (mut left, mut right) = ([0.0; 128], [0.0; 128]);
    e.process(&mut left, &mut right);
    assert_eq!(CALLS.with(Cell::get), before);
    assert!(left.iter().all(|&s| s == 0.0));
    assert!(!e.performance().contains(0));
    drop(trash.pop().unwrap());
    let before = CALLS.with(Cell::get);
    e.process(&mut left, &mut right);
    assert_eq!(CALLS.with(Cell::get), before);
}

/// Stale epochs and unready projects retire input ownership without playing it.
#[test]
fn project_guards_retain_rejected_sources_outside_the_callback() {
    use engine::rt::{ProjectCommand, ProjectMessage, ProjectState};
    for (epoch, ready_at_send, ready) in [(1, true, 0), (0, false, 0), (0, true, 1)] {
        let project = Arc::new(ProjectState::default());
        project.ready.store(ready, SeqCst);
        let (mut tx, rx) = rtrb::RingBuffer::new(4);
        let (mut garbage, mut trash) = rtrb::RingBuffer::new(1);
        garbage
            .push(Retired::Sample(Arc::new(Sample::default())))
            .unwrap();
        let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.1; 1000]]);
        e.handle(0, Command::PerformanceSession { session: 217 });
        e.handle(0, settings(Method::Free, 1.0, 1));
        e.set_garbage(garbage);
        let stats = Arc::new(Stats::default());
        let mut rt = Realtime::with_project(e, vec![rx], stats.clone(), 48_000, project);
        let released = Arc::new(AtomicBool::new(false));
        let weak = Arc::downgrade(&released);
        tx.push(ProjectCommand {
            epoch,
            ready_at_send,
            command: ProjectMessage::Command(press(1, 0, released)),
        })
        .unwrap();
        for _ in 0..4 {
            assert!(process(&mut rt).iter().all(|&s| s == 0.0));
        }
        assert!(
            weak.upgrade().is_some(),
            "rejected ownership waits for retirement space"
        );
        drop(trash.pop().unwrap());
        assert!(process(&mut rt).iter().all(|&s| s == 0.0));
        assert_eq!(tx.slots(), 4);
        assert!(!stats.performance(0).unwrap().contains(0));
        assert!(weak.upgrade().is_some());
        drop(trash.pop().unwrap());
        assert!(weak.upgrade().is_none());
    }
}

/// Scenario "Stop or replacement clears a performance" through the project epoch.
#[test]
fn replacing_a_project_closes_held_sources_with_full_retirement() {
    use engine::rt::ProjectState;
    let project = Arc::new(ProjectState::default());
    let (mut garbage, mut trash) = rtrb::RingBuffer::new(1);
    garbage
        .push(Retired::Sample(Arc::new(Sample::default())))
        .unwrap();
    let released = Arc::new(AtomicBool::new(false));
    let mut e = Engine::with_sounds(48_000, vec![], vec![vec![0.1; 1000]]);
    e.handle(0, Command::PerformanceSession { session: 217 });
    e.handle(0, settings(Method::Free, 1.0, 1));
    e.handle(0, press(1, 0, released.clone()));
    e.set_garbage(garbage);
    let stats = Arc::new(Stats::default());
    let mut rt = Realtime::with_project(e, vec![], stats.clone(), 48_000, project.clone());
    for _ in 0..10 {
        process(&mut rt);
    }
    assert!(stats.performance(0).unwrap().contains(0));
    project.epoch.store(1, SeqCst);
    for _ in 0..4 {
        process(&mut rt);
    }
    assert!(released.load(SeqCst));
    assert!(process(&mut rt).iter().all(|&s| s == 0.0));
    assert_eq!(stats.performance(1).unwrap().session, 0);
    assert_eq!(stats.performance(0), None);
    drop(trash.pop().unwrap());
    process(&mut rt);
}
