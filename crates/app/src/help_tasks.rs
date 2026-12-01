//! F1 by tasks (178): the recipes of THIS SCREEN and the task groups of KEYS.

use super::{App, Keymap, Screen};
use input::Action as A;

/// One step of a recipe: the actions to use and what they do. The keys come from the
/// effective bindings when F1 draws the step, so a rebound key shows its new name.
pub(super) struct Step {
    pub text: &'static str,
    pub actions: &'static [A],
    /// The pad keys or the SMC-PAD pads play or write here.
    pub pads: bool,
    /// The SMC-PAD control when it is not a panel cell of one of `actions`.
    pub smc: &'static str,
}

pub(super) struct Recipe {
    pub title: &'static str,
    pub steps: &'static [Step],
    /// Long details under the recipe; closed until the owner opens them.
    pub more: &'static [&'static str],
}

const fn step(text: &'static str, actions: &'static [A], smc: &'static str) -> Step {
    Step {
        text,
        actions,
        pads: false,
        smc,
    }
}

const fn pads(text: &'static str) -> Step {
    Step {
        text,
        actions: &[],
        pads: true,
        smc: "pads",
    }
}

const fn recipe(title: &'static str, steps: &'static [Step]) -> Recipe {
    Recipe {
        title,
        steps,
        more: &[],
    }
}

const VALUE: [A; 2] = [
    A::EditValue {
        up: false,
        fine: false,
    },
    A::EditValue {
        up: true,
        fine: false,
    },
];

const UNDO: Recipe = recipe(
    "Undo",
    &[step(
        "undo / redo the last edit",
        &[A::Undo, A::Redo],
        "PAD BANK + P2 / P3",
    )],
);

const PATTERN: [Recipe; 6] = [
    recipe(
        "Record a beat",
        &[
            step(
                "start a pass: one bar of count-in",
                &[A::PatternRecord],
                "RECORD",
            ),
            pads("play the pads. The pass records each hit"),
            step("end the pass", &[A::PatternRecord], "RECORD"),
        ],
    ),
    recipe(
        "Write steps",
        &[
            step(
                "start or end Step Edit",
                &[A::PadEdit, A::PatternStepEdit],
                "PAD BANK + place hits",
            ),
            pads("each pad is one step of the row: a hit adds or removes it"),
            step(
                "pads = steps or pads = sounds",
                &[A::PatternPadsMode],
                "PAD BANK + pads are",
            ),
        ],
    ),
    recipe(
        "Change one hit",
        &[
            step("select the step", &VALUE, "knob 1 in Step Edit"),
            step(
                "delete the hit at the step",
                &[A::PadClear],
                "PAD BANK + erase hits",
            ),
        ],
    ),
    recipe(
        "Erase a pad",
        &[
            step(
                "hold, then hit a pad: the pad loses its hits",
                &[A::PadClear],
                "PAD BANK + erase hits",
            ),
            step(
                "in a pass, turn erase on or off",
                &[A::PatternErase],
                "PAD BANK + erase hits",
            ),
        ],
    ),
    recipe(
        "Length, tempo and grid",
        &[
            step(
                "focus the setup line: bars, quantize, strength",
                &[A::PatternControls],
                "knob 3 bars · knob 6 quantize",
            ),
            step(
                "tap the tempo, or step it",
                &[
                    A::TapTempo,
                    A::TempoStep {
                        up: true,
                        fine: false,
                    },
                ],
                "knob 4 tempo",
            ),
            step(
                "view grid finer / coarser",
                &[A::PatternViewNext, A::PatternViewPrev],
                "",
            ),
        ],
    ),
    recipe(
        "Undo",
        &[
            step(
                "undo / redo the last edit",
                &[A::Undo, A::Redo],
                "PAD BANK + P2 / P3",
            ),
            step("undo the last pass", &[A::PatternUndo], ""),
        ],
    ),
];

