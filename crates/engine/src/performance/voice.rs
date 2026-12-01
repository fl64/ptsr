//! A temporary read window. Moving it never changes the pad's saved region.

use super::Window;
use crate::{Region, Sample};

#[derive(Default)]
pub(crate) struct Playback {
    source: Region,
    region: Region,
    position: f64,
    free: bool,
    last: [f32; 2],
    loop_last: [f32; 2],
    seam_from: [f32; 2],
    seam_left: u32,
    seam_total: u32,
    move_from: [f32; 2],
    move_left: u32,
    move_total: u32,
    sample_rate: f32,
}

impl Playback {
    pub(crate) fn new(source: Region, region: Region, free: bool, sample_rate: f32) -> Self {
        Self {
            source,
            region,
            position: region.start as f64,
            free,
            sample_rate,
            ..Self::default()
        }
    }

    pub(crate) fn free(&self) -> bool {
        self.free
    }

    pub(crate) fn update(&mut self, window: Window, frames: usize) {
        if !self.free {
            return;
        }
        let Some(region) = window.region(self.source, frames) else {
            return;
        };
        if region == self.region {
            return;
        }
        self.move_from = self.last;
        self.move_total = (self.sample_rate * 0.005).max(1.0) as u32;
        self.move_left = self.move_total;
        self.region = region;
        if self.position < region.start as f64 || self.position >= region.end as f64 {
            self.position = region.start as f64;
        }
    }

    pub(crate) fn position(&self) -> usize {
        self.position as usize
    }
    pub(crate) fn region(&self) -> Region {
        self.region
    }

    pub(crate) fn sample(&mut self, sound: &Sample) -> Option<[f32; 2]> {
        if self.position >= self.region.end as f64 {
            return None;
        }
        let at = (self.position as usize).min(self.region.end - 1);
        let next = (at + 1).min(self.region.end - 1);
        let frac = (self.position - at as f64) as f32;
        let l = sound.left[at] + (sound.left[next] - sound.left[at]) * frac;
        let right = sound.right.as_ref().unwrap_or(&sound.left);
        let r = right.get(at).copied().unwrap_or(0.0);
        let r = r + (right.get(next).copied().unwrap_or(0.0) - r) * frac;
        let mut sample = [l, r];
        if self.seam_left > 0 {
            let amount = 1.0 - self.seam_left as f32 / self.seam_total as f32;
            for (value, from) in sample.iter_mut().zip(self.seam_from) {
                *value = from + (*value - from) * amount;
            }
            self.seam_left -= 1;
        }
        self.loop_last = sample;
        if self.move_left > 0 {
            let amount = 1.0 - self.move_left as f32 / self.move_total as f32;
            for (value, from) in sample.iter_mut().zip(self.move_from) {
                *value = from + (*value - from) * amount;
            }
            self.move_left -= 1;
        }
        self.last = sample;
        Some(sample)
    }

    pub(crate) fn advance(&mut self, rate: f32) {
        self.position += f64::from(rate);
        if self.free && self.position >= self.region.end as f64 {
            let length = (self.region.end - self.region.start) as f64;
            self.position =
                self.region.start as f64 + (self.position - self.region.end as f64) % length;
            self.seam_from = self.loop_last;
            self.seam_total = ((length / f64::from(rate) / 4.0)
                .min(f64::from(self.sample_rate) * 0.002)
                .max(1.0)) as u32;
            self.seam_left = self.seam_total;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_seam_does_not_apply_boundary_smoothing_twice() {
        let sound = Sample::mono(
            (0..2400)
                .map(|i| (i as f32 * std::f32::consts::TAU * 190.0 / 48_000.0).sin() * 0.15)
                .collect(),
        );
        let mut voice = Playback::new(
            Region::WHOLE,
            Region {
                start: 0,
                end: 2400,
            },
            true,
            48_000.0,
        );
        let mut previous = 0.0;
        let mut state = (0.0, 0, 0, 0, 0);
        for frame in 0..64_000 {
            if frame % 2560 == 0 {
                voice.update(
                    Window {
                        start: 0.0,
                        end: 1.0 - 0.95 * frame as f32 / 64_000.0,
                    },
                    2400,
                );
            }
            let sample = voice.sample(&sound).unwrap()[0];
            assert!(
                (sample - previous).abs() < 0.025,
                "frame {frame}: {previous} -> {sample}; before {state:?}, after {:?}",
                (
                    voice.position,
                    voice.seam_left,
                    voice.seam_total,
                    voice.move_left,
                    voice.region.end
                )
            );
            previous = sample;
            state = (
                voice.position,
                voice.seam_left,
                voice.seam_total,
                voice.move_left,
                voice.region.end,
            );
            voice.advance(1.0);
        }
    }
}
