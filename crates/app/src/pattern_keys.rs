//! The Pattern screen keys of change 176: the pads mode, pads = steps, and the notices
//! for keys that keep their old action for one release.

use super::{
    Action, App, Command, Instant, Keymap, Level, PADS_PER_BANK, Screen, event,
    pattern_view::{Event, Model, SelectedEvent},
};
use std::time::Duration;

// Temporary migration hints: remove after version 0.2.
const MOVED_KEYS: &[(Option<Screen>, &str, &str)] = &[
    (Some(Screen::Chop), "Ctrl+N", "normalize moved to Ctrl+G"),
    (Some(Screen::Chop), "Ctrl+Y", "chop by hits moved to H"),
    (Some(Screen::Pads), "J", "previous bank moved to U"),
    (Some(Screen::Pads), "L", "next bank moved to O"),
];

impl App {
    pub(super) fn key_notice_blocked(&self) -> bool {
        self.pad_naming.is_some()
            || self.project_picker.is_some()
            || self.path_picker.is_some()
            || self.ask.is_some()
            || self.screen_learn.is_some()
            || self.learning.is_some()
            || self.help_open
            || (self.screen == Screen::Files && self.browser.editing)
    }

    pub(super) fn moved_key_notice(&mut self, keymap: &Keymap, k: &event::KeyEvent) -> bool {
        if k.kind != event::KeyEventKind::Press || self.key_notice_blocked() {
            return false;
        }
        let key = input::key_name(k);
        if keymap
            .resolve_in(self.screen, self.edit_keys(), k)
            .is_some()
            || keymap
                .binding_for(self.screen, self.edit_keys(), &key)
                .is_some()
        {
            return false;
        }
        let row = MOVED_KEYS.iter().find(|(screen, old, _)| {
            screen.is_none_or(|screen| screen == self.screen) && *old == key
        });
        if let Some((_, _, message)) = row {
            self.post_notice(Level::Warn, ((*message).into(), Instant::now()));
            return true;
        }
        false
    }

    /// Step Edit is open on the Pattern screen.
    pub(super) fn pattern_step_edit(&self) -> bool {
        self.screen == Screen::Pads && self.pattern_view.overview && self.pattern_view.edit
    }

    /// `pattern.pads_mode`: Step Edit changes between pads = steps and pads = sounds.
    /// The switch changes no hit, no Undo step and no dirty mark. Returns `false` when
    /// Step Edit is closed.
    pub(super) fn switch_pattern_pads_mode(&mut self) -> bool {
        if !self.pattern_step_edit() {
            if self.screen != Screen::Pads {
                let text = "pads = steps / pads = sounds: open Step Edit on the Pattern screen (F5, then Enter).";
                self.post_notice(Level::Info, (text.into(), Instant::now()));
            }
            return false;
        }
        if self.transport_input_blocked() || self.help_open {
            return true;
        }
        self.pattern_view.pads_steps = !self.pattern_view.pads_steps;
        true
    }

    /// Tab and Shift+Tab select a group. In Step Edit the group is the pads mode, so a
    /// Tab key that resolves to a page action switches the mode: with two modes, the
    /// previous group is the same switch.
    pub(super) fn pattern_tab_key(&self, k: &event::KeyEvent, action: Action) -> Action {
        if self.pattern_step_edit()
            && matches!(k.code, event::KeyCode::Tab | event::KeyCode::BackTab)
            && matches!(action, Action::PageNext | Action::PagePrev)
        {
            return Action::PatternPadsMode;
        }
        action
    }

    /// pads = steps: the pressed pad is the step `local` of the visible page, on the
    /// selected row. A pad without a step on this page makes no sound and no edit.
    pub(super) fn pads_step_hit(&mut self, local: usize, velocity: f32) {
        let row = self.pads.selected_abs();
        let Ok(model) = self.step_model() else {
            return;
        };
        let Some(cell) = self.pattern_step_cell(&model, local) else {
            return;
        };
        let events = model.events_in_cell(row, cell);
        match self.step_hit_target(row, &events) {
            StepHit::Add => self.step_add(row, cell, velocity, &model),
            StepHit::Remove(event) => self.step_remove(row, cell, event),
            StepHit::Choose => {}
        }
    }

    /// The cell of pad `local` in pads = steps: the pads are the first 16 cells of the
    /// page that shows the time cursor.
    fn pattern_step_cell(&self, model: &Model, local: usize) -> Option<usize> {
        let total = usize::from(model.bars) * model.division.cells_per_bar() as usize;
        let page = tui::pattern_overview_page_cells(
            usize::from(self.help_overlay.size.0),
            (960 / model.division.spacing()) as usize,
            total,
        );
        let cursor = self.pattern_view.cursor_cell.min(total.saturating_sub(1));
        let cell = (cursor / page) * page + local;
        (local < page && cell < total).then_some(cell)
    }

