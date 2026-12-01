//! Temporary held-pad playback. Input identities and storage stay bounded.

mod voice;

pub(crate) use voice::Playback;

use crate::{Engine, PADS, Region};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};

const MAX_HOLDS: usize = PADS * 2;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Allocate an identity on an input thread, before sending its command.
pub fn next_id() -> u64 {
    loop {
        let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if id != 0 {
            return id;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Method {
    Free,
    Eighth,
    #[default]
    Sixteenth,
    SixteenthTriplet,
    ThirtySecond,
    ThirtySecondTriplet,
}

impl Method {
    pub const ALL: [Self; 6] = [
        Self::Free,
        Self::Eighth,
        Self::Sixteenth,
        Self::SixteenthTriplet,
        Self::ThirtySecond,
        Self::ThirtySecondTriplet,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "FREE",
            Self::Eighth => "1/8",
            Self::Sixteenth => "1/16",
            Self::SixteenthTriplet => "1/16T",
            Self::ThirtySecond => "1/32",
            Self::ThirtySecondTriplet => "1/32T",
        }
    }

    pub fn ticks(self) -> Option<f64> {
        match self {
            Self::Free => None,
            Self::Eighth => Some(480.0),
            Self::Sixteenth => Some(240.0),
            Self::SixteenthTriplet => Some(160.0),
            Self::ThirtySecond => Some(120.0),
            Self::ThirtySecondTriplet => Some(80.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub start: f32,
    pub end: f32,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: 1.0,
        }
    }
}

impl Window {
    pub fn valid(self) -> bool {
        self.start.is_finite()
            && self.end.is_finite()
            && self.start >= 0.0
            && self.start < self.end
            && self.end <= 1.0
    }

    pub fn region(self, source: Region, frames: usize) -> Option<Region> {
        if !self.valid() {
            return None;
        }
        let end = source.end.min(frames);
        let start = source.start.min(end);
        let length = end.checked_sub(start).filter(|&n| n > 0)?;
        let a = start + (f64::from(self.start) * length as f64).floor() as usize;
        let a = a.min(end - 1);
        let b = start + (f64::from(self.end) * length as f64).ceil() as usize;
        Some(Region {
            start: a,
            end: b.clamp(a + 1, end),
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settings {
    pub method: Method,
    pub window: Window,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub session: u64,
    pub revision: u64,
    pub settings: Settings,
    pub held: [u64; 2],
    pub refused: u64,
}

impl Snapshot {
    pub fn contains(self, pad: usize) -> bool {
        pad < PADS && self.held[pad / 64] & (1 << (pad % 64)) != 0
    }
}

struct Hold {
    id: u64,
    pad: usize,
    velocity: f32,
    released: Arc<AtomicBool>,
    start: u64,
    end: Option<u64>,
    expires: Option<f64>,
    live: bool,
}

pub(crate) struct Press {
    pub session: u64,
    pub id: u64,
    pub pad: usize,
    pub velocity: f32,
    pub released: Arc<AtomicBool>,
    pub one_bar: bool,
}

#[derive(Clone, Copy, Default)]
struct Run {
    active: bool,
    velocity: f32,
    next: Option<f64>,
    last_frame: Option<u64>,
}

pub(crate) struct State {
    pub session: u64,
    revision: u64,
    settings: Settings,
    holds: Vec<Hold>,
    runs: [Run; PADS],
    frames: u64,
    ticks: f64,
    following: bool,
    refused: u64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            session: 0,
            revision: 0,
            settings: Settings::default(),
            holds: Vec::with_capacity(MAX_HOLDS),
            runs: [Run::default(); PADS],
            frames: 0,
            ticks: 0.0,
            following: false,
            refused: 0,
        }
    }
}

impl State {
    fn accepts(&self, session: u64, id: u64, pad: usize, velocity: f32) -> bool {
        session != 0
            && session == self.session
            && id != 0
            && pad < PADS
            && velocity.is_finite()
            && velocity > 0.0
            && self.holds.len() < MAX_HOLDS
            && !self.holds.iter().any(|h| h.id == id)
    }

    pub(crate) fn advance(&mut self, frames: usize, step: f64) {
        self.frames = self.frames.saturating_add(frames as u64);
        self.ticks += frames as f64 * step;
    }

    pub(crate) fn owns(&self, pad: usize) -> bool {
        self.runs[pad].active
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        let mut held = [0; 2];
        for hold in &self.holds {
            if hold.live && hold.start <= self.frames && !hold.released.load(SeqCst) {
                held[hold.pad / 64] |= 1 << (hold.pad % 64);
            }
        }
        Snapshot {
            session: self.session,
            revision: self.revision,
            settings: self.settings,
            held,
            refused: self.refused,
        }
    }

    pub(crate) fn window(&self) -> Window {
        self.settings.window
    }
}

fn boundary(ticks: f64, spacing: f64, step: f64, include: bool) -> f64 {
    if include {
        ((ticks - step * 0.5 - 1e-9) / spacing).ceil().max(0.0) * spacing
    } else {
        ((ticks + step * 0.5 + 1e-9) / spacing).floor().max(0.0) * spacing + spacing
    }
}

impl Engine {
    pub fn performance(&self) -> Snapshot {
        self.performance.snapshot()
    }

    pub(crate) fn performance_can_press(
        &self,
        session: u64,
        id: u64,
        pad: usize,
        velocity: f32,
        released: &AtomicBool,
    ) -> bool {
        (self.performance_accepts(session, id, pad, velocity) && !released.load(SeqCst))
            || self.garbage.as_ref().is_none_or(|g| g.slots() > 0)
    }

    fn performance_accepts(&self, session: u64, id: u64, pad: usize, velocity: f32) -> bool {
        self.performance.accepts(session, id, pad, velocity)
            && self.recording().phase == crate::capture::Phase::Idle
            && self.pads[pad].sound.as_ref().is_some_and(|s| {
                s.len().min(self.pads[pad].region.end) > self.pads[pad].region.start
            })
    }

    pub(crate) fn performance_session(&mut self, session: u64) {
        if session != 0 && self.recording().phase != crate::capture::Phase::Idle {
            self.performance.refused = self.performance.refused.saturating_add(1);
            return;
        }
        self.performance_cancel(None);
        self.performance.session = session;
        self.performance.revision = 0;
        self.performance.settings = Settings::default();
    }

    pub(crate) fn performance_settings(&mut self, session: u64, revision: u64, settings: Settings) {
        if session == 0 || session != self.performance.session || !settings.window.valid() {
            return;
        }
        let changed = self.performance.settings.method != settings.method;
        self.performance.settings = settings;
        self.performance.revision = revision;
        if changed {
            let ticks = self.performance_clock();
            let step = self.tick_step();
            for run in &mut self.performance.runs {
                run.next = settings
                    .method
                    .ticks()
                    .map(|spacing| boundary(ticks, spacing, step, false));
            }
            for voice in &mut self.voices {
                if voice.performance.is_some() && voice.sound.is_some() {
                    voice.shorten_fade(self.fade_len);
                }
            }
            if settings.method == Method::Free {
                for run in &mut self.performance.runs {
                    run.active = false;
                }
            }
        }
    }

    pub(crate) fn performance_press(&mut self, offset: usize, press: Press) {
        let Press {
            session,
            id,
            pad,
            velocity,
            released,
            one_bar,
        } = press;
        if !self.performance_accepts(session, id, pad, velocity) {
            self.performance.refused = self.performance.refused.saturating_add(1);
            super::retire(&mut self.garbage, released);
            return;
        }
        let live = !released.load(SeqCst);
        if !live {
            self.performance.refused = self.performance.refused.saturating_add(1);
            if self.garbage.as_ref().is_none_or(|g| g.slots() > 0) {
                super::retire(&mut self.garbage, released);
                return;
            }
        }
        // A release can follow queue admission. Keep its reference in the reserved
        // hold slot until the worker can retire it, even when it must stay silent.
        self.performance.holds.push(Hold {
            id,
            pad,
            velocity: velocity.min(1.0),
            released,
            start: self.performance.frames.saturating_add(offset as u64),
            end: None,
            expires: one_bar
                .then_some(self.performance.ticks + offset as f64 * self.tick_step() + 3840.0),
            live,
        });
    }

    pub(crate) fn performance_release(&mut self, offset: usize, id: u64) {
        if let Some(hold) = self.performance.holds.iter_mut().find(|h| h.id == id) {
            hold.end = Some(self.performance.frames.saturating_add(offset as u64));
        }
    }

    pub(crate) fn performance_cancel(&mut self, pad: Option<usize>) {
        for hold in &mut self.performance.holds {
            if pad.is_none_or(|pad| pad == hold.pad) {
                hold.live = false;
                hold.released.store(true, SeqCst);
            }
        }
        for (index, run) in self.performance.runs.iter_mut().enumerate() {
            if pad.is_none_or(|pad| pad == index) {
                *run = Run::default();
            }
        }
        self.performance_fade(pad);
    }

    fn performance_fade(&mut self, pad: Option<usize>) {
        for voice in &mut self.voices {
            if voice.performance.is_some() && pad.is_none_or(|pad| voice.pad == Some(pad)) {
                voice.shorten_fade(self.fade_len);
            }
        }
    }

    pub(crate) fn performance_poll(&mut self) {
        for hold in &mut self.performance.holds {
            if hold.released.load(SeqCst)
                || hold.end.is_some_and(|end| end <= self.performance.frames)
                || hold
                    .expires
                    .is_some_and(|end| end <= self.performance.ticks + 1e-9)
            {
                hold.live = false;
                hold.released.store(true, SeqCst);
            }
        }
        let mut index = 0;
        while index < self.performance.holds.len() {
            if !self.performance.holds[index].live
                && self.garbage.as_ref().is_none_or(|g| g.slots() > 0)
            {
                let hold = self.performance.holds.swap_remove(index);
                super::retire(&mut self.garbage, hold.released);
            } else {
                index += 1;
            }
        }
    }

    fn performance_clock(&self) -> f64 {
        if self.transport.state.playing {
            self.transport.state.ticks
        } else {
            self.performance.ticks
        }
    }

    fn performance_voice(&mut self, pad: usize, velocity: f32) {
        if !self.can_start_voice() {
            self.performance.refused = self.performance.refused.saturating_add(1);
            return;
        }
        let Some(sound) = self.pads[pad].sound.as_ref() else {
            return;
        };
        let source = self.pads[pad].region;
        let settings = self.performance.settings;
        let Some(region) = settings.window.region(source, sound.len()) else {
            return;
        };
        let Some(slot) = self.trigger_pad(pad, 0, velocity) else {
            return;
        };
        let voice = &mut self.voices[slot];
        voice.performance = Some(Playback::new(
            source,
            region,
            settings.method == Method::Free,
            self.sample_rate,
        ));
        voice.pos = region.start;
        voice.pos0 = region.start;
        voice.end = region.end;
        voice.seam_frames = self.fade_len;
        if settings.method == Method::Free {
            voice.timed = None;
            voice.attack = 0.0;
            voice.decay = 0.0;
            voice.env = 0.0;
        } else {
            voice.env = voice.timed.map_or_else(
                || super::initial_env(voice.attack, voice.decay, region.end - region.start),
                |envelope| envelope.gain(0),
            );
        }
    }

    pub(crate) fn performance_due(&mut self) {
        if self.performance.session == 0 && self.performance.holds.is_empty() {
            return;
        }
        self.performance_poll();
        let mut active = [None; PADS];
        for hold in &self.performance.holds {
            if hold.live && hold.start <= self.performance.frames && active[hold.pad].is_none() {
                active[hold.pad] = Some(hold.velocity);
            }
        }
        let ticks = self.performance_clock();
        let step = self.tick_step();
        let spacing = self.performance.settings.method.ticks();
        if self.performance.following != self.transport.state.playing {
            self.performance.following = self.transport.state.playing;
            for run in &mut self.performance.runs {
                run.next = spacing.map(|s| boundary(ticks, s, step, true));
            }
        }
        for (pad, velocity) in active.into_iter().enumerate() {
            let before = self.performance.runs[pad].active;
            let Some(velocity) = velocity else {
                if before {
                    self.performance.runs[pad] = Run::default();
                    self.performance_fade(Some(pad));
                }
                continue;
            };
            if !before {
                // A roll sounds at the press. A boundary closer than half a division
                // would flam with it, so the grid takes over one boundary later.
                self.performance.runs[pad] = Run {
                    active: true,
                    velocity,
                    next: spacing.map(|s| {
                        let next = boundary(ticks, s, step, true);
                        if next - ticks < s * 0.5 {
                            next + s
                        } else {
                            next
                        }
                    }),
                    last_frame: Some(self.performance.frames),
                };
                self.performance_voice(pad, velocity);
                continue;
            }
            let run = self.performance.runs[pad];
            let due = spacing.is_some()
                && run
                    .next
                    .is_some_and(|next| next <= ticks + step * 0.5 + 1e-9);
            if due {
                if run.last_frame != Some(self.performance.frames) {
                    self.performance_voice(pad, run.velocity);
                    self.performance.runs[pad].last_frame = Some(self.performance.frames);
                }
                self.performance.runs[pad].next = spacing.map(|s| run.next.unwrap_or(ticks) + s);
            }
        }
    }

    pub(crate) fn performance_span(&self, remaining: usize) -> usize {
        if self.performance.holds.is_empty() {
            return remaining;
        }
        let mut span = remaining;
        for hold in &self.performance.holds {
            if !hold.live {
                continue;
            }
            for frame in [Some(hold.start), hold.end].into_iter().flatten() {
                if frame > self.performance.frames {
                    span = span.min((frame - self.performance.frames) as usize);
                }
            }
            if let Some(end) = hold.expires {
                let frames = ((end - self.performance.ticks) / self.tick_step() - 0.5)
                    .ceil()
                    .max(1.0) as usize;
                span = span.min(frames);
            }
        }
        let ticks = self.performance_clock();
        for run in &self.performance.runs {
            if run.active
                && let Some(next) = run.next
            {
                let frames = ((next - ticks - 1e-9) / self.tick_step() - 0.5)
                    .ceil()
                    .max(1.0) as usize;
                span = span.min(frames);
            }
        }
        span.max(1)
    }
}

#[derive(Default)]
pub(crate) struct Published {
    sequence: AtomicU64,
    epoch: AtomicU64,
    session: AtomicU64,
    revision: AtomicU64,
    method: AtomicU32,
    start: AtomicU32,
    end: AtomicU32,
    held: [AtomicU64; 2],
    refused: AtomicU64,
}

impl Published {
    pub(crate) fn record(&self, state: Snapshot, epoch: u64) {
        self.sequence.fetch_add(1, SeqCst);
        self.epoch.store(epoch, SeqCst);
        self.session.store(state.session, SeqCst);
        self.revision.store(state.revision, SeqCst);
        self.method.store(state.settings.method as u32, SeqCst);
        self.start
            .store(state.settings.window.start.to_bits(), SeqCst);
        self.end.store(state.settings.window.end.to_bits(), SeqCst);
        for (field, value) in self.held.iter().zip(state.held) {
            field.store(value, SeqCst);
        }
        self.refused.store(state.refused, SeqCst);
        self.sequence.fetch_add(1, SeqCst);
    }

    pub(crate) fn read(&self, epoch: u64) -> Option<Snapshot> {
        let sequence = self.sequence.load(SeqCst);
        if sequence & 1 != 0 || self.epoch.load(SeqCst) != epoch {
            return None;
        }
        let method = Method::ALL
            .get(self.method.load(SeqCst) as usize)
            .copied()?;
        let state = Snapshot {
            session: self.session.load(SeqCst),
            revision: self.revision.load(SeqCst),
            settings: Settings {
                method,
                window: Window {
                    start: f32::from_bits(self.start.load(SeqCst)),
                    end: f32::from_bits(self.end.load(SeqCst)),
                },
            },
            held: self.held.each_ref().map(|field| field.load(SeqCst)),
            refused: self.refused.load(SeqCst),
        };
        (self.sequence.load(SeqCst) == sequence).then_some(state)
    }
}
