//! Read-only pattern projection. Recorded timing and playback settings stay unchanged.

use super::pattern_keys::StepHit;
use engine::pattern::{Grid, Hit, MAX_HITS, PlaybackRow, RawPattern, RowId, TICKS_PER_BAR};

pub(super) fn is_pad_edit_action(action: input::Action) -> bool {
    use input::Action;
    matches!(
        action,
        Action::PadClear
            | Action::PadCopy
            | Action::PadEdit
            | Action::PadEditOnly
            | Action::PadMarkBank
            | Action::PadMarkToggle
            | Action::PadModeNext
            | Action::PadPage(_)
            | Action::PadParam(_)
            | Action::PadParamNext
            | Action::PadPitchGateToggle
            | Action::PadLoopToggle
            | Action::PadReverseToggle
            | Action::PadRename
            | Action::PadTake
            | Action::PadsSourcePin
            | Action::PadsStripToggle
            | Action::PageNext
            | Action::PagePrev
    )
}

pub(super) fn is_a1_knob(param: input::midi::Param) -> bool {
    use input::midi::Param;
    matches!(
        param,
        Param::MasterVolume
            | Param::Tempo
            | Param::PatternBars
            | Param::PatternQuantize
            | Param::PatternStrength
    )
}

/// In order of cell size: a finer step always zooms in.
const GRIDS: [Grid; 8] = [
    Grid::Quarter,
    Grid::Eighth,
    Grid::EighthTriplet,
    Grid::Sixteenth,
    Grid::SixteenthTriplet,
    Grid::ThirtySecond,
    Grid::ThirtySecondTriplet,
    Grid::SixtyFourth,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Division(usize);

impl Default for Division {
    fn default() -> Self {
        Self(3)
    }
}

impl Division {
    pub(super) fn grid(self) -> Grid {
        GRIDS[self.0]
    }

    pub(super) fn spacing(self) -> u32 {
        self.grid().gate_spacing()
    }

    pub(super) fn cells_per_bar(self) -> u32 {
        TICKS_PER_BAR / self.spacing()
    }

    /// `view 1/16`, `view 1/16 triplet`: the header names the view apart from the quantize.
    pub(super) fn label(self) -> String {
        let grid = self.grid().to_string();
        match grid.strip_suffix('T') {
            Some(straight) => format!("view {straight} triplet"),
            None => format!("view {grid}"),
        }
    }

    /// The view cannot step wider (`next` false) or finer (138): its panel cell is grey.
    pub(super) fn at_limit(self, next: bool) -> bool {
        if next {
            self.0 + 1 >= GRIDS.len()
        } else {
            self.0 == 0
        }
    }

    pub(super) fn change(&mut self, next: bool) {
        self.0 = if next {
            (self.0 + 1).min(GRIDS.len() - 1)
        } else {
            self.0.saturating_sub(1)
        };
    }
}

pub(super) struct State {
    pub division: Division,
    pub overview: bool,
    pub hide_empty_banks: bool,
    pub edit: bool,
    pub resume_edit_after_setup: bool,
    /// The pads mode of Step Edit: `true` is pads = steps, `false` is pads = sounds.
    /// It stays for the next Step Edit until the project changes.
    pub pads_steps: bool,
    pub cursor_cell: usize,
    pub cursor_visited: bool,
    pub browse_cell: Option<usize>,
    pub selected_event: Option<SelectedEvent>,
    pub midi_presses: std::collections::HashSet<(usize, u64)>,
    pub step_generations: Vec<u64>,
    /// The pad a new step sounds, and when its cell is over: then its release goes out.
    pub audition: Option<(usize, std::time::Instant)>,
    /// When Backspace went down and is still down: a pad hit then erases that pad.
    pub backspace: Option<std::time::Instant>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            division: Division::default(),
            overview: false,
            hide_empty_banks: true,
            edit: false,
            resume_edit_after_setup: false,
            pads_steps: true,
            cursor_cell: 0,
            cursor_visited: false,
            browse_cell: None,
            selected_event: None,
            midi_presses: std::collections::HashSet::new(),
            step_generations: vec![0; MAX_HITS],
            audition: None,
            backspace: None,
        }
    }
}

pub(super) struct SelectedEvent {
    pub event: Event,
    pub pattern: crate::session::PatternState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Event {
    pub id: RowId,
    pub source: usize,
    pub raw: Hit,
    pub played: Hit,
}

pub(super) struct Model {
    pub division: Division,
    pub bars: u8,
    events: Vec<Event>,
}

/// The whole loop at the view division; the drawing picks the page that fits.
pub(super) struct Cells {
    /// The selected pad's events per cell.
    pub pad: Vec<Vec<Event>>,
    /// Any onset of a pad in the bank, per cell.
    pub bank: Vec<bool>,
}

impl Model {
    pub(super) fn new(
        raw: &RawPattern,
        rows: Option<&[PlaybackRow]>,
        division: Division,
    ) -> Result<Self, engine::pattern::Error> {
        // Loaded patterns can lack capture identities. Projection does not install new ones.
        let temporary;
        let rows = match rows {
            Some(rows) => rows,
            None => {
                temporary = (0..raw.hits().len())
                    .map(|slot| RowId::new(slot, 1).map(PlaybackRow::existing))
                    .collect::<Result<Vec<_>, _>>()?;
                &temporary
            }
        };
        let compiled = raw.compile_recorded(rows)?;
        let mut source_by_slot = [0; MAX_HITS];
        for (source, row) in rows.iter().enumerate() {
            source_by_slot[row.id().slot()] = source;
        }
        let mut events = compiled
            .events()
            .iter()
            .zip(compiled.playback_rows().unwrap_or_default())
            .map(|(&played, row)| {
                let source = source_by_slot[row.id().slot()];
                Event {
                    id: row.id(),
                    source,
                    raw: raw.hits()[source],
                    played,
                }
            })
            .collect::<Vec<_>>();
        events.sort_by_key(|event| (event.played.tick(), event.raw.tick(), event.source));
        Ok(Self {
            division,
            bars: raw.bars(),
            events,
        })
    }

