//! Local F1 navigation. Ordinary input retains its production route.

use super::{Action, App, Keymap, Screen, event};
use super::{NUDGE_FINE_MS, NUDGE_MS};

pub(super) fn describe(a: Action) -> String {
    match a {
        Action::RepeatToggle => "Repeat: hold pads for FREE loops or grid rolls. Release ends it. Sounds stay unchanged.".into(),
        Action::RepeatStart { up, fine } => format!("Repeat: move start {}{}", if up { "later" } else { "earlier" }, if fine { ", fine" } else { "" }),
        Action::RepeatEnd { up, fine } => format!("Repeat: move end {}{}", if up { "later" } else { "earlier" }, if fine { ", fine" } else { "" }),
        Action::RepeatMethod(step) => if step < 0 { "Repeat: slower grid or FREE" } else { "Repeat: faster grid" }.into(),
        Action::PadPress { .. } | Action::PadRelease { .. } => "play pad".into(),
        Action::RecordMic(_) => "record the microphone: hold".into(),
        Action::RecordOutputToggle => "record the output: on / off".into(),
        Action::PatternRecord => {
            "record A1: count-in when stopped, overdub when playing. Press again to finish.".into()
        }
        Action::PatternErase => {
            "in a pass, held pads erase under the playhead; on Pads, a pad erases all its hits"
                .into()
        }
        Action::PatternUndo => "undo the A1 pass. Finish an active pass first. No redo.".into(),
        Action::PatternControls => {
            "pattern keys: A1 controls. Quantize and Strength set the next hits, not saved hits."
                .into()
        }
        Action::PatternParamPrev => "select the previous A1 control".into(),
        Action::PatternParamNext => "select the next A1 control".into(),
        Action::PatternValueDec => "decrease the selected A1 value with controls open".into(),
        Action::PatternValueInc => "increase the selected A1 value with controls open".into(),
        Action::PatternViewPrev => {
            "Pads or A1 overview: previous view division. Recorded timing stays unchanged.".into()
        }
        Action::PatternViewNext => {
            "Pads or A1 overview: next view division. Recorded timing stays unchanged.".into()
        }
        Action::PatternOverviewEmptyToggle => {
            "A1 overview: show or hide empty bank sections.".into()
        }
        Action::PatternStepEdit => "A1 overview: enter or leave step correction.".into(),
        Action::PatternPadsMode => {
            "Step Edit: pads = steps / pads = sounds; else the next panel block".into()
        }
        Action::PatternRowDelete => {
            "Pattern screen: clear the hits of the selected row after a question".into()
        }
        Action::PadsStripToggle => "Pads: switch between the Sound and Rhythm strips.".into(),
        Action::PadsSourcePin => "Pads: pin the selected sample or follow pad playback.".into(),
        Action::PatternClear => "clear all of A1 after a question. Ctrl+Z restores.".into(),
        Action::CursorMove { right, .. } => {
            format!(
                "chop: move the cursor {}",
                if right { "right" } else { "left" }
            )
        }
        Action::BankNext => "next bank".into(),
        Action::SmcList { next: false } => "previous item in the main list".into(),
        Action::SmcList { next: true } => "next item in the main list".into(),
        Action::BankPrev => "previous bank".into(),
        Action::BankSelect(b) => format!("bank {}", b + 1),
        Action::MasterVolume(s) if s < 0 => "master volume down 1 dB".into(),
        Action::MasterVolume(_) => "master volume up 1 dB".into(),
        Action::PadTake => "take the selected pad; the next pad hit swaps them".into(),
        Action::PadCopy => "copy the selected pad; the next pad hit gets a copy".into(),
        Action::PadRename => "pads: name the selected pad".into(),
        Action::PadSelect(d) => format!("select pad {}", format!("{d:?}").to_lowercase()),
        Action::PadModeNext => "pad mode: one-shot / gate".into(),
        Action::PadPitchGateToggle => "Pitch Gate: on / off for sequenced pitched slices".into(),
        Action::PadEdit => "pads: edit the selected pad; Esc closes".into(),
        Action::PadEditOnly => "pads: open edit only; do not place or confirm".into(),
        Action::PadParamNext => "pads: the next parameter".into(),
        Action::PadParam(s) if s < 0 => "pad: the picked parameter down a step".into(),
        Action::PadParam(_) => "pad: the picked parameter up a step".into(),
        Action::PadMarkBank => "pads: mark bank; again unmarks it".into(),
        Action::PadMarkToggle => "pads: marking on / off; a pad hit marks or unmarks it".into(),
        Action::PadClear => {
            "pads: take the sound off the selected pad; in the edit, reset its settings".into()
        }
        Action::ScreenPads => "pads screen".into(),
        Action::ScreenPattern => "pattern overview".into(),
        Action::ScreenFx => "shared FX screen".into(),
        Action::ScreenSettings => "audio settings".into(),
        Action::ScreenFiles => "files screen".into(),
        Action::ScreenChop => "chop the selected pad (or file on F6)".into(),
        Action::ChopPlay => "chop: play from the cursor / stop".into(),
        Action::ChopPlayMode => "chop: play to the end / to the cut / the slice".into(),
        Action::ChopLoopToggle => "chop: Space loops the play until the next Space".into(),
        Action::ChopAsPadToggle => {
            "chop: play a slice as its pad: pitch, volume, envelope, filter".into()
        }
        Action::CursorJump { right } => format!(
            "chop: the cursor to the {} cut",
            if right { "next" } else { "previous" }
        ),
        Action::ChopZoom { zoom_in: true } => "chop: zoom the wave in".into(),
        Action::ChopZoom { zoom_in: false } => "chop: zoom the wave out".into(),
        Action::ChopRegionStart => "chop: the region starts at the cursor".into(),
        Action::ChopRegionEnd => "chop: the region ends at the cursor".into(),
        Action::ChopRegionClear => "chop: the region is the whole sample".into(),
        Action::ChopCutsClear => "chop: remove all cuts; hand cuts ask first".into(),
        Action::ChopTrimSilence => "chop: trim the silence at the start and the end".into(),
        Action::ChopSnapToggle => "chop: cursor in even steps / hit to hit / cut to cut".into(),
        Action::ChopNormalize => {
            "chop: the sound gain of the slice's pads puts the peak at −1 dB".into()
        }
        Action::ChopCut => "chop: cut at the cursor".into(),
        Action::ChopAutoCut => "chop: select By hits or Equal and cut with its last amount".into(),
        Action::ChopToPads => {
            "chop: place slices from one target hit; P4 opens a plan by hand".into()
        }
        Action::SettingsTabPrev => "previous settings tab".into(),
        Action::ChopParts => {
            "chop: equal parts 2, 4, 8, 16, 32; assigning: in order / by hand".into()
        }
        Action::ChopEqualParts => "chop: equal parts 2, 4, 8, 16, 32".into(),
        Action::ChopHits => "chop: by hits, one threshold step lower per press (−6…−30 dB)".into(),
        Action::ChopHitsBack => "chop: by hits, one threshold step back (to −6 dB)".into(),
        Action::ThresholdStep(step) if step < 0 => "chop: hit threshold down 1 dB".into(),
        Action::ThresholdStep(_) => "chop: hit threshold up 1 dB".into(),
        Action::ChopAssignOrder => "assign: in order / by hand".into(),
        Action::SliceBound { end, right, .. } => format!(
            "chop: the slice {} {}",
            if end { "end" } else { "start" },
            if right { "right" } else { "left" }
        ),
        Action::ParamNext => "the next parameter; assigning: in order / by hand".into(),
        Action::ParamPrev => "the previous parameter".into(),
        Action::PageNext => "the next page of the edit".into(),
        Action::PagePrev => "the previous page of the edit".into(),
        Action::PadPage(page) => format!(
            "pad edit: the {} page",
            super::pads::page_names()
                .get(usize::from(page))
                .copied()
                .unwrap_or("TONE")
        ),
        Action::EditValue { up, fine } => format!(
            "the picked value {}{}",
            if up { "up" } else { "down" },
            if fine { ", fine" } else { "" }
        ),
        Action::ChopCommit => "chop: assign mode; in it, apply the plan".into(),
        Action::ChopEdit => "chop: edit the selected slice; assigning: apply the plan".into(),
        Action::ChopEditOnly => "chop: open slice edit only when no plan is pending".into(),
        Action::ChopAssign => "chop: the assign mode by hand from slice 1".into(),
        Action::MarkerSelect(s) if s < 0 => "chop: previous slice".into(),
        Action::MarkerSelect(_) => "chop: next slice".into(),
        Action::MarkerNudge { right, fine } => format!(
            "chop: move the slice start {} {} ms",
            if right { "right" } else { "left" },
            if fine { NUDGE_FINE_MS } else { NUDGE_MS }
        ),
        Action::MarkerDelete => "chop: join the slice with the previous one".into(),
        Action::SliceEndDelete => "chop: join the slice with the next one".into(),
        Action::Undo => "undo the last change".into(),
        Action::Redo => "redo the last undone edit".into(),
        Action::FxMute => "mute or unmute the selected return".into(),
        Action::BrowserUp => "file up".into(),
        Action::BrowserDown => "file down".into(),
        Action::BrowserEnter => "open folder".into(),
        Action::BrowserParent => "parent folder".into(),
        Action::BrowserHold => "take file in hand / open folder".into(),
        Action::BrowserTakeOnly => {
            "files: take file or open folder; do not place or confirm".into()
        }
        Action::BrowserLoad => "the file loads onto the selected pad; a folder opens".into(),
        Action::BrowserPreviewToggle => "play the selected file: on / off".into(),
        Action::BrowserFilter => "filter the list by name".into(),
        Action::BrowserFavorite => "the selected folder: favorite on / off".into(),
        Action::HelpToggle => "this help".into(),
        Action::HelpPagePrev => "F1: previous key-table page".into(),
        Action::HelpPageNext => "F1: next key-table page".into(),
        Action::LearnToggle => "bind controller knobs and buttons to what the screen shows".into(),
        Action::ProjectPick => "open the project picker".into(),
        Action::PadsToggle => "hide the pad grid, the wave takes its place".into(),
        Action::Confirm => "confirm the open question or picker".into(),
        Action::Back => "back".into(),
        Action::Quit => "quit".into(),
        Action::SessionSave => "save the session now".into(),
        Action::Click => "test click".into(),
        Action::TransportToggle => "transport: play / stop".into(),
        Action::PlayContext => "start or continue transport, or start a stopped preview".into(),
        Action::StopContext => "pause transport or stop a preview; press again to reset".into(),
        Action::Panic => "stop all sound and keep the recording".into(),
        Action::MetronomeToggle => "metronome: on / off".into(),
        Action::TapTempo => "tap tempo in Pattern".into(),
        Action::TempoStep { up, fine } => format!(
            "tempo {} {} BPM",
            if up { "up" } else { "down" },
            if fine { "0.1" } else { "1" }
        ),
        Action::SettingsRow(_) => "select row".into(),
        Action::SettingsValue(_) => "change value".into(),
        Action::SettingsTab => "Switch tab: Audio / Input / MIDI / Paths".into(),
        Action::SettingsLearn => "MIDI tab: learn a control for the action".into(),
        Action::SettingsClear => "MIDI tab: clear the learned control".into(),
    }
}

