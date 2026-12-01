use crate::*;

impl App {
    pub(crate) fn auto_cut(&mut self) {
        let Some(chop) = self.chop.as_ref() else {
            return;
        };
        let equal = if chop.auto_started && !chop.hand {
            !chop.auto_equal
        } else {
            chop.auto_equal
        };
        if equal {
            self.auto_parts(chop.parts.unwrap_or(chop::PARTS[0]), false);
        } else {
            let db = if chop.auto_started {
                chop.threshold_db
            } else {
                -6.0
            };
            self.auto_hits(db, false);
        }
    }

    pub(crate) fn auto_amount(&mut self, steps: i32) {
        if self.plan.is_some()
            || self.ask.is_some()
            || self.help_open
            || self.screen_learn.is_some()
        {
            return;
        }
        let Some(chop) = self.chop.as_ref() else {
            return;
        };
        if chop.auto_equal {
            let current = chop.parts.unwrap_or(chop::PARTS[0]);
            let index = chop::PARTS.iter().position(|&n| n == current).unwrap_or(0);
            let next =
                (index as i64 + i64::from(steps)).clamp(0, chop::PARTS.len() as i64 - 1) as usize;
            if next != index || !chop.auto_started {
                self.auto_parts_amount(chop::PARTS[next]);
            }
        } else {
            let mut db = if chop.auto_started {
                chop.threshold_db
            } else {
                0.0
            };
            for _ in 0..steps.unsigned_abs() {
                db = if steps > 0 {
                    [-6.0, -12.0, -18.0, -24.0, -30.0]
                        .into_iter()
                        .find(|&n| n < db - 0.01)
                        .unwrap_or(-30.0)
                } else {
                    [-30.0, -24.0, -18.0, -12.0, -6.0]
                        .into_iter()
                        .find(|&n| n > db + 0.01)
                        .unwrap_or(-6.0)
                };
            }
            if (db - chop.threshold_db).abs() >= 0.01 || !chop.auto_started || chop.auto_equal {
                self.auto_hits_amount(db);
            }
        }
    }

    pub(crate) fn auto_parts(&mut self, count: usize, confirmed: bool) {
        self.set_auto_parts(count, confirmed, false);
    }

    pub(crate) fn auto_parts_amount(&mut self, count: usize) {
        self.set_auto_parts(count, false, true);
    }

    fn set_auto_parts(&mut self, count: usize, confirmed: bool, turn: bool) {
        if !confirmed && let Some(hand) = self.hand_cuts() {
            self.ask_destroy(
                destroy::Act::AutoParts(count),
                format!("Replace {hand} hand cuts with {count} equal parts?"),
                "them",
            );
            return;
        }
        let were = self.chop.as_ref().map_or(0, |chop| chop.markers.len());
        if let Some(chop) = self.chop.as_mut() {
            if turn {
                chop.turn_parts(count);
            } else {
                chop.equal_parts(count);
            }
        }
        self.sync_links();
        let text = if confirmed {
            format!(
                "{were} cuts replaced · {} brings them back",
                self.undo_words()
            )
        } else {
            format!(
                "equal: {count} slices · {} brings them back",
                self.undo_words()
            )
        };
        self.post_notice(Level::Done, (text, Instant::now()));
    }

    pub(crate) fn auto_hits(&mut self, db: f32, confirmed: bool) {
        self.set_auto_hits(db, confirmed, false);
    }

    pub(crate) fn auto_hits_amount(&mut self, db: f32) {
        self.set_auto_hits(db, false, true);
    }

    fn set_auto_hits(&mut self, db: f32, confirmed: bool, turn: bool) {
        if !confirmed && let Some(hand) = self.hand_cuts() {
            self.ask_destroy(
                destroy::Act::AutoHits(db),
                format!("Replace {hand} hand cuts with cuts by hits?"),
                "them",
            );
            return;
        }
        if let Some(chop) = self.chop.as_mut() {
            if turn {
                chop.set_threshold(-db / 40.0);
            } else {
                chop.recut_hits(db);
            }
        }
        self.sync_links();
        let count = self.chop.as_ref().map_or(0, |chop| chop.slices().len());
        self.post_notice(
            Level::Done,
            (
                format!(
                    "by hits at {db:.0} dB: {count} slices · {} brings them back",
                    self.undo_words()
                ),
                Instant::now(),
            ),
        );
    }

    pub(crate) fn auto_cut_state(&self) -> Option<String> {
        let chop = self.chop.as_ref()?;
        Some(if chop.hand && !chop.markers.is_empty() {
            "hand cuts".into()
        } else if !chop.auto_started {
            "off".into()
        } else {
            format!(
                "{} {}",
                if chop.auto_equal { "equal" } else { "by hits" },
                chop.slices().len()
            )
        })
    }
}
