//! Resolve the first exit once for both its label and its action.

use crate::{App, Screen};
use input::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

enum Exit {
    Question,
    WorkMode,
    Help,
    Map,
    PadName,
    Project,
    Path,
    Filter,
    ScreenLearn,
    TargetMenu,
    Cancel,
    CloseMode,
    Panel,
}

impl App {
    pub(crate) fn panel_target_return_hint(&self) -> &'static str {
        if self.smc_cell_overrides()[12]
            .as_ref()
            .is_some_and(|binding| binding.action != Some(Action::Back))
        {
            if self.smc_panel_hold_available() {
                "PAD BANK reopen: targets"
            } else {
                "Esc back to targets"
            }
        } else {
            "P1 back to targets"
        }
    }

    fn panel_exit(&self) -> Exit {
        if self.ask.is_some() {
            Exit::Question
        } else if self.help_open {
            Exit::Help
        } else if self.help_overlay.controller.editor.is_some() {
            Exit::Map
        } else if self.pad_naming.is_some() {
            Exit::PadName
        } else if self.project_picker.is_some() {
            Exit::Project
        } else if self.path_picker.is_some() {
            Exit::Path
        } else if self.screen == Screen::Files && self.browser.editing {
            Exit::Filter
        } else if self.screen_learn.is_some() {
            Exit::ScreenLearn
        } else if self.panel.target_menu.is_some() {
            Exit::TargetMenu
        } else if self.plan.is_some()
            || self.browser.in_hand.is_some()
            || self.pad_in_hand.is_some()
            || self.copy_in_hand.is_some()
            || self.midi_run.is_some()
            || self.learning.is_some()
            || self.a1_overview_count_in()
        {
            Exit::Cancel
        } else if self.pattern_panel.is_some() {
            Exit::CloseMode
        } else if self.panel_work_mode().is_some() {
            Exit::WorkMode
        } else if self.edit
            || self.pattern_view.edit
            || self.pattern_panel.is_some()
            || self.pads.marking
            || !self.pads.marked.is_empty()
            || (self.screen == Screen::Files && !self.browser.filter.is_empty())
        {
            Exit::CloseMode
        } else {
            Exit::Panel
        }
    }

    pub(crate) fn panel_exit_label(&self) -> &'static str {
        match self.panel_exit() {
            Exit::Question => "no",
            Exit::WorkMode => self.panel_work_mode().map_or("screens", |mode| mode.exit()),
            Exit::Panel => "screens",
            Exit::Map if self.learning.is_some() || self.midi_run.is_some() => "cancel",
            Exit::Map => "close",
            Exit::Cancel if self.by_hand() => "place off",
            Exit::PadName | Exit::Filter | Exit::Cancel => "cancel",
            Exit::ScreenLearn
                if self
                    .screen_learn
                    .as_ref()
                    .is_some_and(|l| l.pending.is_some() || l.clearing) =>
            {
                "cancel"
            }
            Exit::ScreenLearn
            | Exit::Help
            | Exit::Project
            | Exit::Path
            | Exit::TargetMenu
            | Exit::CloseMode => "close",
        }
    }

    pub(crate) fn panel_back(&mut self) {
        let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        match self.panel_exit() {
            Exit::Question => {
                self.apply(Action::Back);
            }
            Exit::WorkMode => self.finish_panel_work_mode(),
            Exit::Help => self.help_open = false,
            Exit::TargetMenu => {
                self.panel.target_menu = None;
                self.panel.first_actions();
            }
            Exit::Map => self.smc_editor_back(),
            Exit::PadName => {
                self.pad_name_key(&esc);
            }
            Exit::Project => {
                self.project_picker_key(&esc);
            }
            Exit::Filter => {
                self.filter_key(&esc);
            }
            Exit::ScreenLearn => {
                if let Some(learn) = self.screen_learn.as_mut() {
                    if learn.pending.is_some() || learn.clearing {
                        learn.pending = None;
                        learn.clearing = false;
                    } else {
                        self.screen_learn = None;
                    }
                }
            }
            Exit::Path | Exit::Cancel | Exit::CloseMode => {
                self.apply(Action::Back);
            }
            Exit::Panel => self.panel.move_view(i32::MIN),
        }
    }
}