type HelpRow = (Vec<(i8, String)>, String);

/// KEYS: the keys of the screen, then the keys of all screens, by task group (178).
pub(super) fn keys_tab(
    keymap: &Keymap,
    screen: Screen,
    overview: bool,
    kitty: bool,
) -> Vec<(String, String)> {
    key_rows(
        keymap.bindings(screen),
        screen,
        overview,
        kitty,
        false,
        |_, _| None,
    )
}

pub(super) fn key_rows(
    bindings: Vec<(String, Action)>,
    screen: Screen,
    overview: bool,
    kitty: bool,
    setup: bool,
    describe_mode: impl Fn(Action, &str) -> Option<&'static str>,
) -> Vec<(String, String)> {
    use super::help_tasks::{GROUPS, group, pattern_only, shared};
    // per section: setup, then the screen groups, then the shared groups;
    // rows of (keys with their place, text); pairs gather into one row
    let mut sections: Vec<Vec<HelpRow>> = vec![Vec::new(); 1 + 2 * GROUPS.len()];
    sections[1].push((
        vec![(0, "1-4 Q-R A-F Z-V".to_string())],
        "play pads; Shift = full velocity".to_string(),
    ));
    for (k, a) in bindings {
        if !overview && pattern_only(a) {
            continue;
        }
        let mode_text = describe_mode(a, &k);
        let section = if setup && mode_text.is_some() {
            &mut sections[0]
        } else {
            let part = if shared(a, overview) { GROUPS.len() } else { 0 };
            let index = GROUPS.iter().position(|(g, _)| *g == group(a)).unwrap_or(2);
            &mut sections[1 + part + index]
        };
        let (key, text) = match (mode_text, a) {
            (Some(text), _) => ((0, k), text.into()),
            (_, Action::RecordMic(_)) if !kitty => (
                (0, k),
                "record the microphone: toggle on / off (no key releases)".into(),
            ),
            (_, Action::PageNext | Action::PagePrev) if screen == Screen::Fx => {
                ((0, k), "select the next / previous shared FX block".into())
            }
            (_, Action::ParamNext | Action::ParamPrev) if screen == Screen::Fx => {
                ((0, k), "select the next / previous effect parameter".into())
            }
            // eight banks are one row
            (_, Action::BankSelect(0)) => ((0, format!("{k}…8")), "bank 1–8".to_string()),
            (_, Action::BankSelect(_)) => continue,
            (_, a) => match super::pair(a) {
                Some((text, place)) => ((place, k), text),
                None => ((0, k), describe(a)),
            },
        };
        match section.iter_mut().find(|(_, t)| *t == text) {
            Some((keys, _)) => keys.push(key),
            None => section.push((vec![key], text)),
        }
    }
    let sections = sections.into_iter().map(|rows| {
        rows.into_iter()
            .map(|(mut keys, text)| {
                keys.sort_by_key(|k| k.0);
                let keys: Vec<String> = keys.into_iter().map(|k| k.1).collect();
                (keys.join(" "), text)
            })
            .collect::<Vec<_>>()
    });
    let title = if overview { "PATTERN" } else { screen.title() };
    let names = std::iter::once("A1 SETUP".to_string())
        .chain(GROUPS.iter().map(|(_, name)| format!("{title} · {name}")))
        .chain(
            GROUPS
                .iter()
                .map(|(_, name)| format!("ALL SCREENS · {name}")),
        );
    let mut rows = Vec::new();
    for (name, section) in names.zip(sections) {
        if !section.is_empty() {
            rows.push((String::new(), name));
            rows.extend(section);
        }
    }
    // the mode line of a pad and the dots in the panel (55, 77)
    if matches!(screen, Screen::Pads | Screen::Files) {
        rows.push((String::new(), "GLYPHS ON A PAD".to_string()));
        for (glyph, text) in [
            (
                "✱",
                "more settings, see the panel: pitch, envelope, filter, drive or sends",
            ),
            (
                "mute N",
                "its group: a hit stops the other pads of the group",
            ),
            ("⇥", "gate: plays until the release stops it"),
            ("no mark", "one-shot: pressed, it goes on to the end"),
            (
                "●",
                "in the panel: a block with a change; changed values are bright",
            ),
        ] {
            rows.push((glyph.to_string(), text.to_string()));
        }
    }
    if !kitty {
        rows.push((String::new(), "NO KEY RELEASES".to_string()));
        rows.push((
            "gate pads".to_string(),
            "play one-shot: this terminal gives no key releases".to_string(),
        ));
        rows.push((
            "key releases".to_string(),
            "come in Ghostty, kitty, WezTerm and foot".to_string(),
        ));
    }
    rows
}

