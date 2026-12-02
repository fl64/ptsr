//! Roll: the rate control and input ownership. Saved pads do not change here.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

use engine::performance::{Method, Settings, Snapshot, next_id};
use input::midi::Param;

use crate::{Action, App, HeldPads, Instant, Keymap, Level, PADS_PER_BANK, Screen, event, midi};

const TARGET: u64 = u64::MAX - 18;

struct KeyHold {
    abs: usize,
    released: Arc<AtomicBool>,
}

pub(super) struct State {
    session: u64,
    epoch: u64,
    revision: u64,
    settings: Settings,
    accepted: bool,
    refused: u64,
    keyboard_releases: bool,
    keys: [Option<KeyHold>; PADS_PER_BANK],
    /// Controller holds that light a pad until their release arrives.
    lit: Vec<(usize, Arc<AtomicBool>)>,
    held: [u64; 2],
}

impl Default for State {
    fn default() -> Self {
        Self {
            session: 0,
            epoch: 0,
            revision: 0,
            settings: Settings::default(),
            accepted: false,
            refused: 0,
            keyboard_releases: true,
            keys: std::array::from_fn(|_| None),
            lit: Vec::new(),
            held: [0; 2],
        }
    }
}

impl State {
    fn close(&mut self) {
        for hold in self.keys.iter().flatten() {
            hold.released.store(true, SeqCst);
        }
        self.session = 0;
        self.revision = 0;
        self.settings = Settings::default();
        self.accepted = false;
        self.held = [0; 2];
    }
}

impl super::State {
    pub(crate) fn performance_session_for_exit(&self) -> u64 {
        self.performance.session
    }
}

impl App {
    pub(crate) fn performance_session(&self) -> u64 {
        let state = &self.transport.performance;
        if self.screen == Screen::Pads
            && self
                .audio
                .as_ref()
                .is_some_and(|audio| audio.project.epoch.load(SeqCst) == state.epoch)
        {
            state.session
        } else {
            0
        }
    }

    pub(crate) fn performance_active(&self) -> bool {
        self.performance_session() != 0
    }

    /// Marking pauses Roll: pad hits mark and sound once, the rate stays (229).
    pub(crate) fn performance_rolls(&self) -> bool {
        self.performance_active() && !self.pads.marking
    }

    /// The session that pad hits use; 0 while marking pauses Roll.
    pub(crate) fn performance_route(&self) -> u64 {
        if self.pads.marking {
            0
        } else {
            self.performance_session()
        }
    }

    /// Marking starts: the held rolls end, so no pad keeps repeating under the marks.
    pub(crate) fn release_performance_holds(&mut self) {
        let state = &mut self.transport.performance;
        let mut pads: Vec<usize> = Vec::new();
        for hold in state.keys.iter_mut().filter_map(Option::take) {
            hold.released.store(true, SeqCst);
            pads.push(hold.abs);
        }
        for (pad, released) in std::mem::take(&mut state.lit) {
            released.store(true, SeqCst);
            pads.push(pad);
        }
        for pad in pads {
            self.pads.release(pad);
        }
    }

    pub(crate) fn performance_snapshot(&self) -> Snapshot {
        let state = &self.transport.performance;
        Snapshot {
            session: self.performance_session(),
            revision: state.revision,
            settings: state.settings,
            held: state.held,
            refused: state.refused,
        }
    }

    pub(crate) fn performance_fallback(&self) -> bool {
        self.performance_active() && !self.transport.performance.keyboard_releases
    }

    /// Pad modes that take the pad hits. Roll owns the hits, so they wait for Roll off.
    /// Marking only pauses Roll (229).
    pub(crate) fn starts_pad_mode(action: Action) -> bool {
        matches!(
            action,
            Action::PadCopy | Action::PadTake | Action::PatternStepEdit | Action::PatternErase
        )
    }

    pub(crate) fn performance_notice(&mut self, text: &str) {
        self.post_notice(Level::Info, (text.into(), Instant::now()));
    }

