//! Roll state stays visible in the title, pad grid, panel and input help.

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
        let method = snapshot.settings.method.label();
        let limit = if self.performance_fallback() {
            " · KB 1 bar"
        } else {
            ""
        };
        Some((
            format!("ROLL {method}{limit} · {names}"),
            format!("ROLL {method}{limit} {names}"),
        ))
    }

    pub(crate) fn performance_panel_caption(&self) -> String {
        let settings = self.performance_snapshot().settings;
        format!("ROLL {} · PAD BANK: pads", settings.method.label())
    }

    pub(crate) fn performance_help_groups(&self, keymap: &input::Keymap) -> Vec<tui::HelpGroup> {
        if self.input_sources.last_is_smc() {
            return vec![tui::HelpGroup {
                name: "ROLL",
                items: vec![
                    ("pads".into(), "hold to play".into()),
                    ("release".into(), "stop roll".into()),
                    (
                        if self.panel.visible() {
                            "P1"
                        } else {
                            "PAD BANK P1"
                        }
                        .into(),
                        "roll off".into(),
                    ),
                ],
            }];
        }
        let off = [Action::RepeatToggle, Action::Back]
            .iter()
            .flat_map(|&action| self.help_bindings(keymap, action))
            .collect::<Vec<_>>()
            .join("/");
        vec![tui::HelpGroup {
            name: "ROLL",
            items: vec![
                (method_keys(self, keymap), "rate".into()),
                (off, "roll off".into()),
            ],
        }]
    }
}

/// The value keys select the rate in Roll. Name the arrows, as J/L mirror them.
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