/// The F1 tabs, in Tab order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    /// THIS SCREEN: the task recipes (178).
    Tasks,
    /// KEYS: the keys by task group.
    Help,
    Messages,
    Controller,
}

pub(super) struct State {
    pub page: Page,
    pub controller: super::controller_map::State,
    /// The Controller tab of this frame, built with the keys of the frame.
    pub controller_view: Option<tui::Controller>,
    pub scroll: usize,
    pub keys_scroll: usize,
    pub caption: Option<String>,
    pub navigation: String,
    key_rows: usize,
    /// Text columns of the current page: two for KEYS on a wide terminal (178).
    columns: usize,
    pending_pages: Vec<bool>,
    pub size: (u16, u16),
    /// The selected recipe and the recipe with an open `more` line (178).
    pub recipe: usize,
    pub more: Option<usize>,
    /// THIS SCREEN keeps its own position; KEYS keeps `keys_scroll`.
    pub tasks_scroll: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: Page::Tasks,
            controller: Default::default(),
            controller_view: None,
            scroll: 0,
            keys_scroll: 0,
            caption: None,
            navigation: String::new(),
            key_rows: 0,
            columns: 1,
            pending_pages: Vec::new(),
            size: (80, 26),
            recipe: 0,
            more: None,
            tasks_scroll: 0,
        }
    }
}

