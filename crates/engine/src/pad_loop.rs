//! Loop and reverse pads (235, 236).
//!
//! A voice counts `pos` in heard order from `pos0` to `end`. A reverse voice reads the
//! file frame mirrored inside its region, so the envelope, the end fade and the loop
//! seam work the same in both directions.

use crate::pad_shape::tail_frames;
use crate::{Engine, PadMode, Voice};

impl Voice {
    /// The file frame for a heard position.
    fn frame(&self, pos: usize) -> usize {
        if self.reverse { self.mirror - pos } else { pos }
    }

    fn sample_at(&self, left: &[f32], right: &[f32], pos: usize) -> [f32; 2] {
        let next = (pos + 1).min(self.end - 1);
        let (a, b) = (self.frame(pos), self.frame(next));
        let (s0, s1) = (left[a], left[b]);
        let (t0, t1) = (
            right.get(a).copied().unwrap_or(0.0),
            right.get(b).copied().unwrap_or(0.0),
        );
        let f = self.frac;
        [s0 + (s1 - s0) * f, t0 + (t1 - t0) * f]
    }

    /// The interpolated frame at the read position. Before the loop end, the loop start
    /// comes in with an equal-power crossfade.
    pub(super) fn read(&self, left: &[f32], right: &[f32]) -> [f32; 2] {
        let out = self.sample_at(left, right, self.pos);
        let xfade = self.xfade as usize;
        if !self.looped || xfade == 0 || self.pos + xfade < self.end {
            return out;
        }
        let into = self.pos + xfade - self.end;
        let start = self.sample_at(left, right, self.pos0 + into);
        let t = ((into as f32 + self.frac) / xfade as f32).clamp(0.0, 1.0);
        let (fade_in, fade_out) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
        [
            out[0] * fade_out + start[0] * fade_in,
            out[1] * fade_out + start[1] * fade_in,
        ]
    }
}

/// Past the loop end, a loop voice continues where the crossfade left the loop start.
pub(super) fn wrap(v: &Voice) -> usize {
    if v.looped && v.pos >= v.end {
        (v.pos0 + v.xfade as usize + (v.pos - v.end)).min(v.end - 1)
    } else {
        v.pos
    }
}

impl Engine {
    /// Loop, crossfade and direction of a new pad voice. A region shorter than two
    /// frames cannot loop.
    pub(super) fn shape_voice(&mut self, slot: usize) {
        let v = &mut self.voices[slot];
        let Some(pad) = v.pad else { return };
        let shape = self.pads[pad].shape;
        let length = v.end - v.pos0;
        v.reverse = shape.reverse && length > 0;
        v.mirror = v.pos0 + v.end.saturating_sub(1);
        v.looped = shape.looped && length >= 2;
        if v.looped {
            let ms = f32::from(shape.xfade_ms) * 0.001 * self.sample_rate;
            let xfade = (ms.round() as u32).max(tail_frames(self.sample_rate));
            v.xfade = xfade.min((length / 2) as u32);
        }
        // A reverse start can sit inside a loud part of the region.
        if v.reverse && v.attack == 0.0 && v.timed.is_none_or(|t| t.gain(0) >= 1.0) {
            v.fade_in = tail_frames(self.sample_rate);
            v.fade_in_total = v.fade_in;
        }
    }

    /// The mode the recorder and the pattern use: a loop pad plays a note with a length.
    pub(super) fn note_mode(&self, pad: usize) -> PadMode {
        if self.pads[pad].shape.looped {
            PadMode::Gate
        } else {
            self.pads[pad].mode
        }
    }

    pub(super) fn one_shot_loop(&self, pad: usize) -> bool {
        self.pads[pad].shape.looped && self.pads[pad].mode == PadMode::OneShot
    }

    /// A manual hit on a one-shot loop pad stops its manual loop through the release.
    /// Returns whether a loop stopped; then the hit starts nothing.
    pub(super) fn stop_manual_loop(&mut self, pad: usize) -> bool {
        if !self.one_shot_loop(pad) {
            return false;
        }
        let duration = self.pads[pad].release_frames;
        let tail = tail_frames(self.sample_rate);
        let mut stopped = false;
        for voice in &mut self.voices {
            if voice.sound.is_some()
                && voice.pad == Some(pad)
                && voice.looped
                && !voice.sequenced
                && !voice.rolled
                && voice.fade.is_none()
            {
                voice.start_gate_fade(duration, self.fade_len, tail);
                stopped = true;
            }
        }
        stopped
    }

    /// The key release of a one-shot loop pad keeps its recorded note open.
    pub(super) fn keeps_note_open(&self, pad: usize) -> bool {
        self.one_shot_loop(pad) && !self.capture.erasing()
    }

    /// A Roll on a loop pad ends through the pad release.
    pub(super) fn release_rolled_loop(&mut self, pad: usize) -> bool {
        if !self.pads[pad].shape.looped {
            return false;
        }
        let duration = self.pads[pad].release_frames;
        let tail = tail_frames(self.sample_rate);
        for voice in &mut self.voices {
            if voice.rolled && voice.sound.is_some() && voice.pad == Some(pad) {
                voice.start_gate_fade(duration, self.fade_len, tail);
            }
        }
        true
    }
}
