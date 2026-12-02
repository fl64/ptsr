//! Word limits of short texts (220): hints, notices, labels and F1 steps.

/// Words of `text` as the limits count them: runs of letters between spaces.
/// Quotes, brackets, numbers with their unit, names with digits, key chords, file names
/// and a path with the cause after it do not count.
pub(crate) fn count(text: &str) -> usize {
    let mut plain = String::new();
    let mut close = None;
    let mut depth = 0;
    for c in text.chars() {
        match (close, c) {
            (Some(')'), '(') => depth += 1,
            (Some(')'), ')') if depth > 0 => depth -= 1,
            (Some(end), c) if c == end => close = None,
            (Some(_), _) => {}
            (None, '"') => close = Some('"'),
            (None, '«') => close = Some('»'),
            (None, '`') => close = Some('`'),
            (None, '(') => close = Some(')'),
            (None, c) => plain.push(c),
        }
    }
    let mut words = 0;
    let mut after_number = false;
    for raw in plain.split_whitespace() {
        if raw.contains('/') && (raw.starts_with('/') || raw.starts_with('~') || raw.contains('.'))
        {
            break;
        }
        let token = raw.trim_matches(|c: char| !c.is_alphanumeric());
        let number = !token.is_empty()
            && token
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '–' | '-'));
        let unit = after_number && token.chars().count() <= 3;
        after_number = number;
        if token.is_empty()
            || number
            || unit
            || token.chars().any(|c| c.is_ascii_digit())
            || raw.contains('+')
            || token.contains('.')
        {
            continue;
        }
        if token.chars().any(char::is_alphabetic) {
            words += 1;
        }
    }
    words
}

/// The first keyboard name in `text`, if any (220).
pub(crate) fn keyboard_name(text: &str) -> Option<String> {
    const KEYS: [&str; 8] = [
        "Ctrl",
        "Alt",
        "Esc",
        "Enter",
        "Tab",
        "Backspace",
        "PgUp",
        "PgDn",
    ];
    if text.contains("Shift+") {
        return Some("Shift+".into());
    }
    text.split(|c: char| !c.is_alphanumeric())
        .find(|word| {
            KEYS.contains(word)
                || word
                    .strip_prefix('F')
                    .and_then(|n| n.parse::<u8>().ok())
                    .is_some_and(|n| (1..=12).contains(&n))
        })
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_numbers_and_causes_do_not_count() {
        assert_eq!(
            count("by hits at -12 dB: 7 slices (were 16) · Ctrl+Z brings them back"),
            7
        );
        assert_eq!(
            count("Project not opened: /tmp/a/project.toml: No such file"),
            3
        );
        assert_eq!(count("slice 3 → A1 · P2 undo"), 2);
        assert_eq!(
            count("Cannot load a.wav: not an audio file (bad (probe): no reader)"),
            6
        );
        assert_eq!(count("«kick» replaced · row-limit refusals"), 3);
        assert_eq!(keyboard_name("P1 cancel · Esc leave"), Some("Esc".into()));
        assert_eq!(keyboard_name("F12 MIDI"), Some("F12".into()));
        assert_eq!(keyboard_name("Fx slot · Alter"), None);
    }
}
