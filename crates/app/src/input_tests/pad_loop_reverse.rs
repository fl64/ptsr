//! Changes 235 and 236: loop and reverse pads on the screen, the keys, the knobs and the saved
//! project.

use super::*;
use crate::pads::Param;
use crate::tests::test_app;

/// 54 "Up down walks the parameters" through every page; pad-playback 21: "The page
/// follows the picked parameter".
#[test]
fn tab_moves_to_the_tone_page() {
    let mut app = test_app();
    app.apply(input::Action::PadEdit);
    let mut pages = Vec::new();
    for _ in 0..crate::pads::ORDER_ALL.len() {
        app.apply(input::Action::ParamNext);
        pages.push((app.pads.param, app.pads.page().0));
    }
    assert_eq!(
        pages,
        [
            (Param::Pitch, "TONE"),
            (Param::Pan, "TONE"),
            (Param::FineTune, "TONE"),
            (Param::Attack, "ENV"),
            (Param::Decay, "ENV"),
            (Param::Release, "ENV"),
            (Param::Hold, "ENV"),
            (Param::Loop, "PLAY"),
            (Param::Xfade, "PLAY"),
            (Param::Reverse, "PLAY"),
            (Param::Filter, "FILTER"),
            (Param::Cutoff, "FILTER"),
            (Param::Reso, "FILTER"),
            (Param::Drive, "FX"),
            (Param::Send1, "FX"),
            (Param::Send2, "FX"),
            (Param::Velocity, "HIT"),
            (Param::Curve, "HIT"),
            (Param::Group, "HIT"),
            (Param::Source, "SOURCE"),
            (Param::Start, "SOURCE"),
            (Param::End, "SOURCE"),
            (Param::Volume, "TONE"),
        ]
    );
    assert_eq!(
        app.pads.page().1,
        [Param::Volume, Param::Pitch, Param::Pan, Param::FineTune]
    );
}

/// 56 and 237 "SOURCE last": K past the hold of ENV picks loop on PLAY, K past the reso of
/// FILTER picks the drive on FX, HIT follows FX, and SOURCE is last before TONE.
#[test]
fn source_last() {
    let mut app = test_app();
    app.apply(input::Action::PadEdit);
    let walk_past = |app: &mut crate::App, last: Param| {
        while app.pads.param != last {
            app.apply(input::Action::ParamNext);
        }
        app.apply(input::Action::ParamNext);
        (app.pads.param, app.pads.page().0)
    };
    assert_eq!(walk_past(&mut app, Param::Hold), (Param::Loop, "PLAY"));
    assert_eq!(
        walk_past(&mut app, Param::Reverse),
        (Param::Filter, "FILTER")
    );
    assert_eq!(walk_past(&mut app, Param::Reso), (Param::Drive, "FX"));
    assert_eq!(walk_past(&mut app, Param::Send2), (Param::Velocity, "HIT"));
    assert_eq!(walk_past(&mut app, Param::Group), (Param::Source, "SOURCE"));
    assert_eq!(walk_past(&mut app, Param::End).0, Param::Volume);
    assert_eq!(
        crate::pads::page_names(),
        ["TONE", "ENV", "PLAY", "FILTER", "FX", "HIT", "SOURCE"]
    );
}

fn alt_key(drive: &mut Drive, letter: char, kitty: bool, kind: KeyEventKind) {
    drive.app.keyboard_event(
        &drive.keymap,
        &KeyEvent::new_with_kind(KeyCode::Char(letter), M::ALT, kind),
        kitty,
        &mut drive.down,
        &mut drive.held,
        &mut drive.mods,
    );
}

fn alt_tap(drive: &mut Drive, letter: char, kitty: bool) -> Frame {
    alt_key(drive, letter, kitty, KeyEventKind::Press);
    alt_key(drive, letter, kitty, KeyEventKind::Release);
    drive.frame()
}

fn shape_commands(frame: &Frame) -> Vec<(usize, engine::pad_shape::Shape)> {
    frame
        .commands()
        .into_iter()
        .filter_map(|command| match command {
            Command::SetPadShape { pad, shape } => Some((*pad, *shape)),
            _ => None,
        })
        .collect()
}

