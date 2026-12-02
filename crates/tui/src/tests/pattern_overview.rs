//! Pattern screen geometry at the supported terminal sizes.

use super::*;
use crate::pattern_screen::overview_page_layout;
use ratatui::buffer::Buffer;

fn view(rows: Vec<Vec<PatternCell>>, beat_cells: usize, total: usize) -> PatternOverview {
    PatternOverview {
        header: String::new(),
        status: "Stopped".into(),
        length: "1 bar  120 BPM".into(),
        mode: None,
        mode_name: None,
        pads_steps: false,
        state_label: None,
        next: None,
        rows,
        names: vec!["sample".into(); 128],
        active_pads: [1, 0, 0, 0, 0, 0, 0, 0],
        hide_empty: true,
        beat_cells,
        playhead: None,
        recording_lines: Vec::new(),
        hit_destination: None,
        first_cell: 0,
        total_cells: total,
        editing: false,
        cursor: Some(0),
        cursor_hint: None,
        event_choice: None,
        event_velocity: None,
        detail: Some("step 1.1 · sample · no hit".into()),
        setup: "bars 1 · tempo 120".into(),
        setup_key: None,
        setup_focus: false,
        empty: None,
    }
}

fn draw(width: u16, height: u16, pads: &Pads, view: &PatternOverview) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
    term.draw(|frame| {
        let status = Status {
            badges: Vec::new(),
            save: SaveStatus::Clean,
            backend: None,
            recording: false,
            buffer_size: 128,
            sample_rate: 48_000,
            load_peak: 0.0,
            xruns: 0,
            master_db: 0,
            meters: ([-60.0, -60.0], [-60.0, -60.0], None, false),
            no_releases: false,
            notice: None,
            project: None,
        };
        pattern_overview(frame, Rect::new(0, 0, width, height), pads, view, &status)
    })
    .unwrap();
    term.backend().buffer().clone()
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

/// The center column of a cell on the page.
fn center(label: usize, width: usize, page: usize, cell: usize) -> u16 {
    let cell_width = (width - label - 1) / page;
    (label + 1 + cell * cell_width + (cell_width - 1) / 2) as u16
}

/// Scenario "Overview fixed cells align every division".
#[test]
fn overview_fixed_cells_align_every_division() {
    for (width, height) in [(80u16, 26u16), (120, 40)] {
        for beat_cells in [1, 2, 3, 4, 6, 8, 12, 16] {
            let total = 4 * beat_cells;
            let (page, label) = overview_page_layout(width as usize, beat_cells, total);
            let cell_width = (width as usize - label - 1) / page;
            assert!(cell_width >= 3, "{width}: beat {beat_cells}");
            let mut rows = vec![vec![PatternCell::default(); page]; 128];
            rows[0][0] = PatternCell {
                count: 1,
                off_grid: false,
                max_velocity: 127,
            };
            let mut shown = view(rows, beat_cells, total);
            shown.playhead = Some(beat_cells.min(page - 1));
            let buffer = draw(width, height, &idle_pads(), &shown);
            assert!(row(&buffer, 0).contains("F5 PATTERN"));
            for cell in 0..page {
                let x = center(label, width as usize, page, cell);
                let number = if cell.is_multiple_of(beat_cells) {
                    (cell / beat_cells + 1).to_string()
                } else {
                    "·".into()
                };
                assert_eq!(
                    buffer[(x, 2)].symbol(),
                    number,
                    "{width}, beat {beat_cells}, {cell}"
                );
                let glyph = if cell == 0 { "█" } else { "·" };
                assert_eq!(
                    buffer[(x, 3)].symbol(),
                    glyph,
                    "{width}, beat {beat_cells}, {cell}"
                );
                if cell == 0 {
                    assert_eq!(buffer[(x, 3)].bg, CYAN);
                } else if shown.playhead == Some(cell) {
                    assert_eq!(buffer[(x, 3)].bg, PLATE);
                }
            }
        }
    }
}

/// Scenario "Pattern ruler keeps the destination visible".
#[test]
fn pattern_ruler_keeps_the_destination_visible() {
    for (width, height) in [(80, 26), (120, 40)] {
        let (page, label) = overview_page_layout(width as usize, 4, 32);
        let mut shown = view(vec![vec![PatternCell::default(); page]; 128], 4, 32);
        shown.recording_lines = (0..page).map(|cell| cell % 2 == 0).collect();
        shown.playhead = Some(1);
        shown.hit_destination = Some(2);
        for pads_steps in [false, true] {
            shown.pads_steps = pads_steps;
            let screen = draw(width, height, &idle_pads(), &shown);
            let x = |step| center(label, width as usize, page, step);
            let cell_width = (width as usize - label - 1) / page;
            let edge = |step: usize| (label + (step + 1) * cell_width) as u16;
            assert_eq!(screen[(edge(0), 2)].symbol(), "•");
            assert_eq!(screen[(x(1), 3)].bg, PLATE);
            assert_eq!(screen[(edge(2), 2)].symbol(), "◆");
            assert_eq!(screen[(edge(2), 2)].fg, MAGENTA);
            assert_eq!(
                screen[(x(2), 2)].symbol(),
                if pads_steps { "3" } else { "·" }
            );
        }
        shown.hit_destination = Some(16);
        let screen = draw(width, height, &idle_pads(), &shown);
        assert!(row(&screen, 0).contains("◆ 2.1"));
        assert!(!row(&screen, 2).contains('◆'));
    }
}

