//! One look for all screens (224): the title row, the item in hand, the selection mark,
//! the edit frame titles, the key spelling and the panel line.

use super::*;

fn rows_of(screen: Screen, mode: Mode, size: (u16, u16)) -> Vec<String> {
    let now = Instant::now();
    let case = Case { screen, mode, size };
    drawn_rows(case, fixture(case, now), now)
}

/// The screens of the one-look rules, with the mode that shows each.
const SCREENS: [(Screen, Mode); 6] = [
    (Screen::Pads, Mode::Normal),
    (Screen::Chop, Mode::Normal),
    (Screen::Files, Mode::Normal),
    (Screen::Fx, Mode::Normal),
    (Screen::Settings, Mode::Normal),
    (Screen::Pads, Mode::PatternOverviewStraight),
];

/// Scenario "The transport stands in one column".
#[test]
fn the_transport_stands_in_one_column() {
    let columns: Vec<_> = SCREENS
        .iter()
        .map(|&(screen, mode)| {
            let rows = rows_of(screen, mode, (80, 26));
            let column = rows[1].chars().position(|c| c == '■');
            (screen.key(), column, rows[1].clone())
        })
        .collect();
    for (key, column, row) in &columns {
        assert_eq!(*column, Some(26), "{key}: {row}");
    }
}

/// Scenario "PATTERN uses the common title".
#[test]
fn pattern_uses_the_common_title() {
    let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
    for size in SIZES {
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::PatternStepCursor,
            size,
        };
        let now = Instant::now();
        let (_, buffer) = render_app(case, &keymap, fixture(case, now), now);
        let row = &buffer.content()[usize::from(size.0)..2 * usize::from(size.0)];
        let text: String = row.iter().map(|cell| cell.symbol()).collect();
        assert!(text.starts_with(" F5 PATTERN   "), "{text}");
        assert!(
            row[..14]
                .iter()
                .all(|cell| cell.bg == ratatui::style::Color::Rgb(0xC9, 0xD1, 0xD9)),
            "{text}"
        );
        assert!(!text.contains('['), "{text}");
        assert!(text.contains("STEP"), "{text}");
    }
}

/// Scenario "An item in hand shows its hint on every screen".
#[test]
fn an_item_in_hand_shows_its_hint_on_every_screen() {
    for size in SIZES {
        for mode in [Mode::Copy, Mode::Swap, Mode::File] {
            for screen in [
                Screen::Pads,
                Screen::Files,
                Screen::Chop,
                Screen::Fx,
                Screen::Settings,
            ] {
                if !mode.applies(screen) {
                    continue;
                }
                let text = rows_of(screen, mode, size).join("\n");
                assert!(
                    text.contains("IN HAND") && text.contains("put back"),
                    "{} {mode:?} {size:?}:\n{text}",
                    screen.key()
                );
            }
        }
    }
}

/// Scenario "A selected row starts with the mark".
#[test]
fn a_selected_row_starts_with_the_mark() {
    use ratatui::style::{Color, Modifier};
    let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
    let cyan = Color::Rgb(0x33, 0xE1, 0xFF);
    for size in SIZES {
        for (screen, mode) in [
            (Screen::Files, Mode::Normal),
            (Screen::Settings, Mode::Normal),
            (Screen::Settings, Mode::PathsTab),
            (Screen::Settings, Mode::FolderPicker),
            (Screen::Chop, Mode::Bounds),
            (Screen::Fx, Mode::Normal),
            (Screen::Pads, Mode::Tone),
            (Screen::Files, Mode::Picker),
        ] {
            let case = Case { screen, mode, size };
            let now = Instant::now();
            let (_, buffer) = render_app(case, &keymap, fixture(case, now), now);
            let marks: Vec<_> = buffer
                .content()
                .chunks(usize::from(size.0))
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .filter(|(_, cell)| cell.symbol() == "▸")
                        .map(move |(x, cell)| {
                            (
                                x,
                                y,
                                *cell.style().fg.get_or_insert(Color::Reset),
                                cell.modifier,
                            )
                        })
                })
                .collect();
            // a folded block title also ends with `▸`; it is muted, not the selection
            assert!(
                marks
                    .iter()
                    .any(|(_, _, fg, modifier)| *fg == cyan && modifier.contains(Modifier::BOLD)),
                "{} has no selected row mark: {marks:?}",
                case.name()
            );
        }
    }
}