/// One press changes the setting once for each marked pad, and one undo restores them.
fn toggles_marked_pads(letters: [char; 2], read: fn(&crate::App, usize) -> bool) {
    for kitty in [false, true] {
        for letter in letters {
            let mut drive = Drive::new();
            drive.app.pads.marked.extend([0, 17]);
            let before = drive.app.before();
            let frame = alt_tap(&mut drive, letter, kitty);
            let sent = shape_commands(&frame);
            assert_eq!(sent.len(), 2, "{letter} kitty {kitty}");
            assert!(sent.iter().all(|(pad, _)| [0, 17].contains(pad)));
            for pad in 0..engine::PADS {
                assert_eq!(read(&drive.app, pad), [0, 17].contains(&pad), "{letter}");
            }
            assert_eq!(drive.app.history.len(), 1);
            drive.tap(KeyCode::Char('z'), M::CONTROL);
            for (pad, snapshot) in before.pads.iter().enumerate() {
                assert_eq!(&drive.app.pads.snapshot(pad), snapshot);
            }
        }
    }
}

/// Scenario "Alt+O toggles loop in both layouts" (235 keyboard).
#[test]
fn alt_o_toggles_loop_in_both_layouts() {
    toggles_marked_pads(['o', 'щ'], |app, pad| app.pads.play_shape(pad).looped);
}

/// Scenario "Alt+Comma toggles reverse in both layouts" (236 keyboard).
#[test]
fn alt_comma_toggles_reverse_in_both_layouts() {
    toggles_marked_pads([',', 'б'], |app, pad| app.pads.play_shape(pad).reverse);
}

fn chop_drive() -> Drive {
    let mut drive = Drive::new();
    drive.prepare_chop(Arc::new(Sample::mono(vec![0.2; 48_000])), 4);
    assert_eq!(drive.app.screen, Screen::Chop);
    drive
}

/// Scenario "Alt+O loops on Pads and on Chop" (235 keyboard).
#[test]
fn alt_o_loops_on_pads_and_on_chop() {
    for letter in ['o', 'щ'] {
        let mut drive = chop_drive();
        let shapes = drive.app.pads.shape;
        let looping = drive.app.chop.as_ref().unwrap().looping;
        let frame = alt_tap(&mut drive, letter, false);
        assert!(shape_commands(&frame).is_empty());
        assert_eq!(drive.app.chop.as_ref().unwrap().looping, !looping);
        assert_eq!(drive.app.pads.shape, shapes, "no pad changes loop");
    }
}

/// Scenario "Alt+Comma does nothing on Chop" (236 keyboard).
#[test]
fn alt_comma_does_nothing_on_chop() {
    for letter in [',', 'б'] {
        let mut drive = chop_drive();
        let shapes = drive.app.pads.shape;
        let seen = |drive: &Drive| {
            let c = drive.app.chop.as_ref().unwrap();
            format!(
                "{} {} {:?} {:?} {:?}",
                c.looping, c.as_pad, c.markers, c.range, c.view
            )
        };
        let chop = seen(&drive);
        let frame = alt_tap(&mut drive, letter, false);
        assert!(shape_commands(&frame).is_empty());
        assert_eq!(drive.app.pads.shape, shapes);
        assert_eq!(seen(&drive), chop);
        assert!(drive.app.history.is_empty());
    }
}

fn tone() -> Arc<Sample> {
    Arc::new(Sample::mono(vec![0.2; 48_000]))
}

/// A gate loop at -24 dB in mute group 8 with a filter.
fn gate_loop(pad: usize, reverse: bool) -> Drive {
    let mut drive = Drive::new();
    drive.load_pad(pad, tone(), "loop");
    let pads = &mut drive.app.pads;
    pads.selected = pad;
    pads.gate[pad] = true;
    pads.volume_db[pad] = -24;
    pads.group[pad] = 8;
    pads.filter[pad] = engine::filter::FilterKind::LowPass;
    (pads.shape[pad].looped, pads.shape[pad].reverse) = (true, reverse);
    drive.app.edit = true;
    drive.frame();
    drive
}

fn screen_text(drive: &mut Drive, width: u16, height: u16) -> String {
    super::mode_lines::strip_rows(drive, width, height).join("\n")
}