/// The Pitch Gate details: the `more` line of "Set up a pad".
pub(super) const PITCH_GATE_MORE: [&str; 4] = [
    "Pitch Gate acts on pattern notes only: linked slices with pitch above zero.",
    "Manual hits and previews stay unchanged.",
    "It cuts at the next grid line, even an empty step.",
    "Quantize Off uses 1/16. Pitch Gate does not extend short slices.",
];

const PADS: [Recipe; 6] = [
    recipe("Play pads", &[pads("hit a pad. Shift gives full velocity")]),
    recipe(
        "Load a sound onto a pad",
        &[
            step("open Files", &[A::ScreenFiles], ""),
            step("take the file", &[A::BrowserHold], ""),
            pads("hit the target pad"),
        ],
    ),
    Recipe {
        title: "Set up a pad",
        steps: &[
            step(
                "open the pad edit",
                &[A::PadEdit],
                "RIGHT to Edit, then select a page",
            ),
            step(
                "select a value, then change it",
                &[A::ParamPrev, A::ParamNext],
                "knobs 1, 3, 5, 7",
            ),
            step("Pitch Gate on / off", &[A::PadPitchGateToggle], ""),
        ],
        more: &PITCH_GATE_MORE,
    },
    recipe(
        "Copy or swap pads",
        &[
            step("copy, or take to swap", &[A::PadCopy, A::PadTake], ""),
            pads("hit the target pad"),
        ],
    ),
    recipe(
        "Change the bank",
        &[step(
            "previous / next bank",
            &[A::BankPrev, A::BankNext],
            "LEFT / RIGHT",
        )],
    ),
    UNDO,
];

const CHOP: [Recipe; 5] = [
    recipe(
        "Chop a break",
        &[
            step(
                "equal parts, or cut at hits",
                &[A::ChopParts, A::ChopHits],
                "auto cut · knob 7 amount",
            ),
            step("cut at the cursor", &[A::ChopCut], ""),
        ],
    ),
    recipe(
        "Move a slice bound",
        &[
            step(
                "select the slice",
                &[A::MarkerSelect(-1), A::MarkerSelect(1)],
                "knob 1",
            ),
            step(
                "move the start",
                &[
                    A::SliceBound {
                        end: false,
                        right: false,
                        fine: false,
                    },
                    A::SliceBound {
                        end: false,
                        right: true,
                        fine: false,
                    },
                ],
                "knob 3",
            ),
        ],
    ),
    recipe(
        "Listen to a slice",
        &[step("play the slice", &[A::ChopPlay], "PLAY")],
    ),
    recipe(
        "Assign the slices to the pads",
        &[
            step(
                "start the assignment",
                &[A::ChopAssign],
                "PAD BANK + to pads",
            ),
            pads("hit the start pad. To pads places the slices at once"),
            step(
                "apply a plan by hand",
                &[A::ChopEdit],
                "P4 by hand, targets, P4 apply",
            ),
        ],
    ),
    UNDO,
];

const FILES: [Recipe; 4] = [
    recipe(
        "Find a sound",
        &[
            step(
                "move in the list",
                &[A::BrowserUp, A::BrowserDown],
                "knob 1",
            ),
            step(
                "open a folder / go up",
                &[A::BrowserEnter, A::BrowserParent],
                "PAD BANK + open folder / folder up",
            ),
            step("filter by name", &[A::BrowserFilter], ""),
        ],
    ),
    recipe(
        "Listen to a file",
        &[step("preview on / off", &[A::BrowserPreviewToggle], "PLAY")],
    ),
    recipe(
        "Load it to a pad",
        &[step("load to the selected pad", &[A::BrowserLoad], "")],
    ),
    recipe(
        "Take a file to place it",
        &[
            step("take the file", &[A::BrowserHold], ""),
            pads("hit the target pad"),
        ],
    ),
];