impl State {
    pub fn messages(&self) -> bool {
        self.page == Page::Messages
    }

    /// The position of the open key or recipe page.
    pub fn page_scroll(&self) -> usize {
        if self.page == Page::Tasks {
            self.tasks_scroll
        } else {
            self.keys_scroll
        }
    }

    fn page_scroll_mut(&mut self) -> &mut usize {
        if self.page == Page::Tasks {
            &mut self.tasks_scroll
        } else {
            &mut self.keys_scroll
        }
    }
}

impl App {
    pub(super) fn toggle_help(&mut self) {
        self.help_open = !self.help_open;
        self.help_overlay.pending_pages.clear();
        if self.help_open {
            self.help_overlay.page = Page::Tasks;
            self.help_overlay.recipe = 0;
            self.help_overlay.more = None;
            self.help_overlay.tasks_scroll = 0;
            self.help_overlay.scroll = 0;
            self.help_overlay.keys_scroll = 0;
            self.help_overlay.key_rows = 0;
        }
    }

    pub(super) fn prepare_key_help(
        &mut self,
        keymap: &Keymap,
        rows: &[(String, String)],
        recording: Option<engine::capture::Snapshot>,
    ) {
        self.help_overlay.caption = self.help_recording_caption(recording);
        let width = self.help_overlay.size.0.saturating_sub(2);
        let tasks = self.help_overlay.page == Page::Tasks;
        let (lines, columns) = tui::help_key_layout(rows, width, tasks);
        self.help_overlay.key_rows = lines;
        self.help_overlay.columns = columns;
        if tasks {
            // Keep the selected recipe heading on the page.
            let heading = rows
                .iter()
                .position(|(key, text)| key.is_empty() && text.starts_with('▸'))
                .unwrap_or(0);
            let top = tui::help_key_layout(&rows[..heading], width, true).0;
            let height = tui::help_page_height(
                self.help_overlay.size.1,
                self.help_overlay.caption.is_some(),
            )
            .max(1);
            let scroll = &mut self.help_overlay.tasks_scroll;
            if top < *scroll {
                *scroll = top;
            } else if top >= *scroll + height {
                *scroll = top + 1 - height;
            }
        }
        let max = self.help_keys_max();
        let scroll = self.help_overlay.page_scroll_mut();
        *scroll = (*scroll).min(max);
        for next in std::mem::take(&mut self.help_overlay.pending_pages) {
            self.step_key_page(next);
        }
        self.help_overlay.scroll = self.help_overlay.scroll.min(self.help_scroll_max());
        let key = |action| {
            self.help_bindings(keymap, action)
                .into_iter()
                .next()
                .unwrap_or_else(|| "none".into())
        };
        self.help_overlay.navigation = format!(
            "{} / {} page",
            key(Action::HelpPagePrev),
            key(Action::HelpPageNext)
        );
        self.help_overlay.controller_view = (self.help_open
            && self.help_overlay.page == Page::Controller)
            .then(|| self.controller_view(keymap));
    }