    pub(super) fn cells(&self, pad: usize, bank: std::ops::Range<usize>) -> Cells {
        let count = (u32::from(self.bars) * self.division.cells_per_bar()) as usize;
        let mut cells = Cells {
            pad: vec![Vec::new(); count],
            bank: vec![false; count],
        };
        for event in &self.events {
            let cell = (event.played.tick() / self.division.spacing()) as usize;
            if cell >= count {
                continue;
            }
            if event.played.pad() == pad {
                cells.pad[cell].push(*event);
            }
            if bank.contains(&event.played.pad()) {
                cells.bank[cell] = true;
            }
        }
        cells
    }

    pub(super) fn events_in_cell(&self, pad: usize, cell: usize) -> Vec<Event> {
        self.events
            .iter()
            .copied()
            .filter(|event| {
                event.played.pad() == pad
                    && (event.played.tick() / self.division.spacing()) as usize == cell
            })
            .collect()
    }

    fn strip_tracks(
        &self,
        bank: usize,
        selected: usize,
        count: usize,
    ) -> Vec<(String, Vec<tui::PatternCell>)> {
        let mut tracks: [Option<Vec<tui::PatternCell>>; super::PADS_PER_BANK] =
            std::array::from_fn(|_| None);
        let spacing = self.division.spacing();
        for event in &self.events {
            let pad = event.played.pad();
            let cell = (event.played.tick() / spacing) as usize;
            if pad == selected || !(bank..bank + tracks.len()).contains(&pad) || cell >= count {
                continue;
            }
            let track =
                tracks[pad - bank].get_or_insert_with(|| vec![tui::PatternCell::default(); count]);
            let value = &mut track[cell];
            value.count += 1;
            value.off_grid |= !event.played.tick().is_multiple_of(spacing);
            value.max_velocity = value.max_velocity.max(event.raw.velocity());
        }
        tracks
            .into_iter()
            .enumerate()
            .filter_map(|(pad, track)| track.map(|track| (strip_pad_label(pad), track)))
            .collect()
    }

    #[cfg(test)]
    pub(super) fn overview_cells(&self, bank: usize) -> Vec<Vec<tui::PatternCell>> {
        let count = (u32::from(self.bars) * self.division.cells_per_bar()) as usize;
        let (rows, _) = self.overview_page_cells(0, count);
        let start = bank * super::PADS_PER_BANK;
        rows.into_iter()
            .skip(start)
            .take(super::PADS_PER_BANK)
            .collect()
    }

    pub(super) fn overview_page_cells(
        &self,
        first: usize,
        end: usize,
    ) -> (Vec<Vec<tui::PatternCell>>, [u16; tui::BANKS]) {
        let mut rows =
            vec![vec![tui::PatternCell::default(); end.saturating_sub(first)]; super::PADS];
        let mut active = [0u16; tui::BANKS];
        let spacing = self.division.spacing();
        for event in &self.events {
            let pad = event.played.pad();
            if pad >= super::PADS {
                continue;
            }
            active[pad / super::PADS_PER_BANK] |= 1 << (pad % super::PADS_PER_BANK);
            let cell = (event.played.tick() / spacing) as usize;
            if !(first..end).contains(&cell) {
                continue;
            }
            if let Some(mark) = rows[pad].get_mut(cell - first) {
                mark.count += 1;
                mark.off_grid |= !event.played.tick().is_multiple_of(spacing);
                mark.max_velocity = mark.max_velocity.max(event.raw.velocity());
            }
        }
        (rows, active)
    }
}

/// No UI timer or cached transport fallback can fabricate a moving position.
pub(super) fn position(
    snapshot: Option<engine::transport::Snapshot>,
    loop_ticks: u32,
) -> Option<u32> {
    playing_ticks(snapshot, loop_ticks).map(|ticks| (ticks % f64::from(loop_ticks)).floor() as u32)
}

fn playing_ticks(snapshot: Option<engine::transport::Snapshot>, loop_ticks: u32) -> Option<f64> {
    let snapshot = snapshot?;
    (snapshot.playing
        && snapshot.pattern_ticks == loop_ticks
        && loop_ticks > 0
        && snapshot.ticks.is_finite()
        && snapshot.ticks >= 0.0)
        .then_some(snapshot.ticks)
}

fn hit_destination(
    clock: Option<engine::transport::Snapshot>,
    loop_ticks: u32,
    grid: Grid,
    strength: u8,
    cell_ticks: u32,
    phase: engine::capture::Phase,
) -> Option<usize> {
    use engine::capture::Phase;
    grid.spacing()?;
    if matches!(phase, Phase::CountIn | Phase::Finishing) {
        return None;
    }
    let ticks = playing_ticks(clock, loop_ticks)?;
    let raw = ((ticks + 1e-9).round() % f64::from(loop_ticks)) as u32;
    Some((grid.place(strength, raw, loop_ticks) / cell_ticks) as usize)
}

fn recording_lines(cells: std::ops::Range<usize>, cell_ticks: u32, grid: Grid) -> Vec<bool> {
    let Some(interval) = grid.spacing() else {
        return Vec::new();
    };
    cells
        .map(|cell| {
            let start = cell as u32 * cell_ticks;
            start.next_multiple_of(interval) < start + cell_ticks
        })
        .collect()
}

impl super::App {
    pub(super) fn step_model(&self) -> Result<Model, String> {
        let raw = self
            .pads
            .pattern
            .as_ref()
            .ok_or("A1 is absent.")?
            .checked()?;
        Model::new(
            &raw,
            self.pads.pattern_rows.as_deref(),
            self.pattern_view.division,
        )
        .map_err(|error| error.to_string())
    }

    pub(super) fn toggle_step_edit(&mut self) {
        if self.screen != input::Screen::Pads || !self.pattern_view.overview || self.help_open {
            return;
        }
        if self.pattern_view.edit {
            self.leave_step_edit();
            return;
        }
        self.flush_audio();
        if let Some(text) = self.step_edit_refusal() {
            self.post_notice(super::Level::Warn, (text.into(), std::time::Instant::now()));
            return;
        }
        let Ok(model) = self.step_model() else {
            self.post_notice(
                super::Level::Error,
                (
                    "A1 cannot open for correction.".into(),
                    std::time::Instant::now(),
                ),
            );
            return;
        };
        if let Some(cell) = self.pattern_view.browse_cell {
            self.pattern_view.cursor_cell = cell;
        } else if !self.pattern_view.cursor_visited {
            let tick = position(
                self.pattern_snapshot(),
                u32::from(model.bars) * TICKS_PER_BAR,
            );
            self.pattern_view.cursor_cell =
                tick.map_or(0, |tick| tick / model.division.spacing()) as usize;
        }
        let count = usize::from(model.bars) * model.division.cells_per_bar() as usize;
        self.pattern_view.cursor_cell = self.pattern_view.cursor_cell.min(count.saturating_sub(1));
        self.pattern_view.browse_cell = Some(self.pattern_view.cursor_cell);
        self.pattern_view.cursor_visited = true;
        self.pattern_view.edit = true;
        self.pattern_view.selected_event = None;
    }

