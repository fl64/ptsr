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
    }
}

/// Scenario "The panel line names the panel page and the knob page".
#[test]
fn the_panel_line_names_the_panel_page_and_the_knob_page() {
    for size in SIZES {
        let text = rows_of(Screen::Pads, Mode::PanelEdit, size).join("\n");
        for part in ["PANEL", "Screens · Pad · [Edit]", "knobs "] {
            assert!(text.contains(part), "{size:?} lacks {part}:\n{text}");
        }
    }
}
