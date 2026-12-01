//! Repeat state stays visible in the title, pad grid, panel and input help.

use crate::{Action, App, PADS, pad_name};

impl App {
    pub(crate) fn filter_help_groups(
        &self,
        keymap: &input::Keymap,
        groups: Vec<tui::HelpGroup>,
        kitty: bool,
        modifier: Option<input::Modifier>,
    ) -> Vec<tui::HelpGroup> {
        match (&self.project_picker, modifier) {
            _ if self.hide_keyboard_help() => Vec::new(),
            (Some(picker), _) => crate::picker_help(picker.naming.is_some()),
            (None, _) if self.performance_active() => crate::as_combos(groups),
            (None, Some(modifier)) => {
                crate::modifier_groups(keymap, self.screen, modifier, self.ui.hide_pads)
            }
            (None, None) if self.pattern_view.overview => crate::as_combos(groups),
            (None, None) if kitty => crate::without_modifiers(groups),
            (None, None) => crate::as_combos(groups),
        }
    }

    pub(crate) fn performance_badge(&self) -> Option<(String, String)> {
        if !self.performance_active() {
            return None;
        }
        let snapshot = self.performance_snapshot();
        let pads: Vec<_> = (0..PADS).filter(|&pad| snapshot.contains(pad)).collect();
        let mut names = pads
            .iter()
            .take(3)
            .map(|&pad| pad_name(&self.pads, pad))
            .collect::<Vec<_>>()
            .join("/");
        if pads.len() > 3 {
            names.push_str(&format!(" +{}", pads.len() - 3));
        }
        if names.is_empty() {
            names = "hold pads".into();
        }
        let start = snapshot.settings.window.start * 100.0;
        let end = snapshot.settings.window.end * 100.0;
        let method = snapshot.settings.method.label();
        let limit = if self.performance_fallback() {
            " · KB 1 bar"
        } else {
            ""
        };
        let bar = window_bar(
            snapshot.settings.window.start,
            snapshot.settings.window.end,
            10,
        );
        Some((
            format!("REPEAT {method}{limit} · {bar} {start:.2}-{end:.2}% · {names}"),
            format!("RPT {method}{limit} {bar} {names}"),
        ))
    }

    pub(crate) fn performance_panel_caption(&self) -> String {
        let settings = self.performance_snapshot().settings;
        format!(
            "{} {:.2}-{:.2}% · PAD BANK: pads",
            settings.method.label(),
            settings.window.start * 100.0,
            settings.window.end * 100.0
        )
    }

    pub(crate) fn performance_help_groups(&self, keymap: &input::Keymap) -> Vec<tui::HelpGroup> {
        if self.input_sources.last_is_smc() {
            return vec![tui::HelpGroup {
                name: "REPEAT",
                items: vec![
                    ("pads".into(), "hold to play".into()),
                    ("release".into(), "end effect".into()),
                    (
                        if self.panel.visible() {
                            "P1"
                        } else {
                            "PAD BANK P1"
                        }
                        .into(),
                        "repeat off".into(),
                    ),
                ],
            }];
        }
        let keys = |actions: &[Action]| {
            let bindings = actions
                .iter()
                .flat_map(|&action| self.help_bindings(keymap, action))
                .collect::<Vec<_>>();
            if let [left, right] = bindings.as_slice()
                && let Some((prefix, first)) = left.rsplit_once('+')
                && let Some((other, second)) = right.rsplit_once('+')
                && prefix == other
            {
                return format!("{prefix}+{first}/{second}");
            }
            bindings.join("/")
        };
        let start = keys(&[
            Action::RepeatStart {
                up: false,
                fine: false,
            },
            Action::RepeatStart {
                up: true,
                fine: false,
            },
        ]);
        let end = keys(&[
            Action::RepeatEnd {
                up: false,
                fine: false,
            },
            Action::RepeatEnd {
                up: true,
                fine: false,
            },
        ]);
        vec![tui::HelpGroup {
            name: "REPEAT",
            items: vec![
                (format!("{start} {end}"), "start/end".into()),
                (method_keys(self, keymap), "FREE/rate".into()),
                (
                    keys(&[Action::RepeatToggle, Action::Back]),
                    "repeat off".into(),
                ),
            ],
        }]
    }
}

/// The value keys select the method in Repeat. Name the arrows, as J/L mirror them.
fn method_keys(app: &App, keymap: &input::Keymap) -> String {
    let pick = |up: bool, arrow: &str| {
        let bindings = app.help_bindings(keymap, Action::EditValue { up, fine: false });
        bindings
            .iter()
            .find(|b| b.as_str() == arrow)
            .or(bindings.first())
            .cloned()
            .unwrap_or_default()
    };
    format!("{}/{}", pick(false, "←"), pick(true, "→"))
}

/// The window over the full region, in ASCII so the width stays one cell per glyph.
/// A cell that the window touches is marked, so a short window keeps one mark.
pub(crate) fn window_bar(start: f32, end: f32, cells: usize) -> String {
    let marks: String = (0..cells)
        .map(|i| {
            let (from, to) = (i as f32 / cells as f32, (i + 1) as f32 / cells as f32);
            if start < to && end > from { '=' } else { '-' }
        })
        .collect();
    format!("[{marks}]")
}

#[cfg(test)]
mod tests {
    use super::window_bar;

    /// Scenario "Set the window before a hold": the bar shows the window.
    #[test]
    fn window_bar_marks_the_window_and_keeps_a_short_one_visible() {
        assert_eq!(window_bar(0.0, 1.0, 10), "[==========]");
        assert_eq!(window_bar(0.25, 0.75, 10), "[--======--]");
        assert_eq!(window_bar(0.5, 0.5001, 10), "[-----=----]");
        assert_eq!(window_bar(0.9999, 1.0, 10), "[---------=]");
    }
}
