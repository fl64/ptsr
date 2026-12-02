//! The mode line (134, 138): the mode, the item in hand, the next step and the way out, in the
//! words of the last input device. The way out is always the last part, so the narrow line
//! keeps it.

use super::{App, PADS_PER_BANK, audio, chop, pad_name};
use engine::capture::Phase;
use std::time::Instant;

impl App {
    pub(super) fn mode_line(&self, now: Instant) -> Option<String> {
        let smc = self.input_sources.last_is_smc();
        if matches!(self.ask, Some(super::Ask::ExitRecovery { .. })) {
            return Some(if smc {
                "ASK · P4 retry save · P1 back".into()
            } else {
                "ASK · Enter retry save · Esc back".into()
            });
        }
        if matches!(self.ask, Some(super::Ask::SmcRecovery(..))) {
            return Some(if smc {
                "MIDI · P5 edit · P4 reset · P1 keep".into()
            } else {
                "MIDI recovery · Enter reset · Esc keep".into()
            });
        }
        if matches!(self.ask, Some(super::Ask::SmcEdit(..))) {
            return Some("MIDI editor · P4 confirm · P1 keep".into());
        }
        if let Some(ask) = &self.ask {
            return Some(if smc && ask.changes_midi_binding() {
                "ASK · Enter yes · pad 1 no".into()
            } else if smc {
                "ASK · pad 4 yes · pad 1 no".into()
            } else {
                "ASK · Enter yes · Esc no".into()
            });
        }
        if self.help_overlay.controller.editor.is_some() {
            return None;
        }
        if self.screen_learn.is_some() || self.learning.is_some() || self.midi_run.is_some() {
            let step = if self.midi_binding_pending() {
                "Enter saves"
            } else {
                "touch a control"
            };
            let dismiss = if smc { "pad 1 cancel" } else { "Esc leave" };
            return Some(format!("LEARN · {step} · {dismiss}"));
        }
        if smc && self.panel.panic_armed(now) {
            let hold = self.smc_panel_hold_available();
            let output = self
                .recording
                .is_some_and(|(source, _)| source == audio::SOURCE_OUTPUT);
            return Some(
                match (output, hold) {
                    (true, true) => "STOP all sound + save · PAD BANK up: no",
                    (true, false) => "STOP all sound + save · P1: no",
                    (false, true) => "STOP again · release PAD BANK to cancel",
                    (false, false) => "STOP again · pad 1 back to cancel",
                }
                .into(),
            );
        }
        if let Some((source, at)) = self.recording {
            let seconds = now.saturating_duration_since(at).as_secs();
            return Some(if source == audio::SOURCE_OUTPUT {
                format!(
                    "● REC OUTPUT {}:{:02} · {}",
                    seconds / 60,
                    seconds % 60,
                    self.output_stop_words(smc)
                )
            } else {
                let stop = if smc {
                    self.smc_pad_cell_hint(input::Action::RecordMic(true))
                        .map_or_else(
                            || "release RECORD".into(),
                            |control| format!("{control} stop"),
                        )
                } else {
                    "release the key".into()
                };
                format!("● REC MIC 0:{seconds:02} · stop: {stop}")
            });
        }
        let menu_back = || self.panel_target_return_hint();
        if self.performance_active() {
            // Roll is a play toggle: P7 ends it, P1 keeps the screens view.
            let close = if !smc {
                "Esc roll off"
            } else if self.smc_panel_hold_available() {
                "PAD BANK + 7 roll off"
            } else if self.panel.visible() {
                "PAD BANK: pads · P7 roll off"
            } else {
                "PAD BANK · P7 roll off"
            };
            let step = if !smc && self.performance_fallback() {
                "1 bar per key"
            } else {
                "hold / release pads"
            };
            return Some(format!(
                "ROLL {} · {step} · {close}",
                self.performance_snapshot().settings.method.label()
            ));
        }
        if self.screen == input::Screen::Chop
            && let (Some(plan), Some(chop)) = (&self.plan, &self.chop)
        {
            let by_hand = matches!(plan, chop::Plan::ByHand(_));
            let controls = if by_hand && self.panel.target_menu.is_some() {
                if smc {
                    menu_back()
                } else {
                    "Esc back to targets"
                }
            } else if by_hand {
                // each hit is already on its pad: there is nothing to apply (222)
                if smc { "P1 place off" } else { "Esc place off" }
            } else if self.panel.to_pads && smc {
                if self.panel.visible() {
                    "P4 by hand · P1 cancel"
                } else {
                    "PAD BANK + 4 by hand · PAD BANK + 1 cancel"
                }
            } else if !smc {
                if self.panel.target_menu.is_some() {
                    "Esc back to targets"
                } else {
                    "Enter apply · Esc cancel"
                }
            } else if self.panel.visible() {
                if self.panel.target_menu.is_some() {
                    menu_back()
                } else {
                    "P4 apply · P1 cancel"
                }
            } else if self.smc_panel_hold_available() {
                "PAD BANK + 4 apply · PAD BANK + 1 cancel"
            } else {
                "Pad B2: P4×2 apply, P1×2 cancel"
            };
            return Some(assign_line(plan, chop, controls));
        }
        let place = |what: String| {
            let cancel = if !smc {
                if self.panel.target_menu.is_some() {
                    "Esc back to targets"
                } else {
                    "Esc cancel"
                }
            } else if self.panel.visible() {
                if self.panel.target_menu.is_some() {
                    menu_back()
                } else {
                    "P1 cancel"
                }
            } else if self.smc_panel_hold_available() {
                "PAD BANK + 1 cancel"
            } else {
                "Pad bank 2 · P1 twice cancels"
            };
            Some(format!("{what} · hit a pad · {cancel}"))
        };
        if self.erase_pads || self.pattern_erasing() {
            let off = self.panel_close_words(smc, "Open panel, P1 erase off");
            return Some(format!("ERASE A1 · hit a pad to erase its hits · {off}"));
        }
        if let Some(line) = self.a1_pass_line(smc) {
            return Some(line);
        }
        if let Some(path) = &self.browser.in_hand {
            return place(format!("IN HAND {}", super::file_name(path)));
        }
        if let Some((source, _)) = &self.copy_in_hand {
            return place(format!(
                "COPY {} {}",
                pad_name(&self.pads, *source),
                bank_pad(*source)
            ));
        }
        if let Some(source) = self.pad_in_hand {
            return place(format!("SWAP pad {}", tui::pads::pad_tag(source)));
        }
        let close = self.panel_close_words(smc, "Pad bank 2 · P1 twice to close");
        if self.edit && self.screen == input::Screen::Pads {
            let (page, _) = self.pads.page();
            // with the panel shown LEFT and RIGHT turn its views (127)
            let arrows = match (smc, self.panel.visible()) {
                (true, true) => "LEFT RIGHT view",
                (true, false) => "LEFT RIGHT page",
                (false, _) => "Tab page",
            };
            return Some(format!(
                "EDIT pad {} · {page} · {arrows} · {close}",
                tui::pads::pad_tag(self.pads.selected)
            ));
        }
        if self.edit
            && self.screen == input::Screen::Chop
            && let Some(chop) = &self.chop
        {
            return Some(format!(
                "EDIT slice {} · BOUNDS · {close}",
                chop.selected + 1
            ));
        }
        if self.pattern_view.edit && self.pattern_panel.is_none() {
            let close = self.panel_close_words(smc, "Open panel, P1 place off");
            // P10 selects the next hit at this step.
            let several =
                self.pattern_view.selected_event.is_some() || self.pattern_view_cell_hits() > 1;
            let choice = if smc && several {
                " · P10 next hit"
            } else {
                ""
            };
            return Some(format!(
                "STEP {} · hit a pad to add or remove{choice} · {close}",
                self.pattern_view.cursor_cell + 1
            ));
        }
        if self.pattern_panel.is_some() {
            let close = self.panel_close_words(smc, "Open panel, P1 close");
            let controls = if smc && self.smc_knobs_ready() {
                "K3 bars · K4 tempo · K6 quantize · K7 strength"
            } else if smc {
                "use the keys below"
            } else {
                "I K select · J L change"
            };
            return Some(format!("A1 SETUP · {controls} · {close}"));
        }
        if self.pads.marking || !self.pads.marked.is_empty() {
            let drop = self.panel_close_words(smc, "Open panel, P1 mark off");
            let marked = self.pads.marked.len();
            return Some(format!("MARK · hit pads · {marked} marked · {drop}"));
        }
        if smc && let Some(cue) = self.tap_tempo_hint_at(now) {
            return Some(cue.into());
        }
        if smc && self.pattern_view.overview && self.pads.pattern.is_none() && !self.panel.visible()
        {
            // RECORD makes the first pattern; no cell opens the setup (177).
            return Some("No pattern · RECORD record".into());
        }
        (smc && self.panel.visible()).then(|| "STOP twice · stop all sound".into())
    }