    pub(crate) fn toggle_performance(&mut self) {
        if self.performance_active() {
            self.end_performance();
            return;
        }
        if self.screen != Screen::Pads || self.transport_input_blocked() || self.help_open {
            return;
        }
        if self.edit
            || self.pattern_view.edit
            || self.pattern_panel.is_some()
            || self.erase_pads
            || self.pads.marking
            || !self.pads.marked.is_empty()
            || self.pattern_erasing()
            || self.copy_in_hand.is_some()
            || self.pad_in_hand.is_some()
            || self.browser.in_hand.is_some()
        {
            self.performance_notice("Roll blocked: leave the current mode first.");
            return;
        }
        let Some(audio) = self.audio_alive() else {
            self.performance_notice("Roll unavailable: audio is not ready.");
            return;
        };
        let epoch = audio.project.epoch.load(SeqCst);
        let refused = audio.stats.performance(epoch).map_or(0, |s| s.refused);
        let session = next_id();
        if !self.try_send(engine::Command::PerformanceSession { session }) {
            self.performance_notice("Roll not started: wait for audio, then try again.");
            return;
        }
        let state = &mut self.transport.performance;
        state.session = session;
        state.epoch = epoch;
        state.revision = 0;
        state.settings = Settings::default();
        state.accepted = false;
        state.refused = refused;
        self.takeover.reset_target(TARGET);
        self.performance_notice("Roll on: hold pads, knob 7 sets the rate.");
    }

    pub(crate) fn end_performance(&mut self) {
        // Close first: a send flushes audio feedback, which must see Roll already off.
        let open = self.transport.performance.session != 0;
        self.close_performance();
        if open {
            self.send(engine::Command::PerformanceSession { session: 0 });
        }
        self.performance_notice("roll off · original sounds stay");
    }

    /// Every hold ends with the mode, so no pad stays lit.
    fn close_performance(&mut self) {
        for hold in self.transport.performance.keys.iter().flatten() {
            self.pads.release(hold.abs);
        }
        for (pad, _) in std::mem::take(&mut self.transport.performance.lit) {
            self.pads.release(pad);
        }
        self.transport.performance.close();
    }

    pub(crate) fn finish_performance_feedback(&mut self) {
        self.dim_released_controller_pads();
        // Roll belongs to Pads and Pattern. Another screen ends it.
        if self.transport.performance.session != 0 && self.screen != Screen::Pads {
            self.end_performance();
            return;
        }
        let Some(audio) = self.audio.as_ref() else {
            return;
        };
        let epoch = audio.project.epoch.load(SeqCst);
        let state = &mut self.transport.performance;
        if state.session == 0 {
            return;
        }
        if state.epoch != epoch {
            self.close_performance();
            return;
        }
        let Some(snapshot) = audio.stats.performance(epoch) else {
            return;
        };
        if snapshot.session != state.session {
            if state.accepted || snapshot.refused > state.refused {
                self.close_performance();
                self.performance_notice("Roll ended: audio did not accept it.");
            }
            return;
        }
        state.accepted = true;
        state.held = snapshot.held;
        state.refused = snapshot.refused;
        if snapshot.revision == state.revision {
            state.settings = snapshot.settings;
        }
    }

    /// A controller release reaches the audio thread directly. The light follows it here.
    fn dim_released_controller_pads(&mut self) {
        let state = &mut self.transport.performance;
        let (done, live): (Vec<_>, Vec<_>) = std::mem::take(&mut state.lit)
            .into_iter()
            .partition(|(_, released)| released.load(SeqCst));
        state.lit = live;
        for (pad, _) in done {
            let state = &self.transport.performance;
            let still = state.lit.iter().any(|(other, _)| *other == pad)
                || state
                    .keys
                    .iter()
                    .flatten()
                    .any(|hold| hold.abs == pad && !hold.released.load(SeqCst));
            if !still {
                self.pads.release(pad);
            }
        }
    }

    fn performance_controls_available(&self) -> bool {
        self.performance_rolls() && !self.transport_input_blocked() && !self.help_open
    }

    fn send_performance_settings(&mut self, settings: Settings) {
        let revision = self.transport.performance.revision.saturating_add(1);
        if self.try_send(engine::Command::PerformanceSettings {
            session: self.performance_session(),
            revision,
            settings,
        }) {
            self.transport.performance.revision = revision;
            self.transport.performance.settings = settings;
        }
    }