    pub(super) fn setup_key_help(&self, keymap: &Keymap, kitty: bool) -> Vec<(String, String)> {
        let edit_actions = [
            Action::Back,
            Action::PatternControls,
            Action::ParamPrev,
            Action::ParamNext,
            Action::PatternParamPrev,
            Action::PatternParamNext,
            Action::EditValue {
                up: false,
                fine: false,
            },
            Action::EditValue {
                up: true,
                fine: false,
            },
            Action::PatternValueDec,
            Action::PatternValueInc,
        ];
        let mut bindings: Vec<_> = keymap
            .bindings(self.screen)
            .into_iter()
            .map(|(_, action)| action)
            .chain(edit_actions)
            .filter(|&action| {
                action != Action::PatternStepEdit && self.pattern_controls_own(action).is_some()
            })
            .flat_map(|action| {
                self.help_bindings(keymap, action)
                    .into_iter()
                    .map(move |key| (key, action))
            })
            .collect();
        bindings.sort_by(|a, b| a.0.cmp(&b.0));
        bindings.dedup();
        key_rows(
            bindings,
            self.screen,
            self.pattern_view.overview,
            kitty,
            true,
            |action, key| match action {
                Action::Back
                    if key == "Enter"
                        && self.pattern_panel == Some(super::pattern_record::CLEAR_ROW) =>
                {
                    Some("Ask to clear A1.")
                }
                Action::Back | Action::PatternControls => Some("Close A1 Setup."),
                Action::ParamNext
                | Action::ParamPrev
                | Action::PatternParamPrev
                | Action::PatternParamNext => Some("Select an A1 setting."),
                Action::EditValue { .. } | Action::PatternValueDec | Action::PatternValueInc => {
                    Some("Change the A1 setting.")
                }
                _ => None,
            },
        )
    }