    /// A new step sounds its row's pad once at the step velocity: a OneShot as it is,
    /// a Gate for the length of one cell.
    fn play_step(&mut self, row: usize, velocity: f32) {
        // a pad the owner holds ends with the release of the owner
        let held = self.pads.held[row] || self.audio_held[row].is_some();
        if self.try_send(Command::PadPress { pad: row, velocity }) && !held {
            let cells = f64::from(self.pattern_view.division.spacing());
            let cell = Duration::from_secs_f64(cells * 60.0 / (960.0 * self.transport.bpm));
            let gate = if self.pads.gate[row] {
                cell
            } else {
                Duration::ZERO
            };
            self.pattern_view.audition = Some((row, Instant::now() + gate));
            self.release_step_play(Instant::now());
        }
        self.meters.hit(Instant::now());
        self.pads.hit(row);
    }

    /// Ends the pad sound of a new step when its cell is over.
    pub(super) fn release_step_play(&mut self, now: Instant) {
        if let Some((row, until)) = self.pattern_view.audition
            && now >= until
        {
            self.pattern_view.audition = None;
            self.send(Command::PadRelease { pad: row });
        }
    }
}

/// What a pad press does in its cell: a new hit, the removal of one hit, or only the
/// choice of one of several hits.
pub(super) enum StepHit {
    Add,
    Remove(Event),
    Choose,
}

impl App {
    /// A cell with several hits needs a chosen hit before a press removes it. A choice
    /// that no longer exists names the first hit of the cell again.
    pub(super) fn step_hit_target(&mut self, abs: usize, events: &[Event]) -> StepHit {
        let pattern = self.pads.pattern.clone();
        let stale = self
            .pattern_view
            .selected_event
            .as_ref()
            .is_some_and(|choice| {
                choice.event.played.pad() == abs
                    && (pattern.as_ref() != Some(&choice.pattern)
                        || !events.contains(&choice.event))
            });
        if stale {
            self.pattern_view.selected_event = pattern.and_then(|pattern| {
                events
                    .first()
                    .copied()
                    .map(|event| SelectedEvent { event, pattern })
            });
            return StepHit::Choose;
        }
        let selected = self
            .pattern_view
            .selected_event
            .as_ref()
            .and_then(|choice| {
                (Some(&choice.pattern) == pattern.as_ref())
                    .then(|| events.iter().find(|event| **event == choice.event).copied())
                    .flatten()
            });
        match events {
            [] => StepHit::Add,
            [event] => StepHit::Remove(*event),
            _ => match selected {
                Some(event) => StepHit::Remove(event),
                None => {
                    self.pattern_view.selected_event = pattern.map(|pattern| SelectedEvent {
                        event: events[0],
                        pattern,
                    });
                    StepHit::Choose
                }
            },
        }
    }

    /// One new hit at the first tick of `cell` with the received velocity.
    pub(super) fn step_add(&mut self, abs: usize, cell: usize, velocity: f32, model: &Model) {
        self.pattern_view.selected_event = None;
        let Some(expected) = self.pads.pattern.clone() else {
            return;
        };
        let spacing = model.division.spacing();
        let velocity = (velocity * 127.0).round().clamp(1.0, 127.0) as u8;
        let gate_ticks = if self.pads.gate[abs] { spacing } else { 0 };
        let result =
            self.add_step_event(abs, cell as u32 * spacing, velocity, gate_ticks, &expected);
        if result == Ok(true) && self.pattern_view.pads_steps {
            self.play_step(abs, f32::from(velocity) / 127.0);
        }
        self.step_result(abs, cell, result, "added one hit", "select the cell again.");
    }

    /// One hit of the cell goes, without sound.
    pub(super) fn step_remove(&mut self, abs: usize, cell: usize, event: Event) {
        let Some(expected) = self.pads.pattern.clone() else {
            return;
        };
        self.pattern_view.selected_event = None;
        let result = self.remove_step_event(event, &expected);
        self.step_result(
            abs,
            cell,
            result,
            "removed one hit",
            "select the hit again.",
        );
    }

    /// The result names the pad, the global step and what happened.
    fn step_result(
        &mut self,
        abs: usize,
        cell: usize,
        result: Result<bool, String>,
        done: &str,
        stale: &str,
    ) {
        let now = Instant::now;
        match result {
            Ok(true) => {
                let step = cell + 1;
                let bank = abs / PADS_PER_BANK + 1;
                let pad = super::pad_label(&self.pads, abs);
                let undo = if done == "added one hit" {
                    "Undo removes it."
                } else {
                    "Undo restores it."
                };
                self.post_notice(
                    Level::Done,
                    (
                        format!("A1 step {step}: {done} · bank {bank} {pad}. {undo}"),
                        now(),
                    ),
                );
            }
            Ok(false) => {
                self.post_notice(Level::Info, (format!("A1 changed: {stale}"), now()));
            }
            Err(error) => self.post_notice(Level::Error, (error, now())),
        }
    }
}
