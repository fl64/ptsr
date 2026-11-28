//! Fixed SMC-PAD navigation when the saved map cannot reach Settings.

use super::MidiListRow;
use crate::{Action, App, Screen, midi::RecoveryPress};

pub(crate) struct State {
    pub owner: String,
    screen: Screen,
    pattern: bool,
}

impl App {
    pub(crate) fn open_smc_editor(&mut self, port: String) {
        let state = State {
            owner: port,
            screen: self.screen,
            pattern: self.pattern_view.overview,
        };
        let group = if state.pattern {
            input::Group::Pattern
        } else {
            state.screen.group()
        };
        self.ask = None;
        self.panel.hide();
        self.goto(Screen::Settings);
        self.settings_tab = 2;
        self.help_overlay.controller.editor = Some(state);
        self.midi_row = self
            .midi_list()
            .iter()
            .position(|row| matches!(row, MidiListRow::Group { group: found } if *found == group))
            .unwrap_or_default();
    }

    pub(crate) fn close_smc_editor(&mut self) {
        if let Some(state) = self.help_overlay.controller.editor.take() {
            self.ask = None;
            self.help_open = false;
            self.learning = None;
            self.panel.hide();
            self.goto(state.screen);
            self.pattern_view.overview = state.pattern;
        }
    }

    pub(crate) fn smc_editor_back(&mut self) {
        if self.help_open {
            self.help_open = false;
        } else if self.ask.is_some() {
            self.run(Action::Back);
        } else if self.learning.is_some() || self.midi_run.is_some() {
            self.learning = None;
            self.midi_run = None;
        } else {
            self.close_smc_editor();
        }
    }

    pub(crate) fn smc_editor_press(&mut self, port: &str, press: RecoveryPress) {
        let owned = self
            .help_overlay
            .controller
            .editor
            .as_ref()
            .is_some_and(|editor| editor.owner == port);
        if !owned {
            return;
        }
        if matches!(press, RecoveryPress::Back) {
            self.smc_editor_back();
            return;
        }
        if self.ask.is_some()
            || self.help_open
            || self.learning.is_some()
            || self.midi_run.is_some()
        {
            return;
        }
        match press {
            RecoveryPress::Rows(step) => {
                self.run(Action::SettingsRow(step));
            }
            RecoveryPress::Choose => match self.midi_list().get(self.midi_row) {
                Some(MidiListRow::Group { group }) => {
                    self.midi_fold(!self.midi_open.contains(group));
                }
                Some(MidiListRow::SmcLayoutList(_)) => {
                    self.help_overlay.controller.smc_layout_open ^= true;
                }
                _ => {}
            },
            _ => {}
        }
    }
}