/// Each pair is a size and the texts that the screen shows at that size.
fn shows(pad: usize, reverse: bool, sizes: [((u16, u16), [&str; 2]); 2]) {
    for ((width, height), texts) in sizes {
        let mut drive = gate_loop(pad, reverse);
        let text = screen_text(&mut drive, width, height);
        for want in texts {
            assert!(text.contains(want), "{width}x{height}: {want}\n{text}");
        }
        let gate_words = text.matches("PG n/").count();
        assert_eq!(
            gate_words,
            text.matches("PG n/a").count(),
            "a cut word\n{text}"
        );
    }
}

/// Scenario "A loop pad shows its glyph" (235 and 236 pad-playback).
#[test]
fn a_loop_pad_shows_its_glyph() {
    shows(
        6,
        false,
        [
            ((120, 40), ["│ ⇥↻ -24 mute 8 ✱", "mode    gate loop"]),
            ((80, 26), ["│ ⇥↻ -24 m8", "mode   gate loop"]),
        ],
    );
}

/// Scenario "A reverse loop pad shows both glyphs" (236 pad-playback).
/// Scenario "The panel names a loop and reverse mode" (pad-playback): the 80x26 panel.
#[test]
fn a_reverse_loop_pad_shows_both_glyphs() {
    shows(
        7,
        true,
        [
            (
                (120, 40),
                ["│ ⇥↻◂ -24 mute 8 ✱", "mode    gate loop reverse"],
            ),
            ((80, 26), ["│ ⇥↻◂ -24 m8", "mode   gate loop rev"]),
        ],
    );
}

/// Scenario "F1 names the mode glyphs" (235 and 236 pad-playback): loop and reverse.
#[test]
fn f1_names_the_loop_and_reverse_glyphs() {
    let drive = Drive::new();
    let f1 = crate::full_help(&drive.keymap, Screen::Pads, true);
    for (glyph, word) in [
        ("no mark", "one-shot"),
        ("⇥", "gate"),
        ("↻", "loop"),
        ("◂", "reverse"),
    ] {
        assert!(
            f1.iter().any(|(g, t)| g == glyph && t.contains(word)),
            "{glyph}"
        );
    }
}

/// Row knobs of the pad edit pages: rows 1, 2 and 3 (221).
const ROW_1: u8 = 36;
const ROW_2: u8 = 34;
const ROW_3: u8 = 32;

/// Scenario "The play cell opens the PLAY page" (235 command-panel).
#[test]
fn the_play_cell_opens_the_play_page() {
    let mut drive = reach_drive_from(hold_drive(), panel::View::Pads, tone());
    hold(&mut drive, true);
    labelled_press(&mut drive, panel::View::PadEdit, "play");
    assert_eq!(drive.app.pads.page().0, "PLAY");
    assert_eq!(drive.app.pads.param, Param::Loop);
    assert_eq!(drive.app.panel_snapshot().unwrap().knob_page, Some("PLAY"));
    let abs = drive.app.pads.selected_abs();
    turn(&mut drive, ROW_1, 65);
    assert!(drive.app.pads.play_shape(abs).looped);
    let xfade = drive.app.pads.play_shape(abs).xfade_ms;
    turn(&mut drive, ROW_2, 65);
    assert!(drive.app.pads.play_shape(abs).xfade_ms > xfade);
}

/// Scenario "The PLAY page follows ENV" (237 editing).
#[test]
fn the_play_page_follows_env() {
    let mut keyboard = reach_drive(panel::View::PadEdit, tone());
    keyboard.app.pads.param = Param::Hold;
    keyboard.tap(KeyCode::Tab, M::NONE);
    assert_eq!(keyboard.app.pads.page().0, "PLAY");
    assert_eq!(keyboard.app.pads.param, Param::Loop);
    let mut controller = reach_drive(panel::View::PadEdit, tone());
    controller.load_pad(17, tone(), "marked");
    controller.app.pads.marked.extend([0, 17]);
    controller.app.pads.param = Param::Loop;
    turn(&mut controller, ROW_1, 65);
    assert!(
        [0, 17]
            .iter()
            .all(|&pad| controller.app.pads.play_shape(pad).looped)
    );
    assert!(!controller.app.pads.play_shape(1).looped);
    turn(&mut controller, ROW_1, 63);
    assert!(
        [0, 17]
            .iter()
            .all(|&pad| !controller.app.pads.play_shape(pad).looped)
    );
}