    pub(super) fn leave_step_edit(&mut self) {
        self.pattern_view.browse_cell = Some(self.pattern_view.cursor_cell);
        self.pattern_view.edit = false;
        self.pattern_view.selected_event = None;
    }

    pub(super) fn step_edit_refusal(&self) -> Option<&'static str> {
        if self.pattern_view.edit {
            None
        } else if self
            .pattern_record_state()
            .is_some_and(|state| state.phase == engine::capture::Phase::CountIn)
        {
            Some("wait for the count-in")
        } else if self.pattern_panel.is_some() {
            Some("Close A1 Setup first.")
        } else if self.pads.pattern.is_none() {
            Some("No A1: record A1 before step correction.")
        } else if self.transport_input_blocked()
            || self.edit
            || self.pads.marking
            || self.pad_in_hand.is_some()
            || self.copy_in_hand.is_some()
            || self.browser.in_hand.is_some()
            || self.erase_pads
            || self.recording.is_some()
        {
            Some("Finish the edit or recording first.")
        } else {
            self.pattern_tidy_refusal()
        }
    }

    /// How many hits share the Step Edit cell of the selected pad.
    pub(super) fn pattern_view_cell_hits(&self) -> usize {
        self.step_model().map_or(0, |model| {
            model
                .events_in_cell(self.pads.selected_abs(), self.pattern_view.cursor_cell)
                .len()
        })
    }

    /// Knob 1 outside Step Edit: select the next shown row without sound (175).
    /// The rows are the pads with visible hits and the selected pad, in bank order. With
    /// `sounds`, a pad that has a sound is a row too: it can get its first steps.
    pub(super) fn move_pattern_row(&mut self, steps: i32, sounds: bool) {
        if !self.pattern_view.overview || self.transport_input_blocked() || self.help_open {
            return;
        }
        let selected = self.pads.selected_abs();
        let active = self
            .step_model()
            .map(|model| model.overview_page_cells(0, 0).1)
            .unwrap_or_default();
        let rows = (0..super::PADS)
            .filter(|&abs| {
                active[abs / super::PADS_PER_BANK] & (1 << (abs % super::PADS_PER_BANK)) != 0
                    || abs == selected
                    || (sounds && self.pads.file[abs].is_some())
            })
            .collect::<Vec<_>>();
        let at = rows.iter().position(|&abs| abs == selected).unwrap_or(0) as i64;
        let to = rows[(at + i64::from(steps)).clamp(0, rows.len() as i64 - 1) as usize];
        self.pads.bank = to / super::PADS_PER_BANK;
        self.pads.selected = to % super::PADS_PER_BANK;
    }

    /// The time column the Pattern screen marks: the edit cursor, else the browsed cell,
    /// else the playhead, else the first cell.
    pub(super) fn pattern_cursor(&self, model: &Model) -> usize {
        let total = usize::from(model.bars) * model.division.cells_per_bar() as usize;
        let playhead = position(
            self.pattern_snapshot(),
            u32::from(model.bars) * TICKS_PER_BAR,
        )
        .map_or(0, |tick| (tick / model.division.spacing()) as usize);
        (if self.pattern_view.edit
            || (self.pattern_panel.is_some() && self.pattern_view.resume_edit_after_setup)
        {
            self.pattern_view.cursor_cell
        } else {
            self.pattern_view.browse_cell.unwrap_or(playhead)
        })
        .min(total.saturating_sub(1))
    }

    pub(super) fn move_pattern_position(&mut self, steps: i32, bars: bool) {
        if !self.pattern_view.overview || self.transport_input_blocked() || self.help_open {
            return;
        }
        let Ok(model) = self.step_model() else {
            return;
        };
        let per_bar = model.division.cells_per_bar() as usize;
        let count = usize::from(model.bars) * per_bar;
        let cursor = self.pattern_cursor(&model).min(count.saturating_sub(1));
        let next = if bars {
            let bar = cursor / per_bar;
            let next_bar = bar
                .saturating_add_signed(steps as isize)
                .min(usize::from(model.bars).saturating_sub(1));
            if next_bar == bar {
                return;
            }
            next_bar * per_bar
        } else {
            cursor
                .saturating_add_signed(steps as isize)
                .min(count.saturating_sub(1))
        };
        self.pattern_view.browse_cell = Some(next);
        if self.pattern_view.edit
            || (self.pattern_panel.is_some() && self.pattern_view.resume_edit_after_setup)
        {
            self.pattern_view.cursor_cell = next;
            self.pattern_view.cursor_visited = true;
            self.pattern_view.selected_event = None;
        }
    }

    pub(super) fn choose_step_event(&mut self, next: bool) {
        if !self.pattern_view.edit || self.transport_input_blocked() || self.help_open {
            return;
        }
        let Ok(model) = self.step_model() else {
            return;
        };
        let abs = self.pads.selected_abs();
        let events = model.events_in_cell(abs, self.pattern_view.cursor_cell);
        if events.is_empty() {
            self.pattern_view.selected_event = None;
            return;
        }
        let index = self
            .pattern_view
            .selected_event
            .as_ref()
            .and_then(|selected| events.iter().position(|event| *event == selected.event));
        let index = match index {
            // The next hit goes round, so one SMC-PAD cell reaches every hit (177).
            Some(index) if next => (index + 1) % events.len(),
            Some(index) => index.saturating_sub(1),
            None if next => 0,
            None => events.len() - 1,
        };
        self.pattern_view.selected_event = self.pads.pattern.clone().map(|pattern| SelectedEvent {
            event: events[index],
            pattern,
        });
    }