/// Scenario "Browse away from playback".
#[test]
fn browse_away_from_playback() {
    let mut view = view(vec![vec![PatternCell::default(); 16]; 128], 4, 16 * 64);
    for (width, height) in [(80, 26), (120, 40)] {
        view.first_cell = 16 * 50;
        view.playhead = Some(0);
        let screen = draw(width, height, &idle_pads(), &view);
        assert!(row(&screen, 1).starts_with(" loop ▼"));
        assert!(row(&screen, 1).contains('━'));
        assert_eq!(screen[(6, 1)].bg, BG);
        view.playhead = Some(view.first_cell);
        let screen = draw(width, height, &idle_pads(), &view);
        let marker = (0..width)
            .find(|&x| screen[(x, 1)].symbol() == "▼")
            .unwrap();
        assert_eq!(screen[(marker, 1)].bg, CYAN);
        view.playhead = None;
        assert!(!row(&draw(width, height, &idle_pads(), &view), 1).contains('▼'));
    }
}

/// Scenario "The map fits the full bank".
#[test]
fn the_map_fits_the_full_bank() {
    for (width, height) in [(80, 26), (120, 40)] {
        let (page, _) = overview_page_layout(width.into(), 16, 4096);
        let mut shown = view(vec![vec![PatternCell::default(); page]; 128], 16, 4096);
        shown.active_pads.fill(u16::MAX);
        shown.hide_empty = false;
        shown.first_cell = 4096 - page;
        shown.playhead = Some(0);
        let mut pads = idle_pads();
        pads.selected = 0;
        let buffer = draw(width, height, &pads, &shown);
        let header = row(&buffer, 0);
        assert!(header.contains('▼') && header.contains('━'), "{header}");
        assert!(header.contains(&format!("page {0}/{0}", 4096 / page)));
        for cue in ["▶ 1", " velocity", " setup "] {
            assert!((1..height).any(|y| row(&buffer, y).contains(cue)), "{cue}");
        }
    }
}

/// Scenario "Pattern screen pages hold whole beats".
#[test]
fn pattern_screen_pages_hold_whole_beats() {
    for width in [80, 120] {
        // 1/16 shows one bar.
        assert_eq!(overview_page_layout(width, 4, 64).0, 16);
        for beat_cells in [1, 2, 3, 4, 6, 8, 12, 16] {
            let bar = 4 * beat_cells;
            let (page, label) = overview_page_layout(width, beat_cells, 2 * bar);
            assert!(
                page == bar || page == 2 * beat_cells || page == beat_cells,
                "{width}: {beat_cells} → {page}"
            );
            assert!(page.is_multiple_of(beat_cells));
            assert!(3 * page < width - label || page == beat_cells);
            if 3 * bar < width - label {
                assert_eq!(page, bar, "a bar that fits is one page");
            }
        }
    }
    // 1/32 is half a bar at 80 columns and one bar at 120 columns.
    assert_eq!(overview_page_layout(80, 8, 64).0, 16);
    assert_eq!(overview_page_layout(120, 8, 64).0, 32);
}

/// Scenario "Overview velocity levels keep event marks".
#[test]
fn overview_velocity_levels_keep_event_marks() {
    for (width, height) in [(80u16, 26u16), (120, 40)] {
        let (page, label) = overview_page_layout(width as usize, 4, 16);
        let mut rows = vec![vec![PatternCell::default(); page]; 128];
        for (index, velocity) in [1, 42, 43, 84, 85, 127].into_iter().enumerate() {
            rows[0][index] = PatternCell {
                count: if index == 5 { 2 } else { 1 },
                off_grid: index == 4,
                max_velocity: velocity,
            };
        }
        let mut shown = view(rows, 4, 16);
        shown.cursor = Some(6);
        shown.detail = Some("step 1.7 · sample · loud (vel 85)".into());
        let buffer = draw(width, height, &idle_pads(), &shown);
        let text = (0..height)
            .map(|y| row(&buffer, y))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("vel 85"), "{width}x{height}: {text}");
        for (index, (glyph, color)) in [
            ("▪", DIM),
            ("▪", DIM),
            ("▓", TEXT),
            ("▓", TEXT),
            ("~", WHITE),
            ("2", WHITE),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = &buffer[(center(label, width as usize, page, index), 3)];
            assert_eq!(cell.symbol(), glyph, "{width}x{height}, cell {index}");
            assert_eq!(cell.fg, color, "{width}x{height}, cell {index}");
        }
    }
}

