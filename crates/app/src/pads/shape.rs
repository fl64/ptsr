use engine::Command;
use engine::pad_shape::{
    CENT_LIMIT, HOLD_LIMIT_MS, HOLD_LOOP_LIMIT_MS, HOLD_NO_END, PAN_LIMIT, VELOCITY_LIMIT_DB,
    XFADE_LIMIT_MS,
};

use super::{ENV_FINE_MS, ENV_STEP_MS, Pads, Param};

pub(crate) const SHAPE_PARAMS: [Param; 8] = [
    Param::Pan,
    Param::FineTune,
    Param::Velocity,
    Param::Curve,
    Param::Hold,
    Param::Loop,
    Param::Xfade,
    Param::Reverse,
];

/// The hold value one step above the loop limit means `no end` (235).
const HOLD_NO_END_VALUE: i32 = HOLD_LOOP_LIMIT_MS as i32 + 1;
/// Above the old 2000 ms limit a loop hold steps in larger amounts.
const HOLD_LONG_STEP_MS: i32 = 250;
const HOLD_LONG_FINE_MS: i32 = 50;

impl Param {
    fn shape_range(self, looped: bool) -> (i32, i32) {
        match self {
            Self::Pan => (-i32::from(PAN_LIMIT), i32::from(PAN_LIMIT)),
            Self::FineTune => (-i32::from(CENT_LIMIT), i32::from(CENT_LIMIT)),
            Self::Velocity => (-1, i32::from(VELOCITY_LIMIT_DB)),
            Self::Hold if looped => (0, HOLD_NO_END_VALUE),
            Self::Hold => (0, i32::from(HOLD_LIMIT_MS)),
            Self::Xfade => (0, i32::from(XFADE_LIMIT_MS)),
            _ => (0, 1),
        }
    }

    /// Loop, reverse and the curve take the knob position as it is, not a relative step.
    fn absolute(self) -> bool {
        matches!(self, Self::Curve | Self::Loop | Self::Reverse)
    }
}

fn on_off(on: bool) -> String {
    if on { "on" } else { "off" }.into()
}

impl Pads {
    pub(crate) fn shape_text(&self, pad: usize, param: Param) -> String {
        let s = self.play_shape(pad);
        match param {
            Param::Pan => match s.pan {
                0 => "center".into(),
                n if n < 0 => format!("L {} %", n.unsigned_abs()),
                n => format!("R {n} %"),
            },
            Param::FineTune => format!("{:+} ct", s.cents),
            Param::Velocity => s
                .velocity_db
                .map_or("Linear".into(), |db| format!("{db} dB")),
            Param::Curve => if s.exponential {
                "exponential"
            } else {
                "linear"
            }
            .into(),
            Param::Hold if s.hold_ms == HOLD_NO_END => "no end".into(),
            Param::Hold => format!("{} ms", s.hold_ms),
            Param::Loop => on_off(s.looped),
            Param::Xfade => format!("{} ms", s.xfade_ms),
            Param::Reverse => on_off(s.reverse),
            _ => String::new(),
        }
    }

    /// The crossfade that plays: at least 2 ms and at most half of the region (235).
    pub(crate) fn xfade_heard_ms(&self, pad: usize, rate: u32) -> u16 {
        let set = self.play_shape(pad).xfade_ms.max(2);
        let Some(sound) = self.sound[pad].as_ref() else {
            return set;
        };
        let r = self.region[pad];
        let frames = r
            .end
            .min(sound.len())
            .saturating_sub(r.start.min(sound.len()));
        let half_ms = (frames / 2) as u64 * 1000 / u64::from(rate.max(1));
        set.min(half_ms.min(u64::from(u16::MAX)) as u16)
    }

    /// The cents have their own `fine` row on TONE (226), so pitch names only semitones.
    pub(crate) fn pitch_text(&self, pad: usize) -> String {
        format!("{:+} st", self.pitch[pad])
    }

    fn shape_value(&self, pad: usize, param: Param) -> i32 {
        let s = self.play_shape(pad);
        match param {
            Param::Pan => i32::from(s.pan),
            Param::FineTune => i32::from(s.cents),
            Param::Velocity => s.velocity_db.map_or(-1, i32::from),
            Param::Curve => i32::from(s.exponential),
            Param::Hold if s.hold_ms == HOLD_NO_END => HOLD_NO_END_VALUE,
            Param::Hold => i32::from(s.hold_ms),
            Param::Loop => i32::from(s.looped),
            Param::Xfade => i32::from(s.xfade_ms),
            Param::Reverse => i32::from(s.reverse),
            _ => 0,
        }
    }

    pub(crate) fn shape_pos(&self, pad: usize, param: Param) -> f32 {
        let (min, max) = param.shape_range(self.shape[pad].looped);
        let pos = (self.shape_value(pad, param) - min) as f32 / (max - min) as f32;
        if param == Param::Hold {
            pos.sqrt()
        } else {
            pos
        }
    }