    fn panel_close_words(&self, smc: bool, reveal: &'static str) -> String {
        if !smc {
            return "Esc close".into();
        }
        let label = self.panel_exit_label();
        if self.smc_panel_hold_available() {
            format!("PAD BANK + 1 {label}")
        } else if self.panel.visible() && self.panel_work_mode().is_some() {
            // The framed cells cover the pads: name the way back to them.
            format!("PAD BANK: pads · P1 {label}")
        } else if self.panel.visible() {
            format!("P1 {label}")
        } else {
            reveal.into()
        }
    }

    /// The A1 count-in and pass on the screen where they started (F45).
    fn a1_pass_line(&self, smc: bool) -> Option<String> {
        let state = self.pattern_record_state()?;
        match state.phase {
            Phase::CountIn => Some(format!("COUNT {}", state.count_in_beat)),
            Phase::Recording => Some(format!(
                "REC A1 · hit pads · {}",
                if smc { "RECORD stop" } else { "Ctrl+R stop" }
            )),
            _ => None,
        }
    }

    /// STOP first pauses what plays, so the recording keeps the tail; then it ends (138).
    pub(super) fn output_stop_words(&self, smc: bool) -> &'static str {
        if !smc {
            return "Ctrl+T end rec";
        }
        if self.panel.visible() && self.panel_input_available() {
            return "STOP twice · stop all sound and save";
        }
        if self.preview_frame().is_some() {
            return "STOP stop preview";
        }
        self.pending_output_stop_words().unwrap_or_else(|| {
            if self.transport_state().playing {
                "STOP pause A1"
            } else {
                "STOP end rec"
            }
        })
    }
}

/// The source of a copy as bank and pad: `B1/P1`, or `B1/Q` with key names.
fn bank_pad(abs: usize) -> String {
    let tag = tui::pads::pad_tag(abs);
    let prefix = if tui::pads::device_numbers() { "P" } else { "" };
    format!("B{}/{prefix}{tag}", abs / PADS_PER_BANK + 1)
}

fn assign_line(plan: &chop::Plan, chop: &chop::Chop, controls: &str) -> String {
    let count = chop.slices().len();
    let placed = plan.targets(count).len();
    let next = match plan {
        chop::Plan::InOrder(None) => "hit the start pad".to_string(),
        _ => {
            let selected = chop.selected;
            let next = if plan
                .targets(count)
                .iter()
                .any(|(slice, _)| *slice == selected)
            {
                plan.next_unplanned(count, selected)
            } else {
                Some(selected)
            };
            next.map_or("all placed".into(), |slice| {
                format!("slice {} next · hit a pad", slice + 1)
            })
        }
    };
    format!("ASSIGN {placed}/{count} · {next} · {controls}")
}
