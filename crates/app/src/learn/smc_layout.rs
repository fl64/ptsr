//! Review saved SMC-PAD roles before copying the new layout to them.

use super::{App, Ask, Group, Key, Learned, Level, MidiBinding};
use std::time::Instant;

const DEVICE: &str = "SMC-PAD";

// Known shipped roles of each changed slot: the first complete map, then change 124, then 126.
// None means the slot had no saved role.
// Roles that a later change added (FX return, 111; row 4 on knob 6 since 221) show as an
// empty slot (179).
const ADDED: &[(Group, u8)] = &[(Group::Fx, 35)];

const PREVIOUS: &[(Group, u8, &[Option<&str>])] = &[
    (Group::Global, 30, &[Some("projects.scroll")]),
    (Group::Global, 35, &[Some("edit.page"), None]),
    (Group::Global, 36, &[Some("transport.tempo")]),
    (Group::Global, 37, &[Some("bank")]),
    (Group::Global, 38, &[Some("pad.volume"), None]),
    (Group::Global, 39, &[None, Some("pad.cutoff")]),
    (Group::Global, 40, &[Some("pad.pitch")]),
    (Group::Global, 41, &[Some("pad.cutoff"), Some("pad.decay")]),
    (Group::Global, 42, &[Some("pad.decay"), Some("pad.send_1")]),
    (Group::Global, 43, &[None, Some("pad.send_2")]),
    (Group::Pads, 25, &[Some("pad.select_left")]),
    (Group::Pads, 26, &[Some("pad.select_right")]),
    (Group::Pads, 30, &[Some("bank")]),
    (Group::Pads, 31, &[Some("pad.volume"), Some("smc.page_2")]),
    (Group::Pads, 32, &[Some("pad.pitch")]),
    (Group::Pads, 33, &[Some("pad.cutoff"), Some("smc.page_4")]),
    (Group::Pads, 34, &[Some("pad.decay")]),
    (Group::Pads, 35, &[None]),
    (Group::Pads, 36, &[None]),
    (Group::Files, 25, &[Some("browser.up")]),
    (Group::Files, 26, &[Some("browser.down")]),
    (Group::Chop, 25, &[Some("marker.prev")]),
    (Group::Chop, 26, &[Some("marker.next")]),
    (Group::Chop, 32, &[Some("chop.threshold")]),
    (Group::Chop, 33, &[Some("slice.start")]),
    (Group::Chop, 34, &[Some("slice.end")]),
    (Group::Chop, 35, &[None]),
    (Group::Chop, 36, &[None, Some("chop.threshold")]),
    // Change 124, then the setup knobs of 175; 177 gives the Pattern screen its pairs.
    (Group::Pattern, 30, &[Some("bank")]),
    (
        Group::Pattern,
        31,
        &[Some("pattern.bars"), Some("transport.tempo")],
    ),
    (Group::Pattern, 32, &[Some("pattern.quantize")]),
    (Group::Pattern, 33, &[Some("pattern.strength")]),
    (Group::Pattern, 34, &[None, Some("pattern.bars")]),
    (Group::Pattern, 35, &[None]),
    (Group::Pattern, 36, &[None]),
    (Group::Fx, 25, &[None]),
    (Group::Fx, 26, &[None]),
    (Group::Fx, 31, &[None, Some("edit.param_1")]),
    (Group::Fx, 32, &[None, Some("edit.param_2")]),
    (Group::Fx, 33, &[None, Some("edit.param_3")]),
    (Group::Fx, 34, &[None, Some("edit.param_4")]),
    (Group::Fx, 35, &[Some("edit.page"), None]),
    (Group::Fx, 36, &[None]),
    (Group::Settings, 25, &[Some("settings.row_prev")]),
    (Group::Settings, 26, &[Some("settings.row_next")]),
    (Group::Settings, 32, &[None]),
    // 221: bank 2 knobs 1 to 7 repeat bank 1, which had no roles there before.
    (Group::Pads, 39, &[None]),
    (Group::Pads, 40, &[None]),
    (Group::Pads, 41, &[None]),
    (Group::Pads, 42, &[None]),
    (Group::Pads, 43, &[None]),
    (Group::Pads, 44, &[None]),
    (Group::Files, 38, &[None]),
    // 223: the letter, the target pad and its bank on Files.
    (Group::Files, 31, &[None]),
    (Group::Files, 32, &[None]),
    (Group::Files, 33, &[None]),
    (Group::Files, 39, &[None]),
    (Group::Files, 40, &[None]),
    (Group::Files, 41, &[None]),
    (Group::Chop, 38, &[None]),
    (Group::Chop, 39, &[None]),
    (Group::Chop, 40, &[None]),
    (Group::Chop, 41, &[None]),
    (Group::Chop, 42, &[None]),
    (Group::Chop, 43, &[None]),
    (Group::Chop, 44, &[None]),
    (Group::Fx, 39, &[None]),
    (Group::Fx, 40, &[None]),
    (Group::Fx, 42, &[None]),
    (Group::Fx, 43, &[None]),
    (Group::Fx, 44, &[None]),
    (Group::Settings, 38, &[None]),
    (Group::Settings, 39, &[None]),
    (Group::Settings, 40, &[None]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Slot {
    group: Group,
    cc: u8,
    control: String,
    before: Option<MidiBinding>,
    after: Option<MidiBinding>,
}

impl Slot {
    fn key(&self) -> String {
        Key::Cc(self.cc).to_string()
    }

    pub(crate) fn label(&self) -> String {
        format!("{} {} ({})", self.group.title(), self.control, self.key())
    }

    pub(super) fn summary(&self) -> String {
        let role = |binding: &Option<MidiBinding>| {
            match binding.as_ref().map(MidiBinding::as_str) {
                Some("smc.position") => "position",
                Some("smc.list_prev") => "previous item",
                Some("smc.list_next") => "next item",
                Some(name) if name.starts_with("smc.page_") => "page value",
                Some(name) => input::ACTIONS
                    .iter()
                    .find(|info| info.name == name)
                    .map_or(name, |info| info.label),
                None => "unassigned",
            }
            .to_string()
        };
        format!("{} → {}", role(&self.before), role(&self.after))
    }
}

pub(crate) struct Review {
    pub(crate) lines: Vec<String>,
    slots: Vec<Slot>,
}

fn binding(learned: &Learned, group: Group, key: &str) -> Option<MidiBinding> {
    learned.get(DEVICE)?.get(group.key())?.get(key).cloned()
}

fn matches_old(current: Option<&MidiBinding>, old: &[Option<&str>]) -> bool {
    old.iter().any(|old| match (current, old) {
        (Some(MidiBinding::Press(name)), Some(old)) => name == old,
        (None, None) => true,
        _ => false,
    })
}

impl App {
    pub(crate) fn smc_layout_slots(&self) -> Vec<Slot> {
        if !self.seeded.iter().any(|name| name == DEVICE)
            || !self.midi_devices.iter().any(|(port, name)| {
                name == DEVICE && port.contains("SMC-PAD-Master") && !port.contains("(virtual)")
            })
            || !(PREVIOUS.iter().any(|&(group, cc, old)| {
                let current = binding(&self.learned, group, &Key::Cc(cc).to_string());
                current.is_some() && matches_old(current.as_ref(), old)
            }) || ADDED.iter().any(|&(group, cc)| {
                self.learned
                    .get(DEVICE)
                    .and_then(|groups| groups.get(group.key()))
                    .is_some_and(|controls| {
                        !controls.is_empty() && !controls.contains_key(&Key::Cc(cc).to_string())
                    })
            }))
        {
            return Vec::new();
        }
        let Some(profile) = self.profiles.iter().find(|profile| profile.name == DEVICE) else {
            return Vec::new();
        };
        let roles = profile.binding_roles();
        PREVIOUS
            .iter()
            .filter_map(|&(group, cc, old)| {
                let key = Key::Cc(cc);
                let control = profile.name_of(key)?.to_string();
                let key_text = key.to_string();
                let controls = self.learned.get(DEVICE)?.get(group.key())?;
                let before = controls.get(&key_text).cloned();
                if controls.is_empty() || !matches_old(before.as_ref(), old) {
                    return None;
                }
                if before.is_none() && group != Group::Global {
                    let global = binding(&self.learned, Group::Global, &key_text);
                    let old_global = PREVIOUS.iter().find_map(|&(scope, number, name)| {
                        (scope == Group::Global && number == cc).then_some(name)
                    });
                    if old_global.is_some_and(|expected| !matches_old(global.as_ref(), expected)) {
                        return None;
                    }
                }
                let after = roles.iter().find_map(|(scope, target, role)| {
                    (*scope == group.scope() && *target == key).then(|| role.clone().into())
                });
                (before != after).then_some(Slot {
                    group,
                    cc,
                    control,
                    before,
                    after,
                })
            })
            .collect()
    }

    /// One notice on connection when the layout review has changes (179).
    pub(crate) fn notice_smc_layout(&mut self) {
        let count = self.smc_layout_slots().len();
        if count > 0 {
            let s = if count == 1 { "" } else { "s" };
            self.post_notice(
                Level::Info,
                (
                    format!("SMC-PAD: {count} new knob role{s} · F12 MIDI · layout review"),
                    Instant::now(),
                ),
            );
        }
    }

    pub(crate) fn ask_smc_layout(&mut self, slot: Option<&Slot>) {
        if let Some(review) = self.smc_layout_review(slot) {
            self.ask = Some(Ask::SmcLayout(review));
        }
    }

    pub(super) fn smc_layout_review(&self, slot: Option<&Slot>) -> Option<Review> {
        let mut slots = self.smc_layout_slots();
        if let Some(slot) = slot {
            // A new screen role can depend on the old global role for this knob.
            slots.retain(|candidate| {
                candidate == slot
                    || (slot.group == Group::Global
                        && slot.after.is_none()
                        && candidate.cc == slot.cc
                        && candidate.before.is_none())
            });
        }
        if slots.is_empty() {
            return None;
        }
        let mut lines = vec!["Update SMC-PAD layout?".into()];
        if slot.is_some() {
            lines.extend(
                slots
                    .iter()
                    .map(|slot| format!("{} · {}", slot.label(), slot.summary())),
            );
        } else {
            lines.push(format!(
                "Apply all {} changes from the review?",
                slots.len()
            ));
        }
        lines.push("This cannot be undone.".into());
        lines.push("Enter: apply    Esc: keep".into());
        Some(Review { lines, slots })
    }

    pub(crate) fn apply_smc_layout(&mut self, review: &Review) -> bool {
        let result = self.save_smc_layout(&review.slots);
        let saved = result.is_ok();
        let (level, message) = match result {
            Ok(()) => (Level::Done, "SMC-PAD layout updated.".into()),
            Err(error) => (Level::Error, format!("SMC-PAD layout kept. {error}")),
        };
        self.post_notice(level, (message, Instant::now()));
        self.midi_row = self.midi_row.min(self.midi_list().len().saturating_sub(1));
        saved
    }

    fn save_smc_layout(&mut self, slots: &[Slot]) -> Result<(), String> {
        let current = self.smc_layout_slots();
        if slots.iter().any(|slot| !current.contains(slot)) {
            return Err("Open the review again.".into());
        }
        let mut updated = self.learned.clone();
        let groups = updated
            .get_mut(DEVICE)
            .ok_or("The saved map is unavailable.")?;
        for slot in slots {
            let controls = groups
                .get_mut(slot.group.key())
                .ok_or("The saved group is unavailable.")?;
            if let Some(after) = &slot.after {
                controls.insert(slot.key(), after.clone());
            } else {
                controls.remove(&slot.key());
            }
        }
        self.store_midi_edit(updated, None)
    }
}
