//! Fixed input routes for the SMC-PAD MIDI editor.

use super::{GestureSlot, Learning, MidiListRow, smc_layout, without_action};
use crate::{Action, App, Ask, Level, MidiRun, Screen, control_name, midi};
use input::midi::{Key, Msg};
use std::time::Instant;

const PROFILE: &str = "SMC-PAD";

pub(crate) struct State {
    pub owner: String,
    screen: Screen,
    pattern: bool,
    slot: GestureSlot,
    held_candidate: Option<Key>,
}

pub(crate) enum Change {
    Forget(Vec<(input::Group, &'static str)>),
    Remove { group: String, key: String },
    Reset,
    Layout(smc_layout::Review),
}

impl App {
    pub(crate) fn open_smc_editor(&mut self, port: String) {
        let state = State {
            owner: port,
            screen: self.screen,
            pattern: self.pattern_view.overview,
            slot: GestureSlot::Tap,
            held_candidate: None,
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
            self.midi_run = None;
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

    pub(crate) fn smc_editor_input(&mut self, port: &str, msg: Msg) {
        let Some(editor) = self
            .help_overlay
            .controller
            .editor
            .as_ref()
            .filter(|e| e.owner == port)
        else {
            return;
        };
        let (slot, held) = (editor.slot, editor.held_candidate);
        let key = midi::recovery_key(msg);
        if matches!(msg, Msg::NoteOff { .. } | Msg::Cc { value: 0, .. }) {
            if held == key
                && let Some(editor) = &mut self.help_overlay.controller.editor
            {
                editor.held_candidate = None;
            }
            return;
        }
        let back = key == Some(Key::Note(36));
        let save = key == Some(Key::Note(39));
        let choose = key == Some(Key::Note(40));
        if self.help_open || self.ask.is_some() {
            if back {
                self.smc_editor_back();
            } else if save && !self.help_open {
                self.confirm_smc_edit();
            }
            return;
        }
        if self.learning.is_some() || self.midi_run.is_some() {
            if self.midi_binding_pending() {
                if held.is_some() {
                    return;
                }
                if back {
                    self.smc_editor_back();
                } else if save {
                    if self.midi_run.is_some() {
                        self.midi_run_confirm();
                    } else {
                        self.learned_save();
                    }
                } else if choose {
                    let learner = self
                        .learning
                        .as_mut()
                        .or_else(|| self.midi_run.as_mut().map(|r| &mut r.learner));
                    if let Some(learner) = learner {
                        let slot = learner.slot;
                        *learner = Learning::new(learner.info);
                        learner.slot = slot;
                    }
                }
                return;
            }
            let is_knob = matches!(
                msg,
                Msg::Cc {
                    ch: 1,
                    cc: 30..=45,
                    value: 63 | 65
                }
            );
            let knobs_ready = self.smc_knobs_ready();
            let already_taken = self
                .midi_run
                .as_ref()
                .is_some_and(|run| run.taken.contains(&msg.key()));
            let learner = self
                .learning
                .as_mut()
                .or_else(|| self.midi_run.as_mut().map(|r| &mut r.learner));
            if let Some(learner) = learner {
                if learner.info.knob && back {
                    self.smc_editor_back();
                } else if !already_taken
                    && (if learner.info.knob {
                        is_knob && knobs_ready
                    } else {
                        key.is_some()
                    })
                {
                    learner.hold(PROFILE.into(), msg.key());
                    if let Some(editor) = &mut self.help_overlay.controller.editor {
                        editor.held_candidate = key;
                    }
                }
            }
            return;
        }
        match key {
            Some(Key::Note(36)) => self.smc_editor_back(),
            Some(Key::Cc(25 | 26)) => {
                let step = if key == Some(Key::Cc(25)) { -1 } else { 1 };
                self.run(Action::SettingsRow(step));
            }
            Some(Key::Note(40)) => self.smc_editor_choose(port, slot),
            Some(Key::Note(41)) => self.smc_editor_forget(),
            Some(Key::Note(42)) => {
                if let Some(editor) = &mut self.help_overlay.controller.editor {
                    editor.slot = if slot == GestureSlot::Tap {
                        GestureSlot::Hold
                    } else {
                        GestureSlot::Tap
                    };
                }
            }
            _ => {}
        }
    }

    fn smc_editor_choose(&mut self, port: &str, slot: GestureSlot) {
        match self.midi_list().get(self.midi_row) {
            Some(MidiListRow::Group { group }) => self.midi_fold(!self.midi_open.contains(group)),
            Some(MidiListRow::SmcLayoutList(_)) => {
                self.help_overlay.controller.smc_layout_open ^= true
            }
            Some(MidiListRow::Action { info }) => {
                let mut learner = Learning::new(info);
                if !info.knob
                    && Action::parse(info.name)
                        .is_some_and(|a| !matches!(a, Action::PadPress { .. }))
                {
                    learner.slot = slot;
                }
                self.learning = Some(learner);
            }
            Some(MidiListRow::Set { infos, .. }) => {
                let at = infos
                    .iter()
                    .position(|i| {
                        !super::group_bindings(&self.learned, PROFILE, i.group)
                            .values()
                            .any(|binding| binding.primary() == i.name)
                    })
                    .unwrap_or(0);
                self.midi_run = Some(MidiRun {
                    infos,
                    at,
                    taken: Default::default(),
                    learner: Learning::new(&infos[at]),
                });
            }
            Some(MidiListRow::Reset { name, .. }) if name == PROFILE => {
                self.ask = Some(Ask::SmcEdit(
                    Change::Reset,
                    vec![
                        format!("Reset the shared SMC-PAD map from {port}?"),
                        "This cannot be undone.".into(),
                        "P4 reset · P1 keep".into(),
                    ],
                ));
            }
            Some(MidiListRow::SmcLayoutApply) => self.ask_smc_editor_layout(None),
            Some(MidiListRow::SmcLayoutSlot(slot)) => self.ask_smc_editor_layout(Some(slot)),
            _ => {}
        }
    }

    fn smc_editor_forget(&mut self) {
        let (change, label) = match self.midi_list().get(self.midi_row) {
            Some(MidiListRow::Action { info }) => (
                Change::Forget(vec![(info.group, info.name)]),
                info.label.to_string(),
            ),
            Some(MidiListRow::Set { name, infos }) => (
                Change::Forget(infos.iter().map(|i| (i.group, i.name)).collect()),
                name.to_string(),
            ),
            Some(MidiListRow::Disabled {
                profile,
                group,
                key,
            }) if profile == PROFILE => (
                Change::Remove {
                    group: group.clone(),
                    key: key.clone(),
                },
                key.clone(),
            ),
            _ => return,
        };
        self.ask = Some(Ask::SmcEdit(
            change,
            vec![
                format!("Forget {label} in the shared SMC-PAD map?"),
                "This cannot be undone.".into(),
                "P4 forget · P1 keep".into(),
            ],
        ));
    }

    fn ask_smc_editor_layout(&mut self, slot: Option<&smc_layout::Slot>) {
        if let Some(review) = self.smc_layout_review(slot) {
            let mut lines = review.lines.clone();
            if let Some(answer) = lines.last_mut() {
                *answer = "P4 apply · P1 keep".into();
            }
            self.ask = Some(Ask::SmcEdit(Change::Layout(review), lines));
        }
    }

    pub(crate) fn confirm_smc_edit(&mut self) {
        if !matches!(self.ask, Some(Ask::SmcEdit(..))) {
            return;
        }
        let Some(question @ Ask::SmcEdit(..)) = self.ask.take() else {
            return;
        };
        let Ask::SmcEdit(change, _) = &question else {
            unreachable!()
        };
        let port = self
            .help_overlay
            .controller
            .editor
            .as_ref()
            .map(|e| e.owner.clone())
            .unwrap_or_default();
        let saved = match change {
            Change::Reset => self.reset_midi_profile(&port, PROFILE),
            Change::Layout(review) => self.apply_smc_layout(review),
            Change::Forget(_) | Change::Remove { .. } => {
                let mut map = self.learned.clone();
                if let Some(groups) = map.get_mut(PROFILE) {
                    match change {
                        Change::Forget(actions) => {
                            for (group, action) in actions {
                                if let Some(bindings) = groups.get_mut(group.key()) {
                                    bindings.retain(|_, binding| without_action(binding, action));
                                }
                            }
                        }
                        Change::Remove { group, key } => {
                            if let Some(bindings) = groups.get_mut(group) {
                                bindings.remove(key);
                            }
                        }
                        _ => unreachable!(),
                    }
                }
                let result = self.store_midi_edit(map, None);
                let saved = self.midi_edit_saved(result);
                if saved {
                    self.post_notice(
                        Level::Done,
                        ("SMC-PAD assignment forgotten.".into(), Instant::now()),
                    );
                }
                saved
            }
        };
        if !saved {
            self.ask = Some(question);
        } else {
            self.midi_row = self.midi_row.min(self.midi_list().len().saturating_sub(1));
        }
    }

    pub(crate) fn smc_editor_line(&self) -> Option<String> {
        let editor = self.help_overlay.controller.editor.as_ref()?;
        let learner = self
            .learning
            .as_ref()
            .or_else(|| self.midi_run.as_ref().map(|r| &r.learner));
        if let Some(learner) = learner {
            let label = learner.info.label;
            return Some(match &learner.pending {
                Some((profile, key)) => {
                    let control = crate::controller_map::smc_printed(
                        profile,
                        &control_name(&self.live_profiles(), profile, *key),
                    );
                    let replaces = self
                        .taken_in_slot(
                            profile,
                            learner.info.group,
                            *key,
                            learner.info.name,
                            learner.slot,
                        )
                        .map_or_else(String::new, |(_, old)| format!(" over {old}"));
                    if editor.held_candidate.is_some() {
                        format!(
                            " Release {control} · {label}{replaces} · then P4 save or P1 cancel"
                        )
                    } else {
                        format!(" P4 save · P1 cancel · P5 retry · {control} → {label}{replaces}")
                    }
                }
                None if learner.info.knob && !self.smc_knobs_ready() => {
                    " Knob setup is not ready · P1 cancel".into()
                }
                None if learner.info.knob => format!(" Learn {label} · turn a knob · P1 cancel"),
                None => format!(" Learn {label} · hit a control · P1 twice cancels"),
            });
        }
        Some(match self.midi_list().get(self.midi_row) {
            Some(MidiListRow::Action { info }) if !info.knob => format!(
                " MIDI editor · LEFT RIGHT rows · P5 learn · P6 forget · P7 {} · P1 back",
                editor.slot.name()
            ),
            Some(MidiListRow::Action { .. } | MidiListRow::Set { .. }) => {
                " MIDI editor · LEFT RIGHT rows · P5 learn · P6 forget · P1 back".into()
            }
            Some(MidiListRow::Reset { name, .. }) if name == PROFILE => {
                " MIDI editor · LEFT RIGHT rows · P5 reset · P1 back".into()
            }
            Some(MidiListRow::SmcLayoutApply | MidiListRow::SmcLayoutSlot(_)) => {
                " MIDI editor · LEFT RIGHT rows · P5 review · P1 back".into()
            }
            Some(MidiListRow::Disabled { profile, .. }) if profile == PROFILE => {
                " MIDI editor · LEFT RIGHT rows · P6 forget · P1 back".into()
            }
            _ => " MIDI editor · LEFT RIGHT rows · P5 groups · P1 back".into(),
        })
    }
}