    pub(crate) fn performance_step(&mut self, param: Param, steps: i32) {
        if !self.performance_controls_available() {
            return;
        }
        if param != Param::RepeatMethod {
            return;
        }
        let mut settings = self.transport.performance.settings;
        let last = Method::ALL.len() as i64 - 1;
        let at = Method::ALL
            .iter()
            .position(|&m| m == settings.method)
            .unwrap_or(1);
        settings.method = Method::ALL[(at as i64 + i64::from(steps)).clamp(0, last) as usize];
        self.send_performance_settings(settings);
    }

    pub(crate) fn performance_knob(
        &mut self,
        port: &str,
        control: &str,
        param: Param,
        value: f32,
        takeover: bool,
    ) {
        if !self.performance_controls_available() || !value.is_finite() {
            return;
        }
        if param != Param::RepeatMethod {
            return;
        }
        let mut settings = self.transport.performance.settings;
        let last = (Method::ALL.len() - 1) as f32;
        let current = settings.method as u8 as f32 / last;
        let value = if takeover {
            self.takeover.apply(port, control, TARGET, value, current)
        } else {
            Ok(value)
        };
        let Ok(value) = value else {
            self.performance_notice("Roll: move the knob toward the current rate.");
            return;
        };
        settings.method = Method::ALL[(value.clamp(0.0, 1.0) * last).round() as usize];
        self.send_performance_settings(settings);
    }

    pub(crate) fn performance_keyboard_press(&mut self, pad: usize, velocity: f32) {
        if !self.performance_controls_available() || pad >= PADS_PER_BANK {
            return;
        }
        if self.transport.performance.keys[pad]
            .as_ref()
            .is_some_and(|h| !h.released.load(SeqCst))
        {
            return;
        }
        let released = Arc::new(AtomicBool::new(false));
        let abs = self.pads.bank * PADS_PER_BANK + pad;
        let command = engine::Command::PerformancePress {
            session: self.performance_session(),
            id: next_id(),
            pad: abs,
            velocity,
            released: released.clone(),
            one_bar: !self.transport.performance.keyboard_releases,
        };
        if self.try_send(command) {
            self.transport.performance.keys[pad] = Some(KeyHold { abs, released });
            self.pads.hit(abs);
            // Without key releases nothing would turn the light off.
            if !self.transport.performance.keyboard_releases {
                self.pads.release(abs);
            }
            self.meters.hit(Instant::now());
            self.splash = false;
        }
    }

    pub(crate) fn performance_key_release(
        &mut self,
        keymap: &Keymap,
        key: &event::KeyEvent,
        kitty: bool,
        held: &mut HeldPads,
    ) -> bool {
        self.transport.performance.keyboard_releases = kitty;
        if key.kind != event::KeyEventKind::Release {
            return false;
        }
        let mut plain = *key;
        plain.modifiers = event::KeyModifiers::empty();
        let Some(Action::PadRelease { pad }) = keymap.resolve_in(Screen::Pads, false, &plain)
        else {
            return false;
        };
        let Some(hold) = self.transport.performance.keys[pad].take() else {
            return false;
        };
        hold.released.store(true, SeqCst);
        self.pads.release(hold.abs);
        held.filter(Action::PadRelease { pad });
        true
    }

    pub(crate) fn performance_midi_hit(
        &mut self,
        abs: usize,
        velocity: f32,
        sound: midi::PadSound,
        released: Option<Arc<AtomicBool>>,
    ) {
        if self.ask.is_some()
            || self.screen_learn.is_some()
            || self.learning.is_some()
            || self.midi_run.is_some()
        {
            return;
        }
        let pad = if matches!(sound, midi::PadSound::UiUnattempted { deferred: true }) {
            self.pads.bank * PADS_PER_BANK + abs % PADS_PER_BANK
        } else {
            abs
        };
        if matches!(sound, midi::PadSound::UiUnattempted { .. }) {
            let Some(released) = released else { return };
            if !self.try_send(engine::Command::PerformancePress {
                session: self.performance_session(),
                id: next_id(),
                pad,
                velocity,
                released: released.clone(),
                one_bar: false,
            }) {
                return;
            }
            self.transport.performance.lit.push((pad, released));
        }
        if sound != midi::PadSound::DirectRejected {
            self.pads.hit(pad);
            self.meters.hit(Instant::now());
            self.splash = false;
        }
    }
}