    pub(super) fn step_pad_hit(&mut self, abs: usize, velocity: f32, local: usize) {
        if !self.pattern_view.edit
            || self.pattern_panel.is_some()
            || self.erase_pads
            || self.recording.is_some()
        {
            return;
        }
        if let Some(text) = self.step_edit_wait() {
            self.say_step_edit_wait(text);
            return;
        }
        if self.pattern_view.pads_steps {
            self.pads_step_hit(local, velocity);
        } else {
            self.pads_sounds_hit(abs, velocity);
        }
    }

    /// pads = sounds (98a): the pad is the row and the time cursor is the cell.
    fn pads_sounds_hit(&mut self, abs: usize, velocity: f32) {
        self.pads.bank = abs / super::PADS_PER_BANK;
        self.pads.selected = abs % super::PADS_PER_BANK;
        let Ok(model) = self.step_model() else {
            return;
        };
        let count = usize::from(model.bars) * model.division.cells_per_bar() as usize;
        self.pattern_view.cursor_cell = self.pattern_view.cursor_cell.min(count.saturating_sub(1));
        let cell = self.pattern_view.cursor_cell;
        let events = model.events_in_cell(abs, cell);
        match self.step_hit_target(abs, &events) {
            StepHit::Add => self.step_add(abs, cell, velocity, &model),
            StepHit::Remove(event) => self.step_remove(abs, cell, event),
            StepHit::Choose => {}
        }
    }

    #[cfg(test)]
    pub(super) fn pattern_overview(&self, keymap: &input::Keymap) -> tui::PatternOverview {
        self.pattern_overview_at(keymap, 80)
    }

