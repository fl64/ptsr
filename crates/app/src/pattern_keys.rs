//! The Pattern screen keys of change 176: pads = steps, the right-hand keys, and the
//! notices for keys that keep their old action for one release.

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

// The pattern keys that keep their action for one release, and the key that replaces
// each on the Pattern screen. Remove them with their bindings after that release.
const OLD_PATTERN_KEYS: [(&str, &str); 6] = [
    ("Alt+E", "erase hits moved to Bksp with a pad"),
    ("Alt+N", "setup moved to N"),
    ("Alt+↑", "finer view moved to Y"),
    ("Alt+↓", "coarser view moved to H"),
    ("Alt+Z", "pattern undo moved to Ctrl+Z"),
    ("F7", "step edit moved to Enter"),
];

/// How long a pressed Backspace counts as held: a terminal can lose the release.
const BACKSPACE_HOLD: Duration = Duration::from_secs(30);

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

    /// An old pattern key keeps its action for one release. After the action, the notice
    /// row names the new key. The file of the owner can still bind the old key: then no
    /// notice replaces what the action says.
    pub(super) fn old_pattern_key_notice(&mut self, keymap: &Keymap, k: &event::KeyEvent) {
        if k.kind != event::KeyEventKind::Press
            || !self.pattern_view.overview
            || self.screen != Screen::Pads
            || self.key_notice_blocked()
        {
            return;
        }
        let key = input::key_name(k);
        let Some((_, message)) = OLD_PATTERN_KEYS.iter().find(|(old, _)| *old == key) else {
            return;
        };
        if keymap.owner_binds(self.screen, self.edit_keys(), &key) {
            return;
        }
        self.post_notice(Level::Info, ((*message).into(), Instant::now()));
    }

    /// The newest notice, to see if an action posted one.
    pub(super) fn notice_mark(&self) -> (usize, Option<String>) {
        let history = self.notices.history();
        (
            history.len(),
            history.front().map(|notice| notice.text.clone()),
        )
    }

    /// The Pattern screen is open and its keys are free for the pattern: the setup line
    /// has no focus.
    pub(super) fn pattern_screen(&self) -> bool {
        self.screen == Screen::Pads && self.pattern_view.overview && self.pattern_panel.is_none()
    }

    /// Step Edit is open on the Pattern screen.
    pub(super) fn pattern_step_edit(&self) -> bool {
        self.screen == Screen::Pads && self.pattern_view.overview && self.pattern_view.edit
    }

    /// Why a step edit waits. `Some("")`: the keys, Help or a pass owns the input, and
    /// the mode already says why. `Some(text)`: another edit owns the pads.
    pub(super) fn step_edit_wait(&self) -> Option<&'static str> {
        if self.edit
            || self.pads.marking
            || self.pad_in_hand.is_some()
            || self.copy_in_hand.is_some()
            || self.browser.in_hand.is_some()
        {
            return Some("Finish the current edit before step correction.");
        }
        if self.transport_input_blocked() || self.help_open || self.pattern_tidy_refusal().is_some()
        {
            return Some("");
        }
        None
    }

    pub(super) fn say_step_edit_wait(&mut self, text: &str) {
        if !text.is_empty() {
            self.post_notice(Level::Warn, (text.into(), Instant::now()));
        }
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

    /// I and K select the row on the Pattern screen. The arrows keep their roles: they
    /// browse a bar, and in Step Edit they pick the hit of a cell.
    pub(super) fn pattern_row_key(&self, k: &event::KeyEvent, action: Action) -> Action {
        if !self.pattern_screen()
            || self.edit
            || matches!(k.code, event::KeyCode::Up | event::KeyCode::Down)
        {
            return action;
        }
        match action {
            Action::ParamPrev => Action::PadSelect(input::Dir::Up),
            Action::ParamNext => Action::PadSelect(input::Dir::Down),
            action => action,
        }
    }

    /// U and O move a bar page on the Pattern screen. PageUp and PageDown keep the bank.
    pub(super) fn pattern_bar_key(&mut self, k: &event::KeyEvent, action: Action) -> bool {
        if !self.pattern_screen()
            || !matches!(action, Action::BankPrev | Action::BankNext)
            || matches!(k.code, event::KeyCode::PageUp | event::KeyCode::PageDown)
        {
            return false;
        }
        if k.kind != event::KeyEventKind::Release {
            self.move_pattern_position(if action == Action::BankNext { 1 } else { -1 }, true);
        }
        true
    }

    /// Backspace counts as held from its press to its release. A terminal without key
    /// releases cannot show a hold.
    pub(super) fn note_backspace_key(&mut self, k: &event::KeyEvent, kitty: bool) {
        if !kitty || k.code != event::KeyCode::Backspace {
            return;
        }
        if k.kind == event::KeyEventKind::Press {
            self.pattern_view.backspace = Some(Instant::now());
        } else if k.kind == event::KeyEventKind::Release {
            self.pattern_view.backspace = None;
        }
    }

    /// Backspace held with a pad on the Pattern screen: every hit of that pad goes, as
    /// the erase mode does (98b), and the pad makes no sound.
    pub(super) fn erase_pad_with_backspace(&mut self, abs: usize, from_keyboard: bool) -> bool {
        if !self.pattern_screen()
            || !self
                .pattern_view
                .backspace
                .is_some_and(|at| at.elapsed() < BACKSPACE_HOLD)
        {
            return false;
        }
        if from_keyboard {
            self.silent_pad_keys[abs % PADS_PER_BANK] = true;
        }
        if let Some(text) = self.step_edit_wait() {
            self.say_step_edit_wait(text);
            return true;
        }
        if !self.erase_pads && self.recording.is_none() {
            self.erase_pad_hits(abs, self.undo_words());
        }
        true
    }

    /// Backspace on the Pattern screen: one hit of the selected row goes at the time
    /// cursor. An empty cell changes nothing and says so.
    pub(super) fn delete_step_hit(&mut self) {
        if !self.pattern_screen() || self.erase_pads || self.recording.is_some() {
            return;
        }
        if let Some(text) = self.step_edit_wait() {
            self.say_step_edit_wait(text);
            return;
        }
        let row = self.pads.selected_abs();
        let Ok(model) = self.step_model() else {
            return;
        };
        let cell = self.pattern_cursor(&model);
        let events = model.events_in_cell(row, cell);
        match self.step_hit_target(row, &events) {
            StepHit::Add => {
                let text = format!("A1 step {}: no hit.", cell + 1);
                self.post_notice(Level::Info, (text, Instant::now()));
            }
            StepHit::Remove(event) => self.step_remove(row, cell, event),
            StepHit::Choose => {}
        }
    }

    /// `pattern.row_delete`: asks before all hits of the selected row go. A pass or a
    /// count-in refuses and names the next step.
    pub(super) fn ask_pattern_row_delete(&mut self) {
        if !self.pattern_screen() {
            if !self.transport_input_blocked() && !self.help_open {
                self.post_notice(
                    Level::Info,
                    (
                        "Clear a row on the Pattern screen (F5).".into(),
                        Instant::now(),
                    ),
                );
            }
            return;
        }
        if self.transport_input_blocked() || self.help_open {
            return;
        }
        self.flush_audio();
        if let Some(text) = self.pattern_tidy_refusal() {
            self.post_notice(Level::Warn, (text.into(), Instant::now()));
            return;
        }
        let abs = self.pads.selected_abs();
        let name = super::pad_label(&self.pads, abs);
        let count = usize::from(self.pattern_pad_hits()[abs]);
        if count == 0 {
            self.post_notice(
                Level::Info,
                (format!("A1: {name} has no hits."), Instant::now()),
            );
            return;
        }
        self.ask_destroy(
            crate::destroy::Act::ClearPatternRow(abs),
            format!(
                "Clear all {} of {name}?",
                super::pattern_record::hits(count)
            ),
            "them",
        );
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