    pub(super) fn settings_hint(&self) -> &'static str {
        if self.help_overlay.controller.editor.is_some() {
            return "Follow the current MIDI editor step above. Esc goes back.";
        }
        let smc = self.input_sources.last_is_smc();
        if self.path_picker.is_some() {
            return if smc {
                "LEFT/RIGHT browses. P4 picks this folder. P1 cancels."
            } else {
                "I/K selects. Left/Right browses. Enter uses this folder. Esc cancels."
            };
        }
        let row = smc && self.smc_settings_encoder("e1", &["settings.row"]);
        let value = smc
            && self.smc_settings_encoder("e2", &["settings.value_prev", "settings.value_next"])
            && self.settings_value_available();
        match self.settings_tab {
            0 if self.audio_device_row_unavailable() && row => {
                "Device choice needs JACK. E1 selects another row."
            }
            0 if self.audio_device_row_unavailable() => {
                "Device choice needs JACK. I/K selects another row."
            }
            0 if row && value => "E1 selects. E2 changes and saves the selected audio value.",
            0 if value => "E2 changes and saves the selected audio value.",
            0 if smc && !self.smc_knobs_ready() => {
                "Knobs unavailable. I/K selects. J/L changes and saves the value."
            }
            0 if smc => "See the saved knob roles. J/L changes and saves the value.",
            0 => "I/K selects. J/L changes and saves the selected audio value.",
            1 if smc => "Watch the latest MIDI input. LEFT and RIGHT switch tabs.",
            1 => "Watch the latest MIDI input. Tab switches to MIDI settings.",
            2 if row && value => "E1 selects a row. E2 changes a value or folds a group.",
            2 if value => "E2 changes a value or folds a group.",
            2 if row => "E1 selects a row. For bindings, open MIDI recovery on a work screen.",
            2 if smc && !self.smc_knobs_ready() => {
                "Knobs unavailable. I/K selects. J/L changes values."
            }
            2 if smc => "See the saved knob roles. J/L changes values or folds a group.",
            2 => "I/K selects a MIDI row. J/L opens a group or changes a value.",
            _ if smc => "Choose opens the folder picker for the selected path.",
            _ => "I/K selects a path. Enter opens the folder picker.",
        }
    }

    pub(super) fn settings_key_help(&self, keymap: &Keymap) -> Vec<(String, String)> {
        let mut rows = vec![(String::new(), "SETTINGS".into())];
        let add = |rows: &mut Vec<(String, String)>, actions: &[Action], text: &str| {
            let keys = actions
                .iter()
                .flat_map(|&action| self.help_bindings(keymap, action))
                .collect::<Vec<_>>();
            if !keys.is_empty() {
                rows.push((keys.join(" "), text.into()));
            }
        };
        let select = [Action::SettingsRow(-1), Action::SettingsRow(1)];
        let change = [Action::SettingsValue(-1), Action::SettingsValue(1)];
        let enter = [Action::SettingsLearn];
        if self.path_picker.is_some() {
            add(&mut rows, &select, "Select a subfolder.");
            add(
                &mut rows,
                &change,
                "Go to the parent folder or open the selected subfolder.",
            );
            add(
                &mut rows,
                &[Action::Confirm, Action::SettingsLearn],
                "Use the current folder.",
            );
            add(&mut rows, &[Action::Back], "Cancel the folder picker.");
            return rows;
        }
        match self.settings_tab {
            0 => {
                add(&mut rows, &select, "Select an audio row.");
                if self.audio_device_row_unavailable() {
                    rows.push((String::new(), "Device choice needs JACK.".into()));
                } else {
                    add(&mut rows, &change, "Change and save the audio value.");
                }
            }
            1 => rows.push((
                "MIDI input".into(),
                "Watch the connected devices and their latest events.".into(),
            )),
            2 => {
                add(&mut rows, &select, "Select a MIDI row.");
                add(
                    &mut rows,
                    &change,
                    "Open or close a group, or change the selected value.",
                );
                add(
                    &mut rows,
                    &enter,
                    "Open the row or save the pending MIDI binding.",
                );
                add(
                    &mut rows,
                    &[Action::SettingsClear],
                    "Ask to clear the learned control.",
                );
            }
            _ => {
                add(&mut rows, &select, "Select the projects or samples path.");
                add(&mut rows, &enter, "Open the folder picker.");
            }
        }
        add(
            &mut rows,
            &[Action::SettingsTab],
            &describe(Action::SettingsTab),
        );
        add(
            &mut rows,
            &[Action::ScreenPads, Action::ScreenSettings],
            "Return to Pads.",
        );
        add(
            &mut rows,
            &[Action::Back, Action::HelpToggle],
            "Close Help.",
        );
        rows
    }

    pub(super) fn help_bindings(&self, keymap: &Keymap, action: Action) -> Vec<String> {
        let edit = self.edit_keys() || self.pattern_panel.is_some();
        let mut keys = keymap.keys_for(self.screen, action);
        if edit {
            keys.extend(keymap.edit_keys_for(action));
        }
        keys.retain(|key| {
            // Explicit lookup takes config names, not the help's display glyphs.
            let chord = key
                .split('+')
                .map(|name| match name {
                    "↑" => "Up",
                    "↓" => "Down",
                    "←" => "Left",
                    "→" => "Right",
                    "PgUp" => "PageUp",
                    "PgDn" => "PageDown",
                    "Bksp" => "Backspace",
                    name => name,
                })
                .collect::<Vec<_>>()
                .join("+");
            keymap.binding_for(self.screen, edit, &chord) == Some(Some(action))
        });
        keys.sort();
        keys.dedup();
        keys
    }

    fn help_navigation_allowed(&self) -> bool {
        self.help_open
            && self.ask.is_none()
            && self.path_picker.is_none()
            && self.project_picker.is_none()
            && self.pad_naming.is_none()
            && !(self.screen == Screen::Files && self.browser.editing)
            && self.screen_learn.is_none()
            && self.learning.is_none()
            && self.midi_run.is_none()
    }

    fn help_keys_max(&self) -> usize {
        self.help_overlay.key_rows.saturating_sub(
            tui::help_page_height(
                self.help_overlay.size.1,
                self.help_overlay.caption.is_some(),
            ) * self.help_overlay.columns.max(1),
        )
    }

    pub(super) fn help_page(&mut self, next: bool) {
        if !self.help_navigation_allowed() || self.help_overlay.messages() {
            return;
        }
        if self.help_overlay.page == Page::Controller {
            self.controller_page(next);
            return;
        }
        if self.help_overlay.key_rows == 0 {
            self.help_overlay.pending_pages.push(next);
        } else {
            self.step_key_page(next);
        }
    }

    pub(super) fn help_panel_cell(&mut self, cell: u8) {
        use event::{KeyCode as K, KeyEvent, KeyModifiers as M};
        if !self.help_navigation_allowed() {
            return;
        }
        match cell {
            9 | 10 if matches!(self.help_overlay.page, Page::Help | Page::Tasks) => {
                self.help_page(cell == 10)
            }
            // P4 is Yes: it opens or closes the details of the recipe (178).
            16 if self.help_overlay.page == Page::Tasks => self.toggle_recipe_more(),
            9 | 10 => {
                let code = match (self.help_overlay.page, cell) {
                    (Page::Messages, 9) => K::PageUp,
                    (Page::Messages, _) => K::PageDown,
                    (_, 9) => K::Up,
                    _ => K::Down,
                };
                self.help_key(&KeyEvent::new(code, M::NONE));
            }
            _ => {}
        }
    }

    /// Up / Down or knob 1 select a recipe on THIS SCREEN (178).
    pub(super) fn select_recipe(&mut self, steps: i32) {
        let last = self.recipes().len().saturating_sub(1) as i64;
        let recipe = (self.help_overlay.recipe as i64 + i64::from(steps)).clamp(0, last);
        self.help_overlay.recipe = recipe as usize;
    }

    fn recipe_has_more(&self) -> bool {
        self.recipes()
            .get(self.help_overlay.recipe)
            .is_some_and(|recipe| !recipe.more.is_empty())
    }

    /// Enter or P4 opens or closes the `more` line of the selected recipe.
    pub(super) fn toggle_recipe_more(&mut self) {
        let index = self.help_overlay.recipe;
        if self
            .recipes()
            .get(index)
            .is_some_and(|r| !r.more.is_empty())
        {
            self.help_overlay.more = if self.help_overlay.more == Some(index) {
                None
            } else {
                Some(index)
            };
        }
    }

    /// LEFT and RIGHT select the Help tabs (134).
    pub(super) fn help_tab(&mut self, next: bool) {
        use event::{KeyCode as K, KeyEvent, KeyModifiers as M};
        if self.help_navigation_allowed() {
            let modifiers = if next { M::NONE } else { M::SHIFT };
            self.help_key(&KeyEvent::new(K::Tab, modifiers));
        }
    }

    fn step_key_page(&mut self, next: bool) {
        let current = self.help_overlay.page_scroll().min(self.help_keys_max());
        let step = tui::help_page_height(
            self.help_overlay.size.1,
            self.help_overlay.caption.is_some(),
        )
        .max(1)
            * self.help_overlay.columns.max(1);
        let max = self.help_keys_max();
        *self.help_overlay.page_scroll_mut() = if next {
            current.saturating_add(step).min(max)
        } else {
            current.saturating_sub(step)
        };
    }

    pub(super) fn resize_help_for_frame(
        &mut self,
        area: ratatui::layout::Rect,
        feedback: &tui::Feedback,
    ) {
        let area = if self.help_open {
            feedback.content_area(area)
        } else {
            area
        };
        self.resize_help(area.width, area.height);
    }

    pub(super) fn resize_help(&mut self, width: u16, height: u16) {
        self.help_overlay.size = (width, height);
        if self.help_open && self.help_overlay.messages() {
            self.help_overlay.scroll = self.help_overlay.scroll.min(self.help_scroll_max());
        }
    }

    fn help_scroll_max(&self) -> usize {
        let (width, height) = self.help_overlay.size;
        tui::message_lines(&self.message_history(), width.saturating_sub(2))
            .len()
            .saturating_sub(tui::help_page_height(
                height,
                self.help_overlay.caption.is_some(),
            ))
    }

    pub(super) fn help_key(&mut self, key: &event::KeyEvent) -> bool {
        use event::{KeyCode as K, KeyEventKind as Kind, KeyModifiers as M};
        if !self.help_navigation_allowed() || key.kind == Kind::Release {
            return false;
        }
        match (key.code, key.modifiers) {
            (code @ (K::Tab | K::BackTab), mods @ (M::NONE | M::SHIFT)) => {
                if key.kind == Kind::Press {
                    let back = code == K::BackTab || mods == M::SHIFT;
                    // THIS SCREEN, KEYS, CONTROLLER, MESSAGES (178).
                    self.help_overlay.page = match (self.help_overlay.page, back) {
                        (Page::Tasks, false) | (Page::Controller, true) => Page::Help,
                        (Page::Help, false) | (Page::Messages, true) => Page::Controller,
                        (Page::Controller, false) | (Page::Tasks, true) => Page::Messages,
                        (Page::Messages, false) | (Page::Help, true) => Page::Tasks,
                    };
                    if self.help_overlay.page == Page::Controller {
                        self.controller_start();
                    }
                    self.help_overlay.scroll = self.help_overlay.scroll.min(self.help_scroll_max());
                }
            }
            (code @ (K::Up | K::Down | K::Left | K::Right), M::NONE)
                if self.help_overlay.page == Page::Controller =>
            {
                let (dr, dc) = match code {
                    K::Up => (-1, 0),
                    K::Down => (1, 0),
                    K::Left => (0, -1),
                    _ => (0, 1),
                };
                self.controller_select(dr, dc);
            }
            (code @ (K::Up | K::Down), M::NONE) if self.help_overlay.page == Page::Tasks => {
                if key.kind == Kind::Press || key.kind == Kind::Repeat {
                    self.select_recipe(if code == K::Up { -1 } else { 1 });
                }
            }
            // Enter opens details only where a recipe has them; otherwise it keeps its
            // role behind help, as on the other tabs.
            (K::Enter, M::NONE)
                if self.help_overlay.page == Page::Tasks && self.recipe_has_more() =>
            {
                if key.kind == Kind::Press {
                    self.toggle_recipe_more();
                }
            }
            (K::F(1) | K::Esc, M::NONE) => {
                if key.kind == Kind::Press {
                    self.help_open = false;
                    self.help_overlay.pending_pages.clear();
                }
            }
            (code @ (K::Up | K::Down | K::PageUp | K::PageDown), M::NONE)
                if self.help_overlay.messages() =>
            {
                let step = if matches!(code, K::PageUp | K::PageDown) {
                    tui::help_page_height(
                        self.help_overlay.size.1,
                        self.help_overlay.caption.is_some(),
                    )
                    .max(1)
                } else {
                    1
                };
                let current = self.help_overlay.scroll.min(self.help_scroll_max());
                self.help_overlay.scroll = if matches!(code, K::Up | K::PageUp) {
                    current.saturating_sub(step)
                } else {
                    current.saturating_add(step).min(self.help_scroll_max())
                };
            }
            _ => return false,
        }
        true
    }
}