/// Scenario "Knob 3 of PLAY turns reverse" (236 editing).
#[test]
fn knob_3_of_play_turns_reverse() {
    let mut controller = reach_drive(panel::View::PadEdit, tone());
    controller.app.pads.param = Param::Loop;
    turn(&mut controller, ROW_3, 65);
    let mut keyboard = reach_drive(panel::View::PadEdit, tone());
    keyboard.app.pads.param = Param::Reverse;
    keyboard.tap(KeyCode::Char('l'), M::NONE);
    for drive in [&mut controller, &mut keyboard] {
        assert!(drive.app.pads.play_shape(0).reverse);
        let text = screen_text(drive, 120, 40);
        let cell = |line: &str| line.starts_with("│ ") && line.contains('◂');
        assert!(text.lines().any(cell), "{text}");
    }
}

/// Scenario "The region length limits a long crossfade" (235 pad-playback): the panel.
#[test]
fn the_panel_shows_the_crossfade_that_plays() {
    let mut drive = reach_drive(
        panel::View::PadEdit,
        Arc::new(Sample::mono(vec![0.2; 14_400])),
    );
    drive.app.pads.shape[0].looped = true;
    drive.app.pads.param = Param::Xfade;
    // a held L repeats the coarse step
    drive.key(KeyCode::Char('l'), M::NONE, KeyEventKind::Press);
    for _ in 0..120 {
        drive.key(KeyCode::Char('l'), M::NONE, KeyEventKind::Repeat);
    }
    drive.key(KeyCode::Char('l'), M::NONE, KeyEventKind::Release);
    drive.frame();
    assert_eq!(drive.app.pads.play_shape(0).xfade_ms, 1000);
    let text = screen_text(&mut drive, 120, 40);
    assert!(text.contains("xfade   150 ms"), "{text}");
}

/// Scenario "Loop off limits the saved hold" (235 pad-playback): the keys and the panel.
#[test]
fn loop_off_keeps_the_saved_hold() {
    let mut drive = Drive::new();
    drive.load_pad(0, tone(), "loop");
    drive.app.pads.selected = 0;
    (
        drive.app.pads.shape[0].looped,
        drive.app.pads.shape[0].hold_ms,
    ) = (true, 10_000);
    alt_tap(&mut drive, 'o', false);
    assert!(!drive.app.pads.play_shape(0).looped);
    assert_eq!(drive.app.pads.play_shape(0).hold_ms, 2000);
    drive.app.pads.param = Param::Hold;
    assert_eq!(drive.app.pads.param_value(), "2000 ms");
    let frame = alt_tap(&mut drive, 'o', false);
    assert_eq!(drive.app.pads.play_shape(0).hold_ms, 10_000);
    assert!(
        shape_commands(&frame)
            .iter()
            .any(|(_, s)| s.looped && s.hold_ms == 10_000)
    );
}

/// Scenario "Swap moves the loop settings" (235 pad-assignment).
#[test]
fn swap_moves_the_loop_settings() {
    let mut drive = Drive::new();
    drive.load_pad(0, tone(), "loop");
    drive.load_pad(1, tone(), "hit");
    (drive.app.pads.gate[0], drive.app.pads.gate[1]) = (true, false);
    let shape = &mut drive.app.pads.shape[0];
    (shape.looped, shape.xfade_ms) = (true, 40);
    let (loop_pad, one_shot) = (drive.app.pads.snapshot(0), drive.app.pads.snapshot(1));
    drive.app.pads.selected = 0;
    drive.tap(KeyCode::Char('x'), M::CONTROL);
    drive.pad_press(Source::Keyboard, 1);
    drive.pad_release(Source::Keyboard, 1);
    let pads = &drive.app.pads;
    assert!(pads.gate[1] && pads.play_shape(1).looped);
    assert_eq!(pads.play_shape(1).xfade_ms, 40);
    assert!(!pads.gate[0] && !pads.play_shape(0).looped);
    drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert_eq!(drive.app.pads.snapshot(0), loop_pad);
    assert_eq!(drive.app.pads.snapshot(1), one_shot);
}