const FX: [Recipe; 3] = [
    recipe(
        "Select an effect slot",
        &[step(
            "previous / next slot",
            &[A::PagePrev, A::PageNext],
            "PAD BANK + prev slot / next slot",
        )],
    ),
    recipe(
        "Change a value",
        &[
            step("select the value", &[A::ParamPrev, A::ParamNext], "knob 1"),
            step("change it", &VALUE, "knobs 2-7"),
        ],
    ),
    recipe(
        "Send a pad to an effect",
        &[
            step(
                "open the pad edit on Pads",
                &[A::ScreenPads, A::PadEdit],
                "",
            ),
            step(
                "go to the FX page and change a send",
                &[A::PageNext],
                "LEFT / RIGHT",
            ),
        ],
    ),
];

const SETTINGS: [Recipe; 3] = [
    recipe(
        "Select a tab",
        &[step(
            "next tab",
            &[A::SettingsTab],
            "PAD BANK + prev tab / next tab",
        )],
    ),
    recipe(
        "Change a value",
        &[
            step(
                "select the row",
                &[A::SettingsRow(-1), A::SettingsRow(1)],
                "knob 1",
            ),
            step(
                "change it",
                &[A::SettingsValue(-1), A::SettingsValue(1)],
                "knob 2",
            ),
        ],
    ),
    recipe(
        "Bind a MIDI control",
        &[step(
            "on the MIDI tab, learn the row. Move a control, then press Enter",
            &[A::SettingsLearn],
            "keyboard only",
        )],
    ),
];

const LEAVE: Recipe = recipe(
    "Leave the edit",
    &[step("close the edit", &[A::Back], "PAD BANK + P1")],
);

/// Each task belongs to one group of the KEYS tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Play,
    Record,
    Edit,
    Navigate,
    Project,
}

pub(super) const GROUPS: [(Group, &str); 5] = [
    (Group::Play, "PLAY"),
    (Group::Record, "RECORD"),
    (Group::Edit, "EDIT"),
    (Group::Navigate, "NAVIGATE"),
    (Group::Project, "PROJECT"),
];

pub(super) fn group(a: A) -> Group {
    match a {
        A::PadPress { .. }
        | A::PadRelease { .. }
        | A::Click
        | A::TransportToggle
        | A::PlayContext
        | A::StopContext
        | A::Panic
        | A::MetronomeToggle
        | A::TempoStep { .. }
        | A::TapTempo
        | A::MasterVolume(_)
        | A::ChopPlay
        | A::ChopPlayMode
        | A::ChopLoopToggle
        | A::ChopAsPadToggle
        | A::BrowserPreviewToggle => Group::Play,
        A::RecordMic(_)
        | A::RecordOutputToggle
        | A::PatternRecord
        | A::PatternErase
        | A::PatternUndo => Group::Record,
        A::BankNext
        | A::BankPrev
        | A::BankSelect(_)
        | A::SmcList { .. }
        | A::PadSelect(_)
        | A::BrowserUp
        | A::BrowserDown
        | A::BrowserEnter
        | A::BrowserParent
        | A::BrowserFilter
        | A::CursorMove { .. }
        | A::CursorJump { .. }
        | A::MarkerSelect(_)
        | A::ChopZoom { .. }
        | A::ParamNext
        | A::ParamPrev
        | A::PageNext
        | A::PagePrev
        | A::PadPage(_)
        | A::SettingsRow(_)
        | A::SettingsTab
        | A::SettingsTabPrev
        | A::ScreenPads
        | A::ScreenPattern
        | A::ScreenSettings
        | A::ScreenFiles
        | A::ScreenChop
        | A::ScreenFx
        | A::HelpToggle
        | A::HelpPagePrev
        | A::HelpPageNext
        | A::Back
        | A::PadsToggle
        | A::PadsStripToggle
        | A::PadsSourcePin
        | A::PatternViewPrev
        | A::PatternViewNext
        | A::PatternOverviewEmptyToggle
        | A::LearnToggle => Group::Navigate,
        A::ProjectPick | A::SessionSave | A::Quit => Group::Project,
        _ => Group::Edit,
    }
}