    pub(super) fn pattern_overview_at(
        &self,
        keymap: &input::Keymap,
        width: u16,
    ) -> tui::PatternOverview {
        use engine::capture::Phase;

        let recording = self.pattern_record_state();
        let mut view = tui::PatternOverview {
            header: String::new(),
            state_label: None,
            next: None,
            rows: vec![Vec::new(); super::PADS],
            names: (0..super::PADS)
                .map(|abs| {
                    if self.pads.file[abs].is_some() {
                        super::pad_name(&self.pads, abs)
                    } else {
                        "empty".into()
                    }
                })
                .collect(),
            active_pads: [0; tui::BANKS],
            hide_empty: self.pattern_view.hide_empty_banks,
            recording_lines: Vec::new(),
            hit_destination: None,
            beat_cells: 1,
            playhead: None,
            first_cell: 0,
            total_cells: 0,
            editing: self.pattern_view.edit,
            cursor: None,
            cursor_hint: None,
            event_choice: None,
            event_velocity: None,
            status: String::new(),
            length: String::new(),
            mode: self.pattern_mode_badge(recording),
            mode_name: (self.pattern_view.edit && self.pattern_view.pads_steps)
                .then(|| self.pattern_row_name(self.pads.selected_abs())),
            pads_steps: self.pattern_view.edit && self.pattern_view.pads_steps,
            detail: None,
            setup: String::new(),
            setup_key: None,
            setup_focus: false,
            empty: None,
        };
        let key = |action: input::Action| {
            self.help_bindings(keymap, action)
                .into_iter()
                .min_by_key(String::len)
        };
        let Some(raw) = &self.pads.pattern else {
            view.header = "No pattern yet".into();
            view.status = "Stopped".into();
            view.setup = format!(
                "no pattern yet · {} opens setup",
                key(input::Action::PatternControls).unwrap_or_else(|| "Setup".into())
            );
            // After SMC-PAD input, RECORD names the way to the first pattern (177).
            view.empty = Some(if self.input_sources.last_is_smc() {
                [
                    "RECORD makes the first pattern".into(),
                    "knobs 3 to 7 change bars, tempo, grid, quantize and strength".into(),
                ]
            } else {
                [
                    format!(
                        "{} records what you play",
                        key(input::Action::PatternRecord).unwrap_or_else(|| "Record".into())
                    ),
                    format!(
                        "{} opens setup to start a pattern",
                        key(input::Action::PatternControls).unwrap_or_else(|| "Setup".into())
                    ),
                ]
            });
            view.next = self.overview_next_step(keymap, false, recording, None);
            return view;
        };
        let model = raw.checked().and_then(|raw| {
            Model::new(
                &raw,
                self.pads.pattern_rows.as_deref(),
                self.pattern_view.division,
            )
            .map(|model| (model, raw.grid(), raw.strength()))
            .map_err(|error| error.to_string())
        });
        let (model, record_grid, strength) = match model {
            Ok(model) => model,
            Err(error) => {
                view.header = format!("Pattern unavailable: {error}");
                return view;
            }
        };
        let spacing = model.division.spacing();
        let loop_ticks = u32::from(model.bars) * TICKS_PER_BAR;
        let clock = self
            .pattern_snapshot()
            .filter(|state| state.pattern_ticks == loop_ticks);
        let tick = position(clock, loop_ticks);
        let quantize = if raw.quantize == "off" {
            "Off".to_string()
        } else {
            format!("{} {}%", raw.quantize, raw.strength)
        };
        let per_bar = model.division.cells_per_bar() as usize;
        view.header = format!(
            "Grid {} · {per_bar} per bar · Record quantize {quantize}",
            model.division.grid()
        );
        let bpm = format!("{:.1}", self.transport.bpm);
        let bpm = bpm.trim_end_matches(".0");
        let bars = model.bars;
        view.length = format!(
            "{bars} {}  {bpm} BPM",
            if bars == 1 { "bar" } else { "bars" }
        );
        let record = if raw.quantize == "off" {
            "Off".to_string()
        } else {
            raw.quantize.clone()
        };
        let metronome = if self.transport.metronome {
            "on"
        } else {
            "off"
        };
        // Focus rows follow the setup rows: bars, quantize, strength, clear (175).
        let focus = self.pattern_panel;
        let field = |row: usize, text: String| {
            if focus == Some(row) {
                format!("[{text}]")
            } else {
                text
            }
        };
        let mut fields = vec![
            field(0, format!("bars {bars}")),
            format!("tempo {bpm}"),
            format!("grid {}", model.division.grid()),
            field(1, format!("record quantize {record}")),
            field(2, format!("strength {} %", raw.strength)),
            format!("metronome {metronome}"),
            "count-in 1 bar".into(),
        ];
        if focus.is_some() {
            // With the focus, only the fields that the focus edits fit at 80 columns.
            fields = vec![
                fields[0].clone(),
                fields[3].clone(),
                fields[4].clone(),
                field(super::pattern_record::CLEAR_ROW, "clear".into()),
            ];
        }
        view.setup = fields.join(" · ");
        if focus.is_none() && !self.input_sources.last_is_smc() {
            view.setup_key = key(input::Action::PatternControls);
        }
        view.setup_focus = focus.is_some();
        view.status = match clock {
            Some(state) if state.playing => {
                let (bar, beat) = state.bar_beat();
                format!("▶ {bar}.{beat}")
            }
            Some(mut state) if state.paused => {
                state.ticks %= f64::from(loop_ticks);
                let (bar, beat) = state.bar_beat();
                format!("Paused {bar}.{beat}")
            }
            _ => "Stopped".into(),
        };
        view.beat_cells = (960 / spacing) as usize;
        view.playhead = tick.map(|tick| (tick / spacing) as usize);
        view.total_cells = usize::from(model.bars) * per_bar;
        let page =
            tui::pattern_overview_page_cells(width as usize, view.beat_cells, view.total_cells);
        let cursor = self.pattern_cursor(&model);
        view.cursor = Some(cursor);
        view.first_cell = cursor / page * page;
        if !view.editing && self.pattern_panel.is_none() && !self.key_notice_blocked() {
            if self.input_sources.last_is_smc() {
                view.cursor_hint = Some("E1 step · E2 row · ◀ ▶ bar".into());
            } else {
                use input::Action;
                let cue = |actions: [Action; 2], label: &str| {
                    let keys = actions
                        .into_iter()
                        .filter_map(|action| {
                            self.help_bindings(keymap, action)
                                .into_iter()
                                .min_by_key(String::len)
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!keys.is_empty()).then(|| format!("{keys} {label}"))
                };
                let step = cue(
                    [false, true].map(|up| Action::EditValue { up, fine: false }),
                    "step",
                );
                let bar = cue([Action::BankPrev, Action::BankNext], "bar");
                let hints = step.into_iter().chain(bar).collect::<Vec<_>>().join(" · ");
                view.cursor_hint = (!hints.is_empty()).then_some(hints);
            }
        }
        let end = (view.first_cell + page).min(view.total_cells);
        view.recording_lines = recording_lines(view.first_cell..end, spacing, record_grid);
        let editing = view.editing
            || (self.pattern_panel.is_some() && self.pattern_view.resume_edit_after_setup);
        if !editing && !self.erase_pads && !self.pattern_erasing() {
            view.hit_destination = hit_destination(
                clock,
                loop_ticks,
                record_grid,
                strength,
                spacing,
                recording.map_or(Phase::Idle, |state| state.phase),
            );
        }
        (view.rows, view.active_pads) = model.overview_page_cells(view.first_cell, end);
        let has_hits = view.active_pads.iter().any(|&mask| mask != 0);
        view.next = self.overview_next_step(keymap, has_hits, recording, clock);
        let idle = recording.is_none_or(|state| state.phase == Phase::Idle);
        if !has_hits && !self.pattern_view.edit && idle {
            view.empty = Some([
                format!(
                    "{} records what you play",
                    key(input::Action::PatternRecord).unwrap_or_else(|| "Record".into())
                ),
                format!(
                    "{} writes steps",
                    key(input::Action::PadEdit)
                        .or_else(|| key(input::Action::PatternStepEdit))
                        .unwrap_or_else(|| "Step edit".into())
                ),
            ]);
        }
        let selected = self.pads.selected_abs();
        let events = model.events_in_cell(selected, cursor);
        let content = match events.as_slice() {
            [] => "no hit".to_string(),
            [event] => {
                let velocity = event.raw.velocity();
                let offset = event.played.tick() - (cursor as u32) * spacing;
                let level = tui::velocity_level(velocity);
                if offset == 0 {
                    format!("{level} (vel {velocity})")
                } else {
                    format!("{level} (vel {velocity}) · off grid +{offset} ticks")
                }
            }
            many => format!("{} hits", many.len()),
        };
        let name = self.pattern_row_name(selected);
        if let Some(row) = self.pattern_panel {
            let (limit, refused) = self.pattern_controls_restriction(row);
            let keys = [
                (input::Action::PatternControls, "leave"),
                (input::Action::ParamPrev, "field"),
                (
                    input::Action::EditValue {
                        up: true,
                        fine: false,
                    },
                    "change",
                ),
            ]
            .into_iter()
            .filter_map(|(action, label)| key(action).map(|key| format!("{key} {label}")))
            .collect::<Vec<_>>()
            .join(" · ");
            view.detail = Some(if refused {
                format!("setup: {limit}")
            } else if limit.is_empty() {
                format!("setup · {keys}")
            } else {
                format!("setup · {limit} · {keys}")
            });
            return view;
        }
        view.detail = Some(format!(
            "step {}.{} · {name} · {content}",
            cursor / per_bar + 1,
            cursor % per_bar + 1
        ));
        if self.pattern_view.edit {
            let events = model.events_in_cell(self.pads.selected_abs(), cursor);
            if !events.is_empty() {
                let index = self
                    .pattern_view
                    .selected_event
                    .as_ref()
                    .and_then(|choice| events.iter().position(|event| *event == choice.event))
                    .map_or(usize::from(events.len() == 1), |index| index + 1);
                view.event_choice = Some((index, events.len()));
                view.event_velocity = (index > 0).then(|| events[index - 1].raw.velocity());
                if width <= 80
                    && self.panel.visible()
                    && let Some(velocity) = view.event_velocity
                {
                    view.state_label =
                        Some(format!("event {index}/{} · vel {velocity}", events.len()));
                }
            }
        } else {
            view.state_label = match recording {
                Some(state) if state.phase == Phase::Recording => {
                    self.a1_pass_label(state).map(str::to_owned)
                }
                _ => None,
            };
        }
        view
    }

    /// The name of the row of pad `abs`: the pad name, or its number on an empty pad.
    fn pattern_row_name(&self, abs: usize) -> String {
        if self.pads.file[abs].is_some() {
            super::pad_name(&self.pads, abs)
        } else {
            format!("pad {}", abs + 1)
        }
    }

    /// The mode badge of the Pattern screen header.
    fn pattern_mode_badge(&self, recording: Option<engine::capture::Snapshot>) -> Option<String> {
        use engine::capture::Phase;
        if self.pattern_view.edit {
            return Some(if self.pattern_view.pads_steps {
                "STEP · pads = steps of".into()
            } else {
                "STEP · pads = sounds".into()
            });
        }
        if self.pattern_panel.is_some() {
            return Some("SETUP".into());
        }
        if self.pattern_erasing() || self.erase_pads {
            return Some("ERASE".into());
        }
        match recording.map(|state| state.phase) {
            Some(Phase::CountIn) => Some("COUNT-IN".into()),
            Some(Phase::Recording) => Some("● REC".into()),
            _ => None,
        }
    }

    pub(super) fn change_pattern_view(&mut self, next: bool) {
        if self.transport_input_blocked() || self.help_open {
            return;
        }
        if self.screen != input::Screen::Pads {
            self.post_notice(
                super::Level::Info,
                (
                    "Open Pads or the A1 overview first.".into(),
                    std::time::Instant::now(),
                ),
            );
            return;
        }
        let old_spacing = self.pattern_view.division.spacing();
        let old_tick = self.pattern_view.cursor_cell as u32 * old_spacing;
        self.pattern_view.division.change(next);
        if let Some(cell) = self.pattern_view.browse_cell.as_mut() {
            *cell = *cell * old_spacing as usize / self.pattern_view.division.spacing() as usize;
        }
        if self.pattern_view.edit {
            self.pattern_view.cursor_cell =
                (old_tick / self.pattern_view.division.spacing()) as usize;
            self.pattern_view.selected_event = None;
        }
    }

    /// The current ready project's transport, or nothing while a project changes.
    fn pattern_snapshot(&self) -> Option<engine::transport::Snapshot> {
        self.audio_alive().and_then(|audio| {
            use std::sync::atomic::Ordering::Acquire;
            let epoch = audio.project.epoch.load(Acquire);
            if audio.project.ready.load(Acquire) != epoch {
                return None;
            }
            let snapshot = audio.stats.transport(epoch);
            (audio.project.epoch.load(Acquire) == epoch
                && audio.project.ready.load(Acquire) == epoch)
                .then_some(snapshot)
                .flatten()
        })
    }

    /// Banks with visible A1 onsets, and per bank the pads whose onset falls in the
    /// current 1/16 playback step: a fixed step keeps a flash visible at any view.
    pub(super) fn bank_pattern(&self) -> tui::BankPattern {
        let mut banks = tui::BankPattern::default();
        let Some(raw) = &self.pads.pattern else {
            return banks;
        };
        let Ok(model) = raw.checked().and_then(|raw| {
            Model::new(&raw, self.pads.pattern_rows.as_deref(), Division::default())
                .map_err(|error| error.to_string())
        }) else {
            return banks;
        };
        let step = Grid::Sixteenth.gate_spacing();
        let now = position(
            self.pattern_snapshot(),
            u32::from(model.bars) * TICKS_PER_BAR,
        )
        .map(|tick| tick / step);
        for event in &model.events {
            let pad = event.played.pad();
            let bank = pad / super::PADS_PER_BANK;
            if bank >= tui::BANKS {
                continue;
            }
            banks.recorded[bank] = true;
            if now == Some(event.played.tick() / step) {
                banks.hits[bank] |= 1 << (pad % super::PADS_PER_BANK);
            }
        }
        banks
    }

    pub(super) fn pattern_strip(&self, keymap: &input::Keymap) -> tui::PatternStrip {
        let mut strip = tui::PatternStrip {
            header: String::new(),
            label: String::new(),
            cells: Vec::new(),
            all: Vec::new(),
            tracks: Vec::new(),
            beat_cells: 1,
            playhead: None,
        };
        let Some(raw) = &self.pads.pattern else {
            // The lane only points to the Pattern screen; recording starts there.
            let key = self
                .help_bindings(keymap, input::Action::ScreenPattern)
                .into_iter()
                .min_by_key(String::len);
            strip.header = key.map_or_else(|| "pattern".into(), |key| format!("{key} pattern"));
            return strip;
        };
        let model = raw.checked().and_then(|raw| {
            Model::new(
                &raw,
                self.pads.pattern_rows.as_deref(),
                self.pattern_view.division,
            )
            .map_err(|error| error.to_string())
        });
        let model = match model {
            Ok(model) => model,
            Err(error) => {
                strip.header = format!("A1 unavailable: {error}");
                return strip;
            }
        };
        let tick = position(
            self.pattern_snapshot(),
            u32::from(model.bars) * TICKS_PER_BAR,
        );
        let pad = self.pads.selected_abs();
        let bank = self.pads.bank * super::PADS_PER_BANK;
        let cells = model.cells(pad, bank..bank + super::PADS_PER_BANK);
        let spacing = model.division.spacing();
        let position = match tick {
            Some(tick) => format!(
                "bar {}/{} beat {}",
                tick / TICKS_PER_BAR + 1,
                model.bars,
                tick % TICKS_PER_BAR / 960 + 1
            ),
            None if model.bars == 1 => "1 bar".into(),
            None => format!("{} bars", model.bars),
        };
        // the quantize of the next hits, apart from the view (98b); the file name stays in
        // the pad panel, it does not fit the strip
        let quantize = if raw.quantize == "off" {
            "quantize off".to_string()
        } else {
            format!("quantize {} {} %", raw.quantize, raw.strength)
        };
        strip.header = format!(
            "A1 · {position} · {} · {quantize} · bank {}",
            model.division.label(),
            self.pads.bank + 1,
        );
        strip.label = format!("pad {}", tui::pads::pad_tag(self.pads.selected));
        strip.beat_cells = (960 / spacing) as usize;
        strip.playhead = tick.map(|tick| (tick / spacing) as usize);
        strip.cells = cells
            .pad
            .iter()
            .map(|events| tui::PatternCell {
                count: events.len(),
                off_grid: events
                    .iter()
                    .any(|event| !event.played.tick().is_multiple_of(spacing)),
                max_velocity: events
                    .iter()
                    .map(|event| event.raw.velocity())
                    .max()
                    .unwrap_or(0),
            })
            .collect();
        strip.all = cells.bank;
        if self.source_view.rhythm() {
            strip.label = strip_pad_label(self.pads.selected);
            strip.tracks = model.strip_tracks(bank, pad, strip.cells.len());
        }
        strip
    }
}

fn strip_pad_label(pad: usize) -> String {
    let tag = tui::pads::pad_tag(pad);
    if tui::pads::device_numbers() {
        format!("P{tag}")
    } else {
        format!("pad {tag}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario "Overview velocity levels keep event marks".
    #[test]
    fn overview_velocity_levels_keep_event_marks() {
        let hits = [
            (0, 1),
            (240, 42),
            (480, 43),
            (720, 84),
            (961, 85),
            (1200, 20),
            (1201, 127),
        ]
        .map(|(tick, velocity)| Hit::new(tick, 0, velocity, 0).unwrap());
        let raw = RawPattern::new(1, Grid::Off, 100, hits.to_vec()).unwrap();
        let before = raw.clone();
        let model = Model::new(&raw, None, Division::default()).unwrap();
        let (rows, _) = model.overview_page_cells(0, 6);
        assert_eq!(
            rows[0]
                .iter()
                .map(|cell| cell.max_velocity)
                .collect::<Vec<_>>(),
            [1, 42, 43, 84, 85, 127]
        );
        assert_eq!(
            rows[0].iter().map(|cell| cell.count).collect::<Vec<_>>(),
            [1, 1, 1, 1, 1, 2]
        );
        assert!(rows[0][4].off_grid);
        assert!(rows[0][5].off_grid);
        assert_eq!(raw, before);
    }

    /// Scenario "Overview shows all pad rows and source events".
    #[test]
    fn overview_shows_all_pad_rows_and_source_events() {
        let raw = RawPattern::new(
            1,
            Grid::Off,
            100,
            vec![
                Hit::new(0, 0, 100, 0).unwrap(),
                Hit::new(1, 0, 80, 0).unwrap(),
                Hit::new(120, 4, 90, 0).unwrap(),
                Hit::new(0, 20, 70, 0).unwrap(),
            ],
        )
        .unwrap();
        let before = raw.clone();
        let model = Model::new(&raw, None, Division::default()).unwrap();
        let bank1 = model.overview_cells(0);
        assert_eq!(bank1.len(), 16);
        assert!(bank1.iter().all(|row| row.len() == 16));
        assert_eq!(bank1[0][0].count, 2);
        assert!(bank1[0][0].off_grid);
        assert_eq!(bank1[4][0].count, 1);
        assert!(bank1[4][0].off_grid);
        assert!(bank1[1].iter().all(|cell| cell.count == 0));
        let bank2 = model.overview_cells(1);
        assert_eq!(bank2[4][0].count, 1);
        assert!(bank2[0].iter().all(|cell| cell.count == 0));
        let (page, active) = model.overview_page_cells(0, 4);
        assert_eq!(page.len(), 128);
        assert!(page.iter().all(|row| row.len() == 4));
        assert_eq!(page[20][0].count, 1);
        assert_eq!(active[0].count_ones(), 2);
        assert_eq!(active[1].count_ones(), 1);
        let (later, later_active) = model.overview_page_cells(4, 8);
        assert!(later.iter().flatten().all(|cell| cell.count == 0));
        assert_eq!(later_active, active, "bank counts cover the whole loop");
        assert_eq!(raw, before);
    }

    /// Scenario "Overview filters hidden hits before seam wrapping".
    #[test]
    fn overview_filters_hidden_hits_before_seam_wrapping() {
        let raw = RawPattern::new(
            1,
            Grid::Sixteenth,
            100,
            vec![
                Hit::new(3839, 0, 100, 0).unwrap(),
                Hit::new(4000, 1, 90, 0).unwrap(),
            ],
        )
        .unwrap();
        let model = Model::new(&raw, None, Division::default()).unwrap();
        let rows = model.overview_cells(0);
        assert_eq!(rows[0][0].count, 1);
        assert_eq!(rows[0].iter().map(|cell| cell.count).sum::<usize>(), 1);
        assert!(rows[1].iter().all(|cell| cell.count == 0));
        assert_eq!(raw.hits().len(), 2, "projection keeps hidden raw rows");
    }

    /// Scenario "Recording grid lines follow the view".
    #[test]
    fn recording_grid_lines_follow_the_view() {
        assert_eq!(
            recording_lines(1..5, 240, Grid::Eighth),
            [false, true, false, true]
        );
        assert_eq!(
            recording_lines(0..5, 240, Grid::EighthTriplet),
            [true, true, true, false, true]
        );
        assert_eq!(recording_lines(6..10, 960, Grid::SixtyFourth), [true; 4]);
        assert!(recording_lines(0..16, 240, Grid::Off).is_empty());
    }

    /// Scenario "Hit destination follows capture rounding".
    #[test]
    fn hit_destination_follows_capture_rounding() {
        use engine::{capture::Phase, transport::Snapshot};
        let clock = |ticks| {
            Some(Snapshot {
                playing: true,
                ticks,
                pattern_ticks: 3840,
                ..Default::default()
            })
        };
        let at = |ticks, strength| {
            hit_destination(
                clock(ticks),
                3840,
                Grid::Eighth,
                strength,
                240,
                Phase::Recording,
            )
        };
        assert_eq!(at(239.49, 100), Some(0));
        assert_eq!(at(239.5, 100), Some(2));
        assert_eq!(at(240.0, 50), Some(1));
        assert_eq!(at(264.0, 0), Some(1));
        assert_eq!(at(3839.5, 100), Some(0));
        for phase in [Phase::CountIn, Phase::Finishing] {
            assert_eq!(
                hit_destination(clock(0.0), 3840, Grid::Eighth, 100, 240, phase),
                None
            );
        }
        for stopped in [
            None,
            Some(Snapshot {
                paused: true,
                pattern_ticks: 3840,
                ..Default::default()
            }),
        ] {
            assert_eq!(
                hit_destination(stopped, 3840, Grid::Eighth, 100, 240, Phase::Idle),
                None
            );
        }
        assert_eq!(
            hit_destination(clock(0.0), 3840, Grid::Off, 100, 240, Phase::Idle),
            None
        );
    }

    fn make_raw(bars: u8, grid: Grid, strength: u8, ticks: &[u32]) -> RawPattern {
        RawPattern::new(
            bars,
            grid,
            strength,
            ticks
                .iter()
                .map(|&t| Hit::new(t, 0, 80, 480).unwrap())
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn pattern_view_divisions_preserve_the_take() {
        for grid in std::iter::once(Grid::Off).chain(GRIDS) {
            for strength in [0, 50, 100] {
                let raw = make_raw(2, grid, strength, &[0, 1, 120, 121, 3839, 7680]);
                let before = raw.clone();
                for index in 0..GRIDS.len() {
                    let model = Model::new(&raw, None, Division(index)).unwrap();
                    for event in &model.events {
                        assert_eq!(event.raw, raw.hits()[event.source]);
                        assert_eq!(event.id.slot(), event.source);
                        assert_eq!(event.raw.velocity(), 80);
                        assert_eq!(event.raw.gate_ticks(), 480);
                    }
                    assert_eq!(raw, before);
                    assert_eq!(model.bars, 2);
                }
            }
        }
    }

    /// Scenario "Pattern cells show off-grid events and collisions".
    #[test]
    fn pattern_cells_keep_off_grid_positions_and_colliding_rows() {
        let raw = make_raw(1, Grid::Off, 100, &[239, 0, 1, 240, 1]);
        let before = raw.clone();
        let rows = [9, 7, 1, 4, 0].map(|slot| PlaybackRow::existing(RowId::new(slot, 42).unwrap()));
        let model = Model::new(&raw, Some(&rows), Division::default()).unwrap();
        assert_eq!(raw, before, "grouping changes no raw row");
        let cells = model.cells(0, 0..16);
        assert_eq!(
            cells.pad[0].iter().map(|e| e.source).collect::<Vec<_>>(),
            [1, 2, 4, 0]
        );
        assert_eq!(cells.pad[1][0].source, 3);
        for event in &model.events {
            assert_eq!(event.id, rows[event.source].id());
        }
        assert!(model.cells(127, 112..128).pad.iter().all(Vec::is_empty));
        let raw = make_raw(1, Grid::Sixteenth, 100, &[121, 120, 122]);
        let model = Model::new(&raw, None, Division::default()).unwrap();
        assert_eq!(
            model.cells(0, 0..16).pad[1]
                .iter()
                .map(|e| e.source)
                .collect::<Vec<_>>(),
            [1, 0, 2]
        );
        assert!(Model::new(&raw, Some(&rows[..2]), Division::default()).is_err());
    }

    #[test]
    fn pattern_view_preserves_hidden_rows_and_the_loop_seam() {
        for bars in [1, 2] {
            let raw = make_raw(bars, Grid::Sixteenth, 100, &[3839, 4000]);
            let model = Model::new(&raw, None, Division::default()).unwrap();
            if bars == 1 {
                assert_eq!(model.events.len(), 1);
                assert_eq!(model.events[0].played.tick(), 0);
                assert_eq!(model.cells(0, 0..16).pad[0].len(), 1);
            } else {
                assert_eq!(model.events.len(), 2);
                assert_eq!(model.events[0].played.tick(), 3840);
                assert_eq!(model.events[1].raw.tick(), 4000);
            }
            assert_eq!(raw.hits().len(), 2);
        }
    }

    #[test]
    fn pattern_cells_cover_the_whole_loop_and_mark_the_bank() {
        for (index, total) in [4, 8, 12, 16, 24, 32, 48, 64].into_iter().enumerate() {
            let division = Division(index);
            assert_eq!(division.cells_per_bar(), total);
            assert_eq!(960 % division.spacing(), 0, "whole cells per beat");
            for bars in [1u8, 2, 64] {
                // pad 0 and pad 20 (bank 2) hit the last cell of the loop
                let last = u32::from(bars) * TICKS_PER_BAR - division.spacing();
                let raw = RawPattern::new(
                    bars,
                    Grid::Off,
                    100,
                    vec![
                        Hit::new(last, 0, 80, 0).unwrap(),
                        Hit::new(0, 20, 80, 0).unwrap(),
                    ],
                )
                .unwrap();
                let model = Model::new(&raw, None, division).unwrap();
                let cells = model.cells(0, 0..16);
                let count = (u32::from(bars) * total) as usize;
                assert_eq!(cells.pad.len(), count);
                assert_eq!(cells.bank.len(), count);
                assert_eq!(cells.pad[count - 1].len(), 1);
                assert!(cells.bank[count - 1]);
                // pad 20 is in bank 2: not in this bank's row
                assert!(!cells.bank[0]);
                assert!(model.cells(20, 16..32).bank[0]);
                assert!(!model.cells(20, 16..32).bank[count - 1]);
            }
        }
        let mut division = Division::default();
        for _ in 0..20 {
            division.change(false);
        }
        assert_eq!(division.grid(), Grid::Quarter);
        assert_eq!(division.label(), "view 1/4");
        // every finer step has a smaller cell, so Alt+Up always zooms in
        let mut labels = vec![division.label()];
        for _ in 0..20 {
            let spacing = division.spacing();
            division.change(true);
            assert!(division.spacing() < spacing || division.grid() == Grid::SixtyFourth);
            if labels.last() != Some(&division.label()) {
                labels.push(division.label());
            }
        }
        assert_eq!(division.grid(), Grid::SixtyFourth);
        assert_eq!(
            labels,
            [
                "view 1/4",
                "view 1/8",
                "view 1/8 triplet",
                "view 1/16",
                "view 1/16 triplet",
                "view 1/32",
                "view 1/32 triplet",
                "view 1/64"
            ]
        );
        assert_eq!(Division::default().label(), "view 1/16");
    }

    #[test]
    fn missing_invalid_or_mismatched_audio_feedback_has_no_playhead() {
        use engine::transport::Snapshot;
        assert_eq!(position(None, 3840), None);
        for ticks in [f64::NAN, f64::INFINITY, -1.0] {
            assert_eq!(
                position(
                    Some(Snapshot {
                        playing: true,
                        pattern_ticks: 3840,
                        ticks,
                        ..Default::default()
                    }),
                    3840
                ),
                None
            );
        }
        let state = Snapshot {
            playing: true,
            pattern_ticks: 3840,
            ticks: 4000.5,
            ..Default::default()
        };
        assert_eq!(position(Some(state), 3840), Some(160));
        assert_eq!(position(Some(state), 7680), None);
        assert_eq!(
            position(
                Some(Snapshot {
                    playing: false,
                    ..state
                }),
                3840
            ),
            None
        );
        assert_eq!(position(Some(state), 0), None);
    }
}