/// Scenario "Velocity lane follows the selected row".
#[test]
fn velocity_lane_follows_the_selected_row() {
    for (width, height) in [(80u16, 26u16), (120, 40)] {
        let (page, label) = overview_page_layout(width as usize, 4, 16);
        let mut rows = vec![vec![PatternCell::default(); page]; 128];
        rows[0][0] = PatternCell {
            count: 1,
            off_grid: false,
            max_velocity: 10,
        };
        rows[0][1] = PatternCell {
            count: 1,
            off_grid: false,
            max_velocity: 127,
        };
        rows[1][2] = PatternCell {
            count: 1,
            off_grid: false,
            max_velocity: 127,
        };
        let mut shown = view(rows, 4, 16);
        shown.active_pads = [0b11, 0, 0, 0, 0, 0, 0, 0];
        let lane = |selected: usize| {
            let mut pads = idle_pads();
            pads.selected = selected;
            let buffer = draw(width, height, &pads, &shown);
            let y = (0..height)
                .find(|&y| row(&buffer, y).starts_with(" velocity"))
                .unwrap();
            (0..3)
                .map(|cell| {
                    buffer[(center(label, width as usize, page, cell), y)]
                        .symbol()
                        .to_string()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(lane(0), ["▁", "█", "·"], "{width}x{height}");
        assert_eq!(lane(1), ["·", "·", "█"], "{width}x{height}");
    }
}

/// Scenario "Step cursor shows one time across pad rows".
#[test]
fn step_cursor_shows_one_time_across_pad_rows() {
    for (width, height) in [(80u16, 26u16), (120, 40)] {
        let (page, label) = overview_page_layout(width as usize, 4, 16);
        let mut rows = vec![vec![PatternCell::default(); page]; 128];
        rows[0][1].count = 1;
        rows[1][2].count = 1;
        let mut shown = view(rows, 4, 16);
        shown.active_pads = [0b11, 0, 0, 0, 0, 0, 0, 0];
        shown.editing = true;
        shown.cursor = Some(1);
        shown.playhead = Some(2);
        let mut pads = idle_pads();
        pads.selected = 1;
        let buffer = draw(width, height, &pads, &shown);
        let cursor = center(label, width as usize, page, 1);
        for y in [2, 3, 4] {
            assert_eq!(buffer[(cursor, y)].bg, CYAN, "{width}x{height}, row {y}");
        }
        assert_eq!(buffer[(0, 4)].symbol(), "▶");
        assert_eq!(
            buffer[(center(label, width as usize, page, 2), 3)].bg,
            PLATE
        );

        let mut overlap = shown.clone();
        overlap.playhead = Some(1);
        let buffer = draw(width, height, &pads, &overlap);
        for y in [2, 3, 4] {
            assert_eq!(buffer[(cursor, y)].bg, CYAN);
            assert_eq!(buffer[(cursor, y)].fg, PLATE);
        }
    }
}

/// Scenario "Step Edit badge and pad keys show the pads mode".
#[test]
fn step_edit_badge_and_pad_keys_show_the_pads_mode() {
    let keys = [
        "1", "2", "3", "4", "Q", "W", "E", "R", "A", "S", "D", "F", "Z", "X", "C", "V",
    ];
    for (width, height) in [(80u16, 26u16), (120, 40)] {
        let (page, label) = overview_page_layout(width as usize, 4, 16);
        let mut shown = view(vec![vec![PatternCell::default(); page]; 128], 4, 16);
        shown.editing = true;
        // pads = steps on a row with a long name: at 80 columns the name ends with an
        // ellipsis at a word boundary, at 120 columns the whole badge fits
        shown.mode = Some("STEP · pads = steps of".into());
        shown.mode_name = Some("rec-20261031-200404 20 minute take of the hats".into());
        shown.pads_steps = true;
        let buffer = draw(width, height, &idle_pads(), &shown);
        let line = row(&buffer, 0);
        let kept = if width == 80 {
            "STEP · pads = steps of rec-20261031-200404 20…"
        } else {
            "STEP · pads = steps of rec-20261031-200404 20 minute take of the hats"
        };
        assert!(
            line.contains(kept) && line.contains("F5 PATTERN"),
            "{width}x{height}: {line}"
        );
        assert_eq!(line.chars().count(), usize::from(width));
        for (index, key) in keys.iter().enumerate() {
            assert_eq!(
                buffer[(center(label, width as usize, page, index), 2)].symbol(),
                *key,
                "{width}x{height}, pad {key}"
            );
        }
        // a short name stays whole
        shown.mode_name = Some("kick".into());
        let buffer = draw(width, height, &idle_pads(), &shown);
        assert!(
            row(&buffer, 0).contains("STEP · pads = steps of kick"),
            "{width}x{height}"
        );
        // pads = sounds shows the beat numbers again
        shown.mode = Some("STEP · pads = sounds".into());
        shown.mode_name = None;
        shown.pads_steps = false;
        let buffer = draw(width, height, &idle_pads(), &shown);
        assert!(
            row(&buffer, 0).contains("STEP · pads = sounds"),
            "{width}x{height}"
        );
        for (index, mark) in [(0, "1"), (1, "·"), (4, "2"), (5, "·"), (12, "4")] {
            assert_eq!(
                buffer[(center(label, width as usize, page, index), 2)].symbol(),
                mark,
                "{width}x{height}, cell {index}"
            );
        }
    }
}