/// The actions that work the same on every screen; KEYS lists them after the screen keys.
pub(super) fn shared(a: A, overview: bool) -> bool {
    match a {
        A::PatternRecord | A::PatternErase | A::PatternUndo | A::PatternControls => !overview,
        A::Undo
        | A::Redo
        | A::ScreenPads
        | A::ScreenPattern
        | A::ScreenSettings
        | A::ScreenFiles
        | A::ScreenChop
        | A::ScreenFx
        | A::HelpToggle
        | A::HelpPagePrev
        | A::HelpPageNext
        | A::ProjectPick
        | A::SessionSave
        | A::Quit
        | A::PadsToggle
        | A::MasterVolume(_)
        | A::TransportToggle
        | A::PlayContext
        | A::StopContext
        | A::Panic
        | A::MetronomeToggle
        | A::TempoStep { .. }
        | A::RecordMic(_)
        | A::RecordOutputToggle
        | A::Back
        | A::Confirm => true,
        _ => false,
    }
}

/// The Pattern screen owns these keys; Pads does not list them as its own (178).
pub(super) fn pattern_only(a: A) -> bool {
    matches!(
        a,
        A::TapTempo | A::PatternStepEdit | A::PatternOverviewEmptyToggle
    )
}

impl App {
    pub(super) fn recipes(&self) -> Vec<&'static Recipe> {
        let mut list: Vec<&'static Recipe> = match self.screen {
            Screen::Pads if self.pattern_view.overview => PATTERN.iter().collect(),
            Screen::Pads => PADS.iter().collect(),
            Screen::Chop => CHOP.iter().collect(),
            Screen::Files => FILES.iter().collect(),
            Screen::Fx => FX.iter().collect(),
            Screen::Settings => SETTINGS.iter().collect(),
        };
        if self.edit {
            list.push(&LEAVE);
        }
        list
    }

    /// The control names of one step: the effective keys, or the SMC-PAD route after
    /// an SMC-PAD input. A step without a controller route needs the keyboard.
    fn step_controls(&self, keymap: &Keymap, step: &Step, smc: bool) -> String {
        if step.pads {
            return if smc {
                "pads".into()
            } else {
                "1-4 Q-R A-F Z-V".into()
            };
        }
        let keys: Vec<String> = step
            .actions
            .iter()
            .filter_map(|&action| {
                self.help_bindings(keymap, action)
                    .into_iter()
                    .min_by_key(String::len)
            })
            .collect();
        let keys = if keys.is_empty() {
            "none".to_string()
        } else {
            keys.join(" / ")
        };
        if !smc {
            return keys;
        }
        if !step.smc.is_empty() {
            return step.smc.to_string();
        }
        let view = self.panel_view();
        match step
            .actions
            .iter()
            .find_map(|&action| self.panel.cell_for(view, action))
        {
            Some((page, cell, label)) => format!(
                "PAD BANK{} + P{} {label}",
                if page == 2 { " Edit" } else { "" },
                tui::device_number(usize::from(cell))
            ),
            None => format!("keyboard {keys}"),
        }
    }

    /// The THIS SCREEN rows: a heading for each recipe, its steps, and an open `more` line.
    pub(super) fn task_rows(&self, keymap: &Keymap) -> Vec<(String, String)> {
        let smc = self.input_sources.last_is_smc();
        let selected = self.help_overlay.recipe;
        let mut rows = Vec::new();
        for (index, recipe) in self.recipes().into_iter().enumerate() {
            let mark = if index == selected { "▸ " } else { "  " };
            rows.push((String::new(), format!("{mark}{}", recipe.title)));
            for step in recipe.steps {
                rows.push((self.step_controls(keymap, step, smc), step.text.to_string()));
            }
            if recipe.more.is_empty() {
                continue;
            }
            if self.help_overlay.more == Some(index) {
                for line in recipe.more {
                    rows.push(("more".into(), (*line).to_string()));
                }
            } else if index == selected {
                let open = if smc {
                    "PAD BANK + P4".to_string()
                } else {
                    self.help_bindings(keymap, A::Confirm)
                        .into_iter()
                        .min_by_key(String::len)
                        .unwrap_or_else(|| "Enter".into())
                };
                rows.push(("more".into(), format!("{open} shows the details")));
            }
        }
        rows
    }
}
