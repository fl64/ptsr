use crate::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkMode {
    Mark,
    Place,
    Erase,
    Repeat,
}

impl WorkMode {
    pub(crate) fn exit(self) -> &'static str {
        match self {
            Self::Mark => "mark off",
            Self::Place => "place off",
            Self::Erase => "erase off",
            Self::Repeat => "repeat off",
        }
    }

    pub(crate) fn action(self) -> Action {
        match self {
            Self::Mark => Action::PadMarkToggle,
            Self::Place => Action::PatternStepEdit,
            Self::Erase => Action::PatternErase,
            Self::Repeat => Action::RepeatToggle,
        }
    }
}

impl App {
    pub(crate) fn panel_work_mode(&self) -> Option<WorkMode> {
        if self.screen != Screen::Pads {
            None
        } else if self.performance_active() {
            Some(WorkMode::Repeat)
        } else if self.pattern_view.overview && self.pattern_view.edit {
            Some(WorkMode::Place)
        } else if self.pattern_view.overview && (self.erase_pads || self.pattern_erasing()) {
            Some(WorkMode::Erase)
        } else if !self.pattern_view.overview && (self.pads.marking || !self.pads.marked.is_empty())
        {
            Some(WorkMode::Mark)
        } else {
            None
        }
    }

    pub(crate) fn panel_mode_allows(&self, action: Action) -> bool {
        let Some(mode) = self.panel_work_mode() else {
            return true;
        };
        if action == mode.action() || matches!(action, Action::Undo | Action::Redo | Action::Back) {
            return true;
        }
        match mode {
            WorkMode::Mark => {
                action == Action::PadMarkBank
                    || (!self.pads.marked.is_empty()
                        && matches!(
                            action,
                            Action::PadModeNext
                                | Action::PadPitchGateToggle
                                | Action::PadClear
                                | Action::PadPage(_)
                                | Action::ChopNormalize
                        ))
            }
            WorkMode::Place => matches!(
                action,
                Action::PatternPadsMode
                    | Action::ParamNext
                    | Action::MetronomeToggle
                    | Action::PatternOverviewEmptyToggle
            ),
            WorkMode::Erase => matches!(
                action,
                Action::MetronomeToggle | Action::PatternOverviewEmptyToggle
            ),
            WorkMode::Repeat => matches!(
                action,
                Action::RecordOutputToggle
                    | Action::MetronomeToggle
                    | Action::PatternOverviewEmptyToggle
            ),
        }
    }

    pub(crate) fn finish_panel_work_mode(&mut self) {
        let Some(mode) = self.panel_work_mode() else {
            return;
        };
        match mode {
            WorkMode::Mark => {
                self.pads.drop_marks();
            }
            WorkMode::Place => self.leave_step_edit(),
            WorkMode::Erase => self.toggle_pattern_erase(),
            WorkMode::Repeat => {
                self.end_performance();
                return;
            }
        }
        self.post_notice(
            Level::Info,
            (
                format!("{} · the changes stay", mode.exit()),
                Instant::now(),
            ),
        );
    }

    pub(crate) fn panel_pad_rows(&self, work_mode: bool) -> tui::pads::PadRows {
        let feedback = self.pad_feedback();
        let steps = (self.pattern_view.edit && self.pattern_view.pads_steps)
            .then(|| self.step_model().ok())
            .flatten();
        let first = self.pattern_view.cursor_cell / PADS_PER_BANK * PADS_PER_BANK;
        tui::pads::PadRows {
            bank: self.pads.bank,
            work_mode,
            caption: if self.performance_active() {
                self.performance_panel_caption()
            } else if self.screen == Screen::Pads && !self.pattern_view.overview {
                format!("PAD BANK: pads · {}", self.pads.page().0)
            } else {
                "PAD BANK: pads".into()
            },
            cells: std::array::from_fn(|index| {
                let abs = self.pads.bank * PADS_PER_BANK + index;
                if let Some(model) = &steps {
                    let cell = first + index;
                    let hits = model.events_in_cell(self.pads.selected_abs(), cell).len();
                    return tui::pads::PadCell {
                        name: format!("step {} {}", cell + 1, if hits == 0 { "·" } else { "●" }),
                        marked: hits > 0,
                        selected: cell == self.pattern_view.cursor_cell,
                        corner: None,
                    };
                }
                tui::pads::PadCell {
                    name: if self.pads.file[abs].is_some() {
                        pad_name(&self.pads, abs)
                    } else {
                        "—".into()
                    },
                    marked: self.pads.marked.contains(&abs)
                        || (self.performance_active() && self.performance_snapshot().contains(abs)),
                    selected: index == self.pads.selected,
                    corner: feedback.corners[index].or_else(|| {
                        (!work_mode && self.plan.is_some()).then_some(
                            if self.pads.file[abs].is_some() {
                                tui::PadCorner::Replace
                            } else {
                                tui::PadCorner::Available
                            },
                        )
                    }),
                }
            }),
        }
    }
}