    fn set_shape(&mut self, pad: usize, param: Param, value: i32) -> Option<Command> {
        let (min, max) = param.shape_range(self.shape[pad].looped);
        let value = value.clamp(min, max);
        if self.shape_value(pad, param) == value {
            return None;
        }
        let s = &mut self.shape[pad];
        match param {
            Param::Pan => s.pan = value as i8,
            Param::FineTune => s.cents = value as i8,
            Param::Velocity => s.velocity_db = Some(value as i8),
            Param::Curve => s.exponential = value != 0,
            Param::Hold if value == HOLD_NO_END_VALUE => s.hold_ms = HOLD_NO_END,
            Param::Hold => s.hold_ms = value as u16,
            Param::Loop => s.looped = value != 0,
            Param::Xfade => s.xfade_ms = value as u16,
            Param::Reverse => s.reverse = value != 0,
            _ => return None,
        }
        Some(self.shape_command(pad))
    }

    /// Alt+O and Alt+Comma (235, 236): the scope takes the opposite of the selected pad.
    pub(crate) fn toggle_shape(&mut self, param: Param) -> Vec<Command> {
        let value = 1 - self.shape_value(self.selected_abs(), param);
        self.scope_pads()
            .into_iter()
            .filter_map(|pad| self.set_shape(pad, param, value))
            .collect()
    }

    pub(crate) fn set_shape_pos(&mut self, param: Param, position: f32) -> Vec<Command> {
        let (min, max) = param.shape_range(self.shape[self.selected_abs()].looped);
        let pos = position.clamp(0.0, 1.0);
        let pos = if param == Param::Hold { pos * pos } else { pos };
        let value = min + (pos * (max - min) as f32).round() as i32;
        let delta = value - self.shape_value(self.selected_abs(), param);
        self.scope_pads()
            .into_iter()
            .filter_map(|pad| {
                let value = if param.absolute() {
                    value
                } else {
                    self.shape_value(pad, param) + delta
                };
                self.set_shape(pad, param, value)
            })
            .collect()
    }

    pub(super) fn step_shape(
        &mut self,
        pad: usize,
        param: Param,
        step: i8,
        fine: bool,
    ) -> Option<Command> {
        let long = self.shape[pad].looped && self.shape_value(pad, Param::Hold) >= 2000;
        let scale = match param {
            Param::FineTune if !fine => 5,
            Param::Hold if long && fine => HOLD_LONG_FINE_MS,
            Param::Hold if long => HOLD_LONG_STEP_MS,
            Param::Hold if fine => ENV_FINE_MS,
            Param::Hold => ENV_STEP_MS,
            Param::Xfade if !fine => 10,
            _ => 1,
        };
        self.set_shape(
            pad,
            param,
            self.shape_value(pad, param) + i32::from(step) * scale,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DisplayEnvelope {
    attack_ms: u16,
    decay_ms: u16,
    pub hold_ms: u16,
    pub exponential: bool,
    cents: i16,
}

impl DisplayEnvelope {
    pub(crate) fn timed(self) -> bool {
        self.exponential || self.hold_ms > 0
    }

    pub(super) fn duration(self, source_ms: f32) -> f32 {
        if self.timed() {
            source_ms / 2f32.powf(f32::from(self.cents) / 1200.0)
        } else {
            source_ms
        }
    }

    pub(super) fn curve(self, duration_ms: f32, width: usize) -> Vec<f32> {
        if !self.timed() {
            return crate::env_curve(duration_ms, self.attack_ms, self.decay_ms, width);
        }
        let attack = f32::from(self.attack_ms);
        let hold_end = attack + f32::from(self.hold_ms);
        let decay = f32::from(self.decay_ms);
        (0..width)
            .map(|col| {
                let at = (col as f32 + 0.5) * duration_ms / width as f32;
                if at < attack {
                    at / attack
                } else if at <= hold_end || decay == 0.0 {
                    1.0
                } else if !self.exponential {
                    (1.0 - (at - hold_end) / decay).max(0.0)
                } else {
                    let time = at - hold_end;
                    if time <= decay {
                        10f32.powf(-3.0 * time / decay)
                    } else {
                        0.001 * (1.0 - (time - decay) / 2.0).max(0.0)
                    }
                }
            })
            .collect()
    }
}

impl Pads {
    pub(crate) fn display_envelope(&self, abs: usize) -> DisplayEnvelope {
        let shape = self.shape[abs];
        DisplayEnvelope {
            attack_ms: self.attack_ms[abs],
            decay_ms: self.decay_ms[abs],
            hold_ms: shape.hold_ms,
            exponential: shape.exponential,
            cents: i16::from(self.pitch[abs]) * 100 + i16::from(shape.cents),
        }
    }
}