/// Scenario "Copy takes the reverse setting" (236 pad-assignment).
#[test]
fn copy_takes_the_reverse_setting() {
    let mut drive = Drive::new();
    drive.load_pad(0, tone(), "reverse");
    drive.load_pad(1, tone(), "forward");
    drive.app.pads.shape[0].reverse = true;
    drive.app.pads.selected = 0;
    drive.tap(KeyCode::Char('c'), M::CONTROL);
    drive.pad_press(Source::Keyboard, 1);
    drive.pad_release(Source::Keyboard, 1);
    // the target has a sound: Enter confirms the replacement
    let placed = drive.tap(KeyCode::Enter, M::NONE);
    assert!(drive.app.pads.play_shape(1).reverse);
    assert!(
        shape_commands(&placed)
            .iter()
            .any(|(pad, s)| *pad == 1 && s.reverse)
    );
    let undone = drive.tap(KeyCode::Char('z'), M::CONTROL);
    assert!(!drive.app.pads.play_shape(1).reverse);
    assert!(
        shape_commands(&undone)
            .iter()
            .any(|(pad, s)| *pad == 1 && !s.reverse)
    );
}

const BEAT: usize = 24_000;

/// A one-shot loop pad 0 in an A1 recording pass of one bar at 120 BPM.
fn loop_recording() -> Drive {
    use super::super::patterns::{app_capture_drive, app_capture_sound, app_capture_start};
    let mut drive = app_capture_drive(vec![]);
    drive.app.pads.pattern.as_mut().unwrap().quantize = "1/16".into();
    app_capture_sound(
        &mut drive,
        0,
        Arc::new(Sample::mono(vec![0.1; 4_800])),
        false,
    );
    drive.app.pads.selected = 0;
    alt_tap(&mut drive, 'o', true);
    drive.app.flush_audio();
    app_capture_start(&mut drive, 1);
    drive
}

fn recorded_hits(drive: &mut Drive) -> Vec<[u32; 4]> {
    use super::super::patterns::{app_capture_frames, record_controls_idle};
    app_capture_frames(drive, 0);
    drive.tap(KeyCode::Esc, M::NONE);
    record_controls_idle(drive);
    drive.app.pads.pattern.as_ref().unwrap().hits.clone()
}

/// Scenario "A start hit and a stop hit make one note" (235 patterns).
#[test]
fn a_start_hit_and_a_stop_hit_make_one_note() {
    use super::super::patterns::app_capture_frames;
    for source in [Source::Keyboard, Source::Notes] {
        let mut drive = loop_recording();
        for _ in 0..2 {
            drive.pad_press(source, 0);
            app_capture_frames(&mut drive, 128);
            drive.pad_release(source, 0);
            app_capture_frames(&mut drive, 2 * BEAT - 128);
        }
        let hits = recorded_hits(&mut drive);
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(
            (hits[0][0] % 3840, hits[0][1], hits[0][3]),
            (0, 0, 1920),
            "{hits:?}"
        );
    }
}

/// Scenario "An unfinished loop records to the pattern end" (235 patterns).
#[test]
fn an_unfinished_loop_records_to_the_pattern_end() {
    use super::super::patterns::app_capture_frames;
    let mut drive = loop_recording();
    app_capture_frames(&mut drive, BEAT);
    drive.pad_press(Source::Keyboard, 0);
    app_capture_frames(&mut drive, 128);
    drive.pad_release(Source::Keyboard, 0);
    app_capture_frames(&mut drive, 3 * BEAT + 2_000);
    let hits = recorded_hits(&mut drive);
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!((hits[0][0] % 3840, hits[0][3]), (960, 2880), "{hits:?}");
}

/// The PLAY page hints name the knobs after an SMC-PAD input and the keys after a key.
#[test]
fn play_page_hints_follow_the_last_input_device() {
    for (width, height) in [(80, 26), (120, 40)] {
        let mut controller = reach_drive(panel::View::PadEdit, tone());
        controller.app.pads.param = Param::Loop;
        turn(&mut controller, ROW_3, 65);
        let text = screen_text(&mut controller, width, height);
        for words in ["7 loop", "5 xfade", "3 reverse", "P1 twice to close"] {
            assert!(text.contains(words), "{width}x{height}: {words}\n{text}");
        }
        let mut keyboard = reach_drive(panel::View::PadEdit, tone());
        keyboard.app.pads.param = Param::Loop;
        keyboard.tap(KeyCode::Char('l'), M::NONE);
        let text = screen_text(&mut keyboard, width, height);
        assert!(text.contains("Esc close"), "{width}x{height}\n{text}");
        assert!(
            !text.contains("P1 twice to close"),
            "{width}x{height}\n{text}"
        );
    }
}