/// Scenario "Edit frames name EDIT and their pages".
#[test]
fn edit_frames_name_edit_and_their_pages() {
    let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
    let magenta = ratatui::style::Color::Rgb(0xFF, 0x5F, 0xAE);
    for (screen, mode) in [
        (Screen::Pads, Mode::Tone),
        (Screen::Chop, Mode::Bounds),
        (Screen::Fx, Mode::Normal),
        (Screen::Settings, Mode::Normal),
    ] {
        let case = Case {
            screen,
            mode,
            size: (120, 40),
        };
        let now = Instant::now();
        let (_, buffer) = render_app(case, &keymap, fixture(case, now), now);
        let rows: Vec<&[ratatui::buffer::Cell]> = buffer.content().chunks(120).collect();
        let found = rows.iter().any(|row| {
            let text: String = row.iter().map(|c| c.symbol()).collect();
            // the pad panel at 120x40 is one cell short of "EDIT ·" with its six pages
            // and drops it by the narrow-frame rule: it keeps the pages (reported in 224)
            let named =
                text.contains("EDIT ·") || (screen == Screen::Pads && text.contains("TONE ENV"));
            named && row.iter().any(|c| c.bg == magenta)
        });
        assert!(
            found,
            "{} has no EDIT frame title with a lit page",
            case.name()
        );
        if screen == Screen::Pads {
            let title: String = rows[1].iter().map(|c| c.symbol()).collect();
            assert!(
                title.contains("EDIT"),
                "the screen title shows EDIT: {title}"
            );
        }
    }
}

/// Scenario "The panel line names the panel page and the knob page".
#[test]
fn the_panel_line_names_the_panel_page_and_the_knob_page() {
    for size in SIZES {
        let now = Instant::now();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::PanelEdit,
            size,
        };
        let mut app = fixture(case, now);
        app.pads.param = pads::Param::Source;
        let text = drawn_rows(case, app, now).join("\n");
        for part in ["PANEL", "Screens · Pad · [Edit]", "knobs SOURCE"] {
            assert!(text.contains(part), "{size:?} lacks {part}:\n{text}");
        }
    }
}

/// A control name as hints write it: a key, a modifier chord, a device pad, button or knob.
fn is_control(token: &str) -> bool {
    let named = [
        "Esc", "Enter", "Tab", "Space", "Bksp", "Shift", "Del", "PgUp", "PgDn", "LEFT", "RIGHT",
        "PLAY", "STOP", "RECORD",
    ];
    let numbered = |prefix: &str, max: u32| {
        token
            .strip_prefix(prefix)
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| (1..=max).contains(&n))
    };
    named.contains(&token)
        || numbered("F", 12)
        || numbered("P", 16)
        || numbered("E", 8)
        || token.starts_with("Ctrl+")
        || token.starts_with("Alt+")
        || (token.chars().count() == 1 && token.chars().all(|c| c.is_ascii_uppercase()))
        || (!token.is_empty() && token.chars().all(|c| "↑↓←→".contains(c)))
}

/// The spelling faults of one row: `A/B` control pairs and `KEY:` before the words.
fn spelling_faults(row: &str) -> Vec<String> {
    // a question answer row keeps `Enter: replace · Esc: keep` (VISUAL.md 2.8)
    if (row.contains("Enter: ") && row.contains("Esc: ")) || row.contains("SMC P1: ") {
        return Vec::new();
    }
    let mut faults = Vec::new();
    for token in row.split(|c: char| c.is_whitespace() || c == '│' || c == '·') {
        let token = token.trim_matches(|c: char| "()[],.".contains(c));
        let parts: Vec<_> = token.split('/').collect();
        if parts.len() > 1 && parts.iter().all(|part| is_control(part)) {
            faults.push(token.to_string());
        }
        if let Some(stem) = token.strip_suffix(':')
            && is_control(stem)
        {
            faults.push(token.to_string());
        }
    }
    faults
}

/// Scenario "Keys are spelled one way": every screen and mode of the catalogue.
#[test]
fn keys_are_spelled_one_way() {
    assert_eq!(spelling_faults("I/K select · Esc: back"), ["I/K", "Esc:"]);
    assert!(spelling_faults("KB Enter: replace · Esc: keep").is_empty());
    assert!(spelling_faults("SMC P1: Back · P4: Retry Save").is_empty());
    assert!(spelling_faults("bar 1/4 · 128 / 48 kHz · /home/a/B").is_empty());
    let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
    let mut faults = Vec::new();
    for case in matrix() {
        let now = Instant::now();
        let (_, buffer) = render_at(case, &keymap, now);
        let area = buffer.area;
        for y in 0..area.height {
            let row: String = (0..area.width).map(|x| buffer[(x, y)].symbol()).collect();
            for fault in spelling_faults(&row) {
                faults.push(format!("{}: {fault} in «{}»", case.name(), row.trim()));
            }
        }
    }
    faults.dedup();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
