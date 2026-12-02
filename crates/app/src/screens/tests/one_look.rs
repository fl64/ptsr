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
