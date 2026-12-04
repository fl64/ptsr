//! Deterministic text catalogue. This module exists only in the test binary.

mod performance;

use super::input_tests::controller_reach::smc_frames::Kind;
use super::*;
use ratatui::{
    Terminal, TerminalOptions, Viewport, backend::CrosstermBackend, buffer::Buffer, layout::Rect,
};
use std::collections::BTreeSet;

const SIZES: [(u16, u16); 2] = [(120, 40), (80, 26)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    FilesLegacy,
    QuietEmpty,
    ClipEvent,
    LongLabels,
    Tone,
    Envelope,
    Filter,
    Source,
    Sends,
    HitEdit,
    PlayEdit,
    Bounds,
    Fx2,
    Mark,
    Marked,
    File,
    Copy,
    Swap,
    Placements,
    Assign,
    AssignOrder,
    Learn,
    MidiLearn,
    Question,
    QuestionFile,
    QuestionProfile,
    QuestionClear,
    QuestionCopy,
    QuestionPlan,
    Recording,
    Value,
    Info,
    Done,
    Warn,
    Error,
    Help,
    HelpKeys,
    PatternHelp,
    PatternHelpKeys,
    Messages,
    Unsaved,
    SaveFailed,
    ExitRecovery,
    Safety,
    Device,
    Hidden,
    Text,
    Picker,
    PickerName,
    InputTab,
    MidiTab,
    PathsTab,
    FolderPicker,
    Slices128,
    Loop,
    AsPad,
    SourceLive,
    SourceOverflow,
    SourceSilent,
    SourcePinned,
    SourceRhythm,
    PatternActive,
    PatternStopped,
    PatternEmpty,
    PatternPending,
    PatternControls,
    PatternCountIn,
    PatternRecording,
    PatternErase,
    PatternFinishing,
    PatternSafety,
    PatternViewFine,
    PatternViewTriplet,
    PatternViewOffGrid,
    PatternViewMultiple,
    PatternViewHidden,
    PatternViewSafety,
    PatternOverviewAbsent,
    PatternOverviewEmpty,
    PatternOverviewStraight,
    PatternOverviewTriplet,
    PatternOverviewOffGrid,
    PatternOverviewMultiple,
    PatternOverviewVelocity,
    PatternOverviewHiddenHit,
    PatternOverviewSafety,
    PatternStepEmpty,
    PatternStepStraight,
    PatternStepTriplet,
    PatternStepOffGrid,
    PatternStepMultiple,
    PatternStepCursor,
    PatternStepTarget,
    PatternStepAdd,
    PatternStepSafety,
    PatternStepSteps,
    PatternActions,
    PatternActionsStep,
    PatternKnobs,
    PatternStepSounds,
    PatternStepFinePage,
    PatternErasePads,
    PitchGateOff,
    PitchGateA1,
    PitchGateSource,
    PitchGatePitch,
    PanelEdit,
    PanelMarkOn,
    PanelMarkOff,
    PanelPlaceOn,
    PanelPlaceOff,
    PanelEraseOn,
    PanelEraseOff,
    PanelToPadsOn,
    PanelToPadsOff,
    PanelManualOn,
    PanelManualOff,
    PanelMain,
    PanelContext,
    PanelQuestion,
    PanelTargets,
    PanelUnavailable,
    PanelDisconnected,
    PanelImageOn,
    PanelImageOff,
    RepeatGrid,
    RepeatGroup,
    RepeatPanel,
    RepeatPattern,
    RepeatFallback,
    SmcPadEditOn,
    SmcPadEditOff,
    SmcFileInHandOn,
    SmcFileInHandOff,
    SmcCopyOn,
    SmcCopyOff,
    SmcSwapOn,
    SmcSwapOff,
    SmcMarkOn,
    SmcMarkOff,
    SmcRecordingOn,
    SmcRecordingOff,
    SmcProjectOn,
    SmcProjectOff,
    SmcLearnOn,
    SmcLearnOff,
    SmcPatternRecordOn,
    SmcPatternRecordOff,
    SmcCountInOn,
    SmcCountInOff,
    SmcEraseOn,
    SmcEraseOff,
    SmcFinishingOn,
    SmcFinishingOff,
    SmcStepEditOn,
    SmcStepEditOff,
}

impl Mode {
    const ALL: &'static [Self] = &[
        Self::Normal,
        Self::FilesLegacy,
        Self::QuietEmpty,
        Self::ClipEvent,
        Self::LongLabels,
        Self::Tone,
        Self::Envelope,
        Self::Filter,
        Self::Source,
        Self::Sends,
        Self::HitEdit,
        Self::PlayEdit,
        Self::Bounds,
        Self::Fx2,
        Self::Mark,
        Self::Marked,
        Self::File,
        Self::Copy,
        Self::Swap,
        Self::Placements,
        Self::Assign,
        Self::AssignOrder,
        Self::Learn,
        Self::MidiLearn,
        Self::Question,
        Self::QuestionFile,
        Self::QuestionProfile,
        Self::QuestionClear,
        Self::QuestionCopy,
        Self::QuestionPlan,
        Self::Recording,
        Self::Value,
        Self::Info,
        Self::Done,
        Self::Warn,
        Self::Error,
        Self::Help,
        Self::HelpKeys,
        Self::PatternHelp,
        Self::PatternHelpKeys,
        Self::Messages,
        Self::Unsaved,
        Self::SaveFailed,
        Self::ExitRecovery,
        Self::Safety,
        Self::Device,
        Self::Hidden,
        Self::Text,
        Self::Picker,
        Self::PickerName,
        Self::InputTab,
        Self::MidiTab,
        Self::PathsTab,
        Self::FolderPicker,
        Self::Slices128,
        Self::Loop,
        Self::AsPad,
        Self::SourceLive,
        Self::SourceOverflow,
        Self::SourceSilent,
        Self::SourcePinned,
        Self::SourceRhythm,
        Self::PatternActive,
        Self::PatternStopped,
        Self::PatternEmpty,
        Self::PatternPending,
        Self::PatternControls,
        Self::PatternCountIn,
        Self::PatternRecording,
        Self::PatternErase,
        Self::PatternFinishing,
        Self::PatternSafety,
        Self::PatternViewFine,
        Self::PatternViewTriplet,
        Self::PatternViewOffGrid,
        Self::PatternViewMultiple,
        Self::PatternViewHidden,
        Self::PatternViewSafety,
        Self::PatternOverviewAbsent,
        Self::PatternOverviewEmpty,
        Self::PatternOverviewStraight,
        Self::PatternOverviewTriplet,
        Self::PatternOverviewOffGrid,
        Self::PatternOverviewMultiple,
        Self::PatternOverviewVelocity,
        Self::PatternOverviewHiddenHit,
        Self::PatternOverviewSafety,
        Self::PatternStepEmpty,
        Self::PatternStepStraight,
        Self::PatternStepTriplet,
        Self::PatternStepOffGrid,
        Self::PatternStepMultiple,
        Self::PatternStepCursor,
        Self::PatternStepTarget,
        Self::PatternStepAdd,
        Self::PatternStepSafety,
        Self::PatternStepSteps,
        Self::PatternActions,
        Self::PatternActionsStep,
        Self::PatternKnobs,
        Self::PatternStepSounds,
        Self::PatternStepFinePage,
        Self::PatternErasePads,
        Self::PitchGateOff,
        Self::PitchGateA1,
        Self::PitchGateSource,
        Self::PitchGatePitch,
        Self::PanelEdit,
        Self::PanelMarkOn,
        Self::PanelMarkOff,
        Self::PanelPlaceOn,
        Self::PanelPlaceOff,
        Self::PanelEraseOn,
        Self::PanelEraseOff,
        Self::PanelToPadsOn,
        Self::PanelToPadsOff,
        Self::PanelManualOn,
        Self::PanelManualOff,
        Self::PanelMain,
        Self::PanelContext,
        Self::PanelQuestion,
        Self::PanelTargets,
        Self::PanelUnavailable,
        Self::PanelDisconnected,
        Self::PanelImageOn,
        Self::PanelImageOff,
        Self::RepeatGrid,
        Self::RepeatGroup,
        Self::RepeatPanel,
        Self::RepeatPattern,
        Self::RepeatFallback,
        Self::SmcPadEditOn,
        Self::SmcPadEditOff,
        Self::SmcFileInHandOn,
        Self::SmcFileInHandOff,
        Self::SmcCopyOn,
        Self::SmcCopyOff,
        Self::SmcSwapOn,
        Self::SmcSwapOff,
        Self::SmcMarkOn,
        Self::SmcMarkOff,
        Self::SmcRecordingOn,
        Self::SmcRecordingOff,
        Self::SmcProjectOn,
        Self::SmcProjectOff,
        Self::SmcLearnOn,
        Self::SmcLearnOff,
        Self::SmcPatternRecordOn,
        Self::SmcPatternRecordOff,
        Self::SmcCountInOn,
        Self::SmcCountInOff,
        Self::SmcEraseOn,
        Self::SmcEraseOff,
        Self::SmcFinishingOn,
        Self::SmcFinishingOff,
        Self::SmcStepEditOn,
        Self::SmcStepEditOff,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::RepeatGrid => "repeat-grid",
            Self::RepeatGroup => "repeat-group",
            Self::RepeatPanel => "repeat-panel",
            Self::RepeatPattern => "repeat-pattern",
            Self::RepeatFallback => "repeat-fallback",
            Self::SmcPadEditOn => "smc-edit-on",
            Self::SmcPadEditOff => "smc-edit-off",
            Self::SmcFileInHandOn => "smc-file-on",
            Self::SmcFileInHandOff => "smc-file-off",
            Self::SmcCopyOn => "smc-copy-on",
            Self::SmcCopyOff => "smc-copy-off",
            Self::SmcSwapOn => "smc-swap-on",
            Self::SmcSwapOff => "smc-swap-off",
            Self::SmcMarkOn => "smc-mark-on",
            Self::SmcMarkOff => "smc-mark-off",
            Self::SmcRecordingOn => "smc-recording-on",
            Self::SmcRecordingOff => "smc-recording-off",
            Self::SmcProjectOn => "smc-project-on",
            Self::SmcProjectOff => "smc-project-off",
            Self::SmcLearnOn => "smc-learn-on",
            Self::SmcLearnOff => "smc-learn-off",
            Self::SmcPatternRecordOn => "smc-pattern-record-on",
            Self::SmcPatternRecordOff => "smc-pattern-record-off",
            Self::SmcCountInOn => "smc-count-in-on",
            Self::SmcCountInOff => "smc-count-in-off",
            Self::SmcEraseOn => "smc-erase-on",
            Self::SmcEraseOff => "smc-erase-off",
            Self::SmcFinishingOn => "smc-finishing-on",
            Self::SmcFinishingOff => "smc-finishing-off",
            Self::SmcStepEditOn => "smc-step-edit-on",
            Self::SmcStepEditOff => "smc-step-edit-off",
            Self::Normal => "normal",
            Self::FilesLegacy => "legacy-help",
            Self::QuietEmpty => "quiet-empty",
            Self::ClipEvent => "clip-event",
            Self::LongLabels => "long-labels",
            Self::Tone => "edit-tone",
            Self::Envelope => "edit-env",
            Self::Filter => "edit-filter",
            Self::Source => "edit-source",
            Self::Sends => "edit-fx",
            Self::HitEdit => "edit-hit",
            Self::PlayEdit => "edit-play",
            Self::Bounds => "edit-bounds",
            Self::Fx2 => "fx-2",
            Self::Mark => "mark",
            Self::Marked => "marked",
            Self::File => "file-in-hand",
            Self::Copy => "copy",
            Self::Swap => "swap",
            Self::Placements => "placements",
            Self::Assign => "assign-hand",
            Self::AssignOrder => "assign-order",
            Self::Learn => "learn",
            Self::MidiLearn => "midi-learn",
            Self::Question => "question",
            Self::QuestionFile => "question-file",
            Self::QuestionProfile => "question-profile",
            Self::QuestionClear => "question-clear",
            Self::QuestionCopy => "question-copy",
            Self::QuestionPlan => "question-plan",
            Self::Recording => "recording",
            Self::Value => "value",
            Self::Info => "info",
            Self::Done => "done",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Help => "help",
            Self::HelpKeys => "help-keys",
            Self::PatternHelp => "pattern-help",
            Self::PatternHelpKeys => "pattern-help-keys",
            Self::Messages => "messages",
            Self::Unsaved => "unsaved",
            Self::SaveFailed => "save-failed",
            Self::ExitRecovery => "exit-recovery",
            Self::Safety => "safety",
            Self::Device => "input-device",
            Self::Hidden => "hidden-grid",
            Self::Text => "text",
            Self::Picker => "project-picker",
            Self::PickerName => "project-name",
            Self::InputTab => "input-tab",
            Self::MidiTab => "midi-tab",
            Self::PathsTab => "paths-tab",
            Self::FolderPicker => "folder-picker",
            Self::Slices128 => "128-slices",
            Self::Loop => "loop",
            Self::AsPad => "as-pad",
            Self::SourceLive => "source-live",
            Self::SourceOverflow => "source-overflow",
            Self::SourceSilent => "source-silent",
            Self::SourcePinned => "source-pinned",
            Self::SourceRhythm => "source-rhythm",
            Self::PatternActive => "pattern-active",
            Self::PatternStopped => "pattern-stopped",
            Self::PatternEmpty => "pattern-empty",
            Self::PatternPending => "pattern-pending",
            Self::PatternControls => "pattern-controls",
            Self::PatternCountIn => "pattern-count-in",
            Self::PatternRecording => "pattern-recording",
            Self::PatternErase => "pattern-erase",
            Self::PatternFinishing => "pattern-finishing",
            Self::PatternSafety => "pattern-safety",
            Self::PatternViewFine => "pattern-view-fine",
            Self::PatternViewTriplet => "pattern-view-triplet",
            Self::PatternViewOffGrid => "pattern-view-off-grid",
            Self::PatternViewMultiple => "pattern-view-multiple",
            Self::PatternViewHidden => "pattern-view-hidden",
            Self::PatternViewSafety => "pattern-view-safety",
            Self::PatternOverviewAbsent => "pattern-overview-absent",
            Self::PatternOverviewEmpty => "pattern-overview-empty",
            Self::PatternOverviewStraight => "pattern-overview-straight",
            Self::PatternOverviewTriplet => "pattern-overview-triplet",
            Self::PatternOverviewOffGrid => "pattern-overview-off-grid",
            Self::PatternOverviewMultiple => "pattern-overview-multiple",
            Self::PatternOverviewVelocity => "pattern-overview-velocity",
            Self::PatternOverviewHiddenHit => "pattern-overview-hidden-hit",
            Self::PatternOverviewSafety => "pattern-overview-safety",
            Self::PatternStepEmpty => "pattern-step-empty",
            Self::PatternStepStraight => "pattern-step-straight",
            Self::PatternStepTriplet => "pattern-step-triplet",
            Self::PatternStepOffGrid => "pattern-step-off-grid",
            Self::PatternStepMultiple => "pattern-step-multiple",
            Self::PatternStepCursor => "pattern-step-cursor",
            Self::PatternStepTarget => "pattern-step-target",
            Self::PatternStepAdd => "pattern-step-add",
            Self::PatternStepSafety => "pattern-step-safety",
            Self::PatternStepSteps => "pattern-step-steps",
            Self::PatternActions => "pattern-actions",
            Self::PatternActionsStep => "pattern-actions-step",
            Self::PatternKnobs => "pattern-knobs",
            Self::PatternStepSounds => "pattern-step-sounds",
            Self::PatternStepFinePage => "pattern-step-fine-page",
            Self::PatternErasePads => "pattern-erase-pads",
            Self::PitchGateOff => "pitch-gate-off",
            Self::PitchGateA1 => "pitch-gate-a1",
            Self::PitchGateSource => "pitch-gate-source",
            Self::PitchGatePitch => "pitch-gate-pitch",
            Self::PanelEdit => "panel-edit",
            Self::PanelMarkOn => "panel-mark-on",
            Self::PanelMarkOff => "panel-mark-off",
            Self::PanelPlaceOn => "panel-place-on",
            Self::PanelPlaceOff => "panel-place-off",
            Self::PanelEraseOn => "panel-erase-on",
            Self::PanelEraseOff => "panel-erase-off",
            Self::PanelToPadsOn => "panel-to-pads-on",
            Self::PanelToPadsOff => "panel-to-pads-off",
            Self::PanelManualOn => "panel-manual-on",
            Self::PanelManualOff => "panel-manual-off",
            Self::PanelMain => "panel-main",
            Self::PanelContext => "panel-context",
            Self::PanelQuestion => "panel-question",
            Self::PanelTargets => "panel-targets",
            Self::PanelUnavailable => "panel-unavailable",
            Self::PanelDisconnected => "panel-disconnected",
            Self::PanelImageOn => "panel-image-on",
            Self::PanelImageOff => "panel-image-off",
        }
    }

    /// The raw SMC-PAD route of this mode and whether the preset-3 panel is latched (219).
    fn smc(self) -> Option<(Kind, bool)> {
        Some(match self {
            Self::SmcPadEditOn => (Kind::PadEdit, true),
            Self::SmcPadEditOff => (Kind::PadEdit, false),
            Self::SmcFileInHandOn => (Kind::FileInHand, true),
            Self::SmcFileInHandOff => (Kind::FileInHand, false),
            Self::SmcCopyOn => (Kind::Copy, true),
            Self::SmcCopyOff => (Kind::Copy, false),
            Self::SmcSwapOn => (Kind::Swap, true),
            Self::SmcSwapOff => (Kind::Swap, false),
            Self::SmcMarkOn => (Kind::Mark, true),
            Self::SmcMarkOff => (Kind::Mark, false),
            Self::SmcRecordingOn => (Kind::Recording, true),
            Self::SmcRecordingOff => (Kind::Recording, false),
            Self::SmcProjectOn => (Kind::Project, true),
            Self::SmcProjectOff => (Kind::Project, false),
            Self::SmcLearnOn => (Kind::Learn, true),
            Self::SmcLearnOff => (Kind::Learn, false),
            Self::SmcPatternRecordOn => (Kind::PatternRecord, true),
            Self::SmcPatternRecordOff => (Kind::PatternRecord, false),
            Self::SmcCountInOn => (Kind::CountIn, true),
            Self::SmcCountInOff => (Kind::CountIn, false),
            Self::SmcEraseOn => (Kind::Erase, true),
            Self::SmcEraseOff => (Kind::Erase, false),
            Self::SmcFinishingOn => (Kind::Finishing, true),
            Self::SmcFinishingOff => (Kind::Finishing, false),
            Self::SmcStepEditOn => (Kind::StepEdit, true),
            Self::SmcStepEditOff => (Kind::StepEdit, false),
            _ => return None,
        })
    }

    fn applies(self, screen: Screen) -> bool {
        match self {
            Self::RepeatGrid
            | Self::RepeatGroup
            | Self::RepeatPanel
            | Self::RepeatPattern
            | Self::RepeatFallback => screen == Screen::Pads,
            // F1 tabs by task: Pads and the Pattern screen (178).
            Self::HelpKeys | Self::PatternHelp | Self::PatternHelpKeys => screen == Screen::Pads,
            Self::SourceLive
            | Self::SourceOverflow
            | Self::SourceSilent
            | Self::SourcePinned
            | Self::SourceRhythm
            | Self::PatternViewFine
            | Self::PatternViewTriplet
            | Self::PatternViewOffGrid
            | Self::PatternViewMultiple
            | Self::PatternViewHidden
            | Self::PatternViewSafety
            | Self::PatternOverviewAbsent
            | Self::PatternOverviewEmpty
            | Self::PatternOverviewStraight
            | Self::PatternOverviewTriplet
            | Self::PatternOverviewOffGrid
            | Self::PatternOverviewMultiple
            | Self::PatternOverviewVelocity
            | Self::PatternOverviewHiddenHit
            | Self::PatternOverviewSafety
            | Self::PatternStepEmpty
            | Self::PatternStepStraight
            | Self::PatternStepTriplet
            | Self::PatternStepOffGrid
            | Self::PatternStepMultiple
            | Self::PatternStepCursor
            | Self::PatternStepTarget
            | Self::PatternStepAdd
            | Self::PatternStepSafety
            | Self::PatternStepSteps
            | Self::PatternStepSounds
            | Self::PatternStepFinePage
            | Self::PatternActions
            | Self::PatternActionsStep
            | Self::PatternKnobs
            | Self::PatternErasePads
            | Self::PatternControls
            | Self::Tone
            | Self::Envelope
            | Self::Filter
            | Self::Source
            | Self::Sends
            | Self::HitEdit
            | Self::PlayEdit
            | Self::PitchGateOff
            | Self::PitchGateA1
            | Self::PitchGateSource
            | Self::PitchGatePitch
            | Self::QuietEmpty
            | Self::ClipEvent
            | Self::ExitRecovery
            | Self::LongLabels => screen == Screen::Pads,
            Self::PanelEdit
            | Self::PanelMarkOn
            | Self::PanelMarkOff
            | Self::PanelPlaceOn
            | Self::PanelPlaceOff
            | Self::PanelEraseOn
            | Self::PanelEraseOff => screen == Screen::Pads,
            Self::PanelToPadsOn
            | Self::PanelToPadsOff
            | Self::PanelManualOn
            | Self::PanelManualOff => screen == Screen::Chop,
            Self::Bounds
            | Self::Assign
            | Self::AssignOrder
            | Self::Slices128
            | Self::Loop
            | Self::AsPad
            | Self::QuestionPlan => screen == Screen::Chop,
            Self::SmcPadEditOn
            | Self::SmcPadEditOff
            | Self::SmcCopyOn
            | Self::SmcCopyOff
            | Self::SmcSwapOn
            | Self::SmcSwapOff
            | Self::SmcMarkOn
            | Self::SmcMarkOff
            | Self::SmcRecordingOn
            | Self::SmcRecordingOff
            | Self::SmcProjectOn
            | Self::SmcProjectOff
            | Self::SmcLearnOn
            | Self::SmcLearnOff
            | Self::SmcPatternRecordOn
            | Self::SmcPatternRecordOff
            | Self::SmcCountInOn
            | Self::SmcCountInOff
            | Self::SmcEraseOn
            | Self::SmcEraseOff
            | Self::SmcFinishingOn
            | Self::SmcFinishingOff
            | Self::SmcStepEditOn
            | Self::SmcStepEditOff => screen == Screen::Pads,
            Self::SmcFileInHandOn | Self::SmcFileInHandOff => screen == Screen::Files,
            Self::Fx2 => screen == Screen::Fx,
            Self::FilesLegacy => screen == Screen::Files,
            Self::Learn => screen.rules().screen_learn,
            Self::MidiLearn
            | Self::InputTab
            | Self::MidiTab
            | Self::PathsTab
            | Self::FolderPicker
            | Self::QuestionProfile => screen == Screen::Settings,
            Self::Hidden => matches!(screen, Screen::Pads | Screen::Files | Screen::Chop),
            Self::Text => matches!(screen, Screen::Pads | Screen::Files),
            Self::PanelQuestion
            | Self::PanelTargets
            | Self::PanelUnavailable
            | Self::PanelDisconnected => {
                matches!(screen, Screen::Pads | Screen::Chop)
            }
            Self::PanelImageOn | Self::PanelImageOff => screen == Screen::Chop,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Case {
    screen: Screen,
    mode: Mode,
    size: (u16, u16),
}

impl Case {
    fn name(self) -> String {
        format!(
            "{}-{}-{}x{}.ansi",
            self.screen.key(),
            self.mode.name(),
            self.size.0,
            self.size.1
        )
    }
}

fn matrix() -> Vec<Case> {
    Screen::ALL
        .into_iter()
        .flat_map(|screen| {
            Mode::ALL
                .iter()
                .copied()
                .filter(move |mode| mode.applies(screen))
                .flat_map(move |mode| SIZES.map(|size| Case { screen, mode, size }))
        })
        .collect()
}

fn validate(cases: &[Case]) -> Result<(), String> {
    // Required names are independent of the fixture enum and its ALL list.
    let mut expected = BTreeSet::new();
    for screen in Screen::ALL {
        let mut modes = vec![
            "normal",
            "mark",
            "marked",
            "file-in-hand",
            "copy",
            "swap",
            "placements",
            "question",
            "question-file",
            "question-clear",
            "question-copy",
            "recording",
            "value",
            "info",
            "done",
            "warn",
            "error",
            "help",
            "messages",
            "unsaved",
            "save-failed",
            "safety",
            "input-device",
            "project-picker",
            "project-name",
            "pattern-active",
            "pattern-stopped",
            "pattern-empty",
            "pattern-pending",
            "pattern-count-in",
            "pattern-recording",
            "pattern-erase",
            "pattern-finishing",
            "pattern-safety",
            "panel-main",
            "panel-context",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        if screen.rules().screen_learn {
            modes.push("learn".into());
        }
        match screen {
            Screen::Pads => {
                // Setup opens the Pattern screen, a Pads mode (175).
                modes.push("pattern-controls".into());
                modes.extend(
                    pads::page_names()
                        .into_iter()
                        .map(|page| format!("edit-{}", page.to_lowercase())),
                );
                modes.extend(
                    [
                        "quiet-empty",
                        "clip-event",
                        "exit-recovery",
                        "long-labels",
                        "source-live",
                        "source-overflow",
                        "source-silent",
                        "source-pinned",
                        "source-rhythm",
                        "pattern-view-fine",
                        "pattern-view-triplet",
                        "pattern-view-off-grid",
                        "pattern-view-multiple",
                        "pattern-view-hidden",
                        "pattern-view-safety",
                        "help-keys",
                        "pattern-help",
                        "pattern-help-keys",
                        "pattern-overview-absent",
                        "pattern-overview-empty",
                        "pattern-overview-straight",
                        "pattern-overview-triplet",
                        "pattern-overview-off-grid",
                        "pattern-overview-multiple",
                        "pattern-overview-velocity",
                        "pattern-overview-hidden-hit",
                        "pattern-overview-safety",
                        "pattern-step-empty",
                        "pattern-step-straight",
                        "pattern-step-triplet",
                        "pattern-step-off-grid",
                        "pattern-step-multiple",
                        "pattern-step-cursor",
                        "pattern-step-target",
                        "pattern-step-add",
                        "pattern-step-safety",
                        "pattern-step-steps",
                        "pattern-step-sounds",
                        "pattern-step-fine-page",
                        "pattern-actions",
                        "pattern-actions-step",
                        "pattern-knobs",
                        "pattern-erase-pads",
                        "panel-edit",
                        "repeat-grid",
                        "repeat-group",
                        "repeat-panel",
                        "repeat-pattern",
                        "repeat-fallback",
                        "panel-mark-on",
                        "panel-mark-off",
                        "panel-place-on",
                        "panel-place-off",
                        "panel-erase-on",
                        "panel-erase-off",
                        "pitch-gate-off",
                        "pitch-gate-a1",
                        "pitch-gate-source",
                        "pitch-gate-pitch",
                        "smc-edit-on",
                        "smc-edit-off",
                        "smc-copy-on",
                        "smc-copy-off",
                        "smc-swap-on",
                        "smc-swap-off",
                        "smc-mark-on",
                        "smc-mark-off",
                        "smc-recording-on",
                        "smc-recording-off",
                        "smc-project-on",
                        "smc-project-off",
                        "smc-learn-on",
                        "smc-learn-off",
                        "smc-pattern-record-on",
                        "smc-pattern-record-off",
                        "smc-count-in-on",
                        "smc-count-in-off",
                        "smc-erase-on",
                        "smc-erase-off",
                        "smc-finishing-on",
                        "smc-finishing-off",
                        "smc-step-edit-on",
                        "smc-step-edit-off",
                    ]
                    .map(str::to_owned),
                );
            }
            Screen::Chop => modes.extend(
                [
                    "panel-to-pads-on",
                    "panel-to-pads-off",
                    "panel-manual-on",
                    "panel-manual-off",
                    "edit-bounds",
                    "assign-hand",
                    "assign-order",
                    "128-slices",
                    "loop",
                    "as-pad",
                    "question-plan",
                ]
                .map(str::to_owned),
            ),
            Screen::Fx => modes.push("fx-2".into()),
            Screen::Settings => modes.extend(
                [
                    "midi-learn",
                    "input-tab",
                    "midi-tab",
                    "paths-tab",
                    "folder-picker",
                    "question-profile",
                ]
                .map(str::to_owned),
            ),
            Screen::Files => {
                modes.extend(["legacy-help", "smc-file-on", "smc-file-off"].map(str::to_owned))
            }
        }
        if matches!(screen, Screen::Pads | Screen::Files | Screen::Chop) {
            modes.push("hidden-grid".into());
        }
        if matches!(screen, Screen::Pads | Screen::Chop) {
            modes.extend(
                [
                    "panel-question",
                    "panel-targets",
                    "panel-unavailable",
                    "panel-disconnected",
                ]
                .map(str::to_owned),
            );
        }
        if screen == Screen::Chop {
            modes.extend(["panel-image-on", "panel-image-off"].map(str::to_owned));
        }
        if matches!(screen, Screen::Pads | Screen::Files) {
            modes.push("text".into());
        }
        for mode in modes {
            for (width, height) in SIZES {
                expected.insert(format!("{}-{mode}-{width}x{height}.ansi", screen.key()));
            }
        }
    }
    let mut present = BTreeSet::new();
    for case in cases {
        let name = case.name();
        if !expected.contains(&name) {
            return Err(format!("unsupported catalogue entry: {name}"));
        }
        if !present.insert(name.clone()) {
            return Err(format!("duplicate catalogue entry: {name}"));
        }
    }
    let missing = expected.difference(&present).cloned().collect::<Vec<_>>();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("missing catalogue entries: {}", missing.join(", ")))
    }
}

fn fixture_smc_knob_strip(app: &mut App, now: Instant) {
    let port = "SMC-PAD-Master offline";
    app.profiles.push(
        input::midi::Profile::from_toml(
            "smc-pad.toml",
            include_str!("../../../config/devices/smc-pad.toml"),
        )
        .unwrap(),
    );
    app.midi_devices.push((port.into(), "SMC-PAD".into()));
    app.help_overlay.controller.smc_status = Some((true, "encoders ready".into()));
    app.help_overlay.controller.smc_last_knob = Some(crate::controller_map::SmcKnobInput {
        port: port.into(),
        bank: 1,
        knob: 0,
        at: now,
    });
}

fn fixture(case: Case, now: Instant) -> App {
    let mut app = super::tests::test_app();
    app.loader = None;
    app.screen = case.screen;
    app.session_read_error = None;
    app.session_path = "/offline/session.toml".into();
    app.paths.projects = "/offline/projects".into();
    app.paths.samples = "/offline/samples".into();
    app.browser.dir = "/offline/samples".into();
    app.browser.entries = vec![
        browser::Entry {
            name: "Drums".into(),
            is_dir: true,
            favorite: None,
        },
        browser::Entry {
            name: "kick.wav".into(),
            is_dir: false,
            favorite: None,
        },
        browser::Entry {
            name: "音 e\u{301} long sample name.wav".into(),
            is_dir: false,
            favorite: None,
        },
    ];
    app.browser.selected = 1;
    let frames = if case.mode == Mode::Slices128 {
        96_000
    } else {
        48_000
    };
    let sound = Arc::new(Sample::mono(
        (0..frames)
            .map(|i| ((i % 128) as f32 - 64.0) / 256.0)
            .collect(),
    ));
    for (pad, name) in [
        (0, "kick"),
        (1, "snare"),
        (2, "音 e\u{301} sample"),
        (15, "slice 128"),
    ] {
        app.pads.sound[pad] = Some(sound.clone());
        app.pads.file[pad] = Some(format!("/offline/samples/{name}.wav").into());
        app.pads.custom_name[pad] = Some(name.into());
    }
    let mut chop = chop::Chop::new(
        "/offline/samples/音 e\u{301} long break name.wav".into(),
        sound,
        48_000,
    );
    if case.mode != Mode::Slices128 {
        for cut in [12_000, 24_000, 36_000] {
            assert_eq!(chop.cut(cut), chop::Cut::Placed);
        }
    }
    app.chop = Some(chop);
    app.notices = Notices::new(now);
    if matches!(
        case.mode,
        Mode::PanelEdit
            | Mode::PanelMarkOn
            | Mode::PanelMarkOff
            | Mode::PanelPlaceOn
            | Mode::PanelPlaceOff
            | Mode::PanelEraseOn
            | Mode::PanelEraseOff
            | Mode::PanelToPadsOn
            | Mode::PanelToPadsOff
            | Mode::PanelManualOn
            | Mode::PanelManualOff
            | Mode::PanelMain
            | Mode::PanelContext
            | Mode::PanelQuestion
            | Mode::PanelTargets
            | Mode::PanelUnavailable
            | Mode::PanelImageOn
            | Mode::PanelImageOff
            | Mode::PatternActions
            | Mode::PatternActionsStep
            | Mode::PatternKnobs
    ) {
        fixture_smc_knob_strip(&mut app, now);
    }
    match case.mode {
        Mode::RepeatGrid
        | Mode::RepeatGroup
        | Mode::RepeatPanel
        | Mode::RepeatPattern
        | Mode::RepeatFallback => performance::add(&mut app, case.mode, now),
        Mode::PanelEdit => {
            app.panel.reveal("SMC-PAD-Master offline");
            app.move_panel_page(1);
        }
        Mode::PanelMarkOn | Mode::PanelMarkOff => {
            app.pads.marked.extend([0, 1]);
            app.pads.marking = true;
            app.panel.reveal("SMC-PAD-Master offline");
        }
        Mode::PanelPlaceOn | Mode::PanelPlaceOff => {
            add_pattern_step(&mut app, Mode::PatternStepSteps);
            app.panel.reveal("SMC-PAD-Master offline");
        }
        Mode::PanelEraseOn | Mode::PanelEraseOff => {
            add_pattern_overview(&mut app, Mode::PatternOverviewStraight);
            app.erase_pads = true;
            app.panel.reveal("SMC-PAD-Master offline");
        }
        Mode::PanelToPadsOn | Mode::PanelToPadsOff | Mode::PanelManualOn | Mode::PanelManualOff => {
            app.panel.reveal("SMC-PAD-Master offline");
            app.apply(Action::ChopToPads);
            if matches!(case.mode, Mode::PanelManualOn | Mode::PanelManualOff) {
                app.plan = Some(chop::Plan::ByHand(Vec::new()));
                app.panel.to_pads = false;
            }
        }

        Mode::PanelMain | Mode::PanelUnavailable | Mode::PanelImageOn | Mode::PanelImageOff => {
            app.panel.press("SMC-PAD-Master offline", 1);
        }
        Mode::PanelContext => {
            // The screens view, one LEFT press from the actions (127).
            app.panel.press("SMC-PAD-Master offline", 1);
            app.panel.move_view(-1);
        }
        Mode::PanelQuestion => {
            app.panel.press("SMC-PAD-Master offline", 1);
            app.ask = Some(Ask::ClearPads {
                pads: vec![0],
                lines: vec!["Clear pad 1?".into(), "Enter: clear · Esc: keep".into()],
            });
        }
        Mode::PanelTargets => {
            app.panel.reveal("SMC-PAD-Master offline");
            if case.screen == Screen::Chop {
                app.start_assign();
            } else {
                app.take_copy();
            }
        }
        Mode::PanelDisconnected => {
            app.panel.press("SMC-PAD-Master offline", 1);
            app.panel.disconnect("SMC-PAD-Master offline");
        }
        Mode::Tone | Mode::Envelope | Mode::Filter | Mode::Source | Mode::Sends => {
            app.edit = true;
            app.pads.param = match case.mode {
                Mode::Envelope => pads::Param::Attack,
                Mode::Filter => pads::Param::Filter,
                Mode::Source => pads::Param::Source,
                Mode::Sends => pads::Param::Drive,
                _ => pads::Param::Volume,
            };
        }
        Mode::HitEdit => {
            app.edit = true;
            app.pads.param = pads::Param::Velocity;
            let abs = app.pads.selected_abs();
            app.pads.shape[abs] = session::PadShape {
                pan: -25,
                cents: -12,
                hold_ms: 80,
                exponential: true,
                velocity_db: Some(30),
                ..Default::default()
            };
        }
        Mode::PlayEdit => {
            // a gate reverse loop pad with an endless hold, and a loop pad beside it (235, 236)
            app.edit = true;
            app.pads.param = pads::Param::Loop;
            let abs = app.pads.selected_abs();
            app.pads.gate[abs] = true;
            app.pads.shape[abs] = session::PadShape {
                hold_ms: engine::pad_shape::HOLD_NO_END,
                looped: true,
                xfade_ms: 40,
                reverse: true,
                ..Default::default()
            };
            app.pads.shape[abs + 1].looped = true;
        }
        Mode::Bounds => app.edit = true,
        Mode::Fx2 => app.fx_slot = 1,
        Mode::Mark => app.pads.marking = true,
        Mode::Marked => {
            app.pads.marked.extend([0, 1]);
        }
        Mode::File => app.browser.in_hand = Some("/offline/samples/new.wav".into()),
        Mode::Copy => app.copy_in_hand = Some((0, app.pads.snapshot(0))),
        Mode::Swap => app.pad_in_hand = Some(1),
        Mode::Placements => {
            app.browser.in_hand = Some("/offline/samples/new.wav".into());
            app.copy_in_hand = Some((0, app.pads.snapshot(0)));
            app.pad_in_hand = Some(1);
        }
        Mode::Assign => app.plan = Some(chop::Plan::ByHand(vec![(0, 0), (1, 1)])),
        Mode::AssignOrder => app.plan = Some(chop::Plan::InOrder(Some(0))),
        Mode::Learn => app.screen_learn = Some(app.learn_open()),
        Mode::MidiLearn => {
            app.settings_tab = 2;
            app.learning = Some(learn::Learning::new(action_info("pad.copy")));
        }
        Mode::Question => {
            app.ask = Some(Ask::ResetPads {
                pads: vec![0, 1],
                lines: vec![
                    "Reset 2 pads to clean?".into(),
                    "The sounds and their bounds stay.".into(),
                    "Ctrl+Z brings the settings back.".into(),
                    "Enter: reset · Esc: keep".into(),
                ],
            });
        }
        Mode::QuestionFile => {
            app.browser.in_hand = Some("/offline/samples/new.wav".into());
            app.ask = Some(Ask::PutFile {
                abs: 0,
                path: "/offline/samples/new.wav".into(),
                lines: vec![
                    "Replace pad 1 kick?".into(),
                    "The new sound replaces the current sound.".into(),
                    "Ctrl+Z brings the sound back.".into(),
                    "Enter: replace · Esc: keep".into(),
                ],
            });
        }
        Mode::QuestionProfile => {
            app.settings_tab = 2;
            app.ask = Some(Ask::ResetProfile {
                name: "Offline fixture".into(),
                port: "Offline fixture input".into(),
                lines: vec![
                    "Restore the device profile?".into(),
                    "The learned bindings are removed.".into(),
                    "F10: reset · Esc: keep".into(),
                ],
            });
        }
        Mode::QuestionClear => {
            app.ask = Some(Ask::ClearPads {
                pads: vec![0, 1],
                lines: vec![
                    "Clear 2 pads?".into(),
                    "The sounds are removed from these pads.".into(),
                    "Ctrl+Z brings the sounds back.".into(),
                    "Enter: clear · Esc: keep".into(),
                ],
            })
        }
        Mode::QuestionCopy => {
            app.copy_in_hand = Some((0, app.pads.snapshot(0)));
            app.pads.selected = 1;
            app.ask = Some(Ask::CopyPad {
                source: 0,
                lines: vec![
                    "Replace pad 2 snare with a copy of kick?".into(),
                    "Ctrl+Z brings the sound back.".into(),
                    "Enter: replace · Esc: keep".into(),
                ],
            });
        }
        Mode::QuestionPlan => {
            app.plan = Some(chop::Plan::InOrder(Some(0)));
            app.ask = Some(Ask::Plan {
                lines: vec![
                    "Put 4 slices on bank 1?".into(),
                    "This replaces 3 occupied pads.".into(),
                    "Ctrl+Z brings the sounds back.".into(),
                    "Enter: replace · Esc: keep".into(),
                ],
            });
        }
        Mode::Recording | Mode::Safety => {
            app.recording = Some((audio::SOURCE_OUTPUT, now - Duration::from_secs(12)))
        }
        Mode::Info | Mode::Done | Mode::Warn | Mode::Error => {
            let (level, text) = match case.mode {
                Mode::Info => (Level::Info, "Offline fixture: the target is unchanged"),
                Mode::Done => (Level::Done, "Offline fixture: operation complete"),
                Mode::Warn => (Level::Warn, "Offline fixture: wait for loading"),
                _ => (Level::Error, "Offline fixture: save refused"),
            };
            app.notices
                .push(Notice::new(level, Origin::Keyboard, text), now);
        }
        Mode::Help
        | Mode::HelpKeys
        | Mode::PatternHelp
        | Mode::PatternHelpKeys
        | Mode::Messages => {
            if matches!(case.mode, Mode::PatternHelp | Mode::PatternHelpKeys) {
                add_pattern_overview(&mut app, Mode::PatternOverviewStraight);
            }
            app.help_open = true;
            app.help_overlay.page = match case.mode {
                Mode::Messages => crate::help::Page::Messages,
                Mode::HelpKeys | Mode::PatternHelpKeys => crate::help::Page::Help,
                _ => crate::help::Page::Tasks,
            };
            for (level, origin, text) in [
                (
                    Level::Info,
                    Origin::System,
                    "Offline fixture: session opened",
                ),
                (
                    Level::Done,
                    Origin::Keyboard,
                    "Offline fixture: operation complete",
                ),
                (
                    Level::Warn,
                    Origin::Device("Offline fixture MIDI".into()),
                    "Offline fixture: wait for loading",
                ),
            ] {
                app.notices.push(Notice::new(level, origin, text), now);
            }
        }
        Mode::Unsaved => app.session_dirty = Some(now),
        Mode::SaveFailed => app.session_write_error = Some("Save refused.".into()),
        Mode::ExitRecovery => {
            let port = "SMC-PAD-Master offline";
            let (producer, _consumer) = rtrb::RingBuffer::new(1);
            let (midi, worker) = midi::Midi::recorded(
                Vec::new(),
                producer,
                Arc::new(engine::rt::ProjectState::default()),
                Arc::new(midi::Shared::default()),
            );
            midi.recorded_connect(port);
            midi.recorded_fence();
            for event in midi.events.try_iter() {
                app.input_sources.observe(&event, now);
            }
            drop(midi);
            worker.join().unwrap();
            app.project = Some(Project {
                name: "Live set".into(),
                folder: "/offline/project".into(),
            });
            app.session_write_error = Some("Permission denied (os error 13)".into());
            app.session_dirty = Some(now);
            app.request_quit();
            assert!(!app.try_finish_exit());
        }
        Mode::Hidden => app.ui.hide_pads = true,
        Mode::Text if case.screen == Screen::Pads => {
            app.pad_naming = Some((0, "fixture name".into()))
        }
        Mode::Text => {
            app.browser.editing = true;
            app.browser.filter = "kick".into();
            app.browser.entries.retain(|entry| entry.name == "kick.wav");
            app.browser.selected = 0;
        }
        Mode::Picker | Mode::PickerName => {
            app.project_picker = Some(ProjectPicker {
                entries: vec!["beats".into(), "live set".into()],
                selected: 0,
                naming: (case.mode == Mode::PickerName).then(|| "new set".into()),
            })
        }
        Mode::InputTab => app.settings_tab = 1,
        Mode::MidiTab => {
            app.settings_tab = 2;
            app.midi_devices
                .push(("SINCO SMC-PAD-Master 28:1".into(), "SMC-PAD".into()));
            app.help_overlay.controller.smc_status = Some((true, "SMC-PAD encoders ready".into()));
            app.midi_row = app
                .midi_list()
                .iter()
                .position(|row| matches!(row, crate::learn::MidiListRow::SmcPadBank))
                .unwrap();
        }
        Mode::PathsTab => app.settings_tab = 3,
        Mode::FolderPicker => {
            app.settings_tab = 3;
            app.path_picker = Some(PathPicker {
                which: 0,
                at: "/offline/projects".into(),
                entries: vec!["..".into(), "beats".into()],
                selected: 1,
            });
        }
        Mode::Slices128 => {
            let c = app.chop.as_mut().unwrap();
            for i in 1..128 {
                assert_eq!(c.cut(i * 750), chop::Cut::Placed);
            }
            c.selected = 127;
        }
        Mode::Loop => app.chop.as_mut().unwrap().looping = true,
        Mode::AsPad => app.chop.as_mut().unwrap().as_pad = true,
        Mode::QuietEmpty => app.pads = pads::Pads::default(),
        Mode::ClipEvent => {
            app.meters = meters::Meters::new(now - Duration::from_secs(3_723));
            app.meters.update((1.0, 0.7), now);
        }
        Mode::LongLabels => {
            app.pads.custom_name[0] = Some("warm dusty snare sample with 音 e\u{301}".into());
            app.pads.file[0] = Some("/offline/samples/warm dusty snare sample.wav".into());
            app.project = Some(Project {
                name: "warm dusty project collection".into(),
                folder: "/offline/project".into(),
            });
            app.session_write_error = Some("Save refused.".into());
        }
        Mode::Normal | Mode::FilesLegacy | Mode::Value | Mode::Device => {}
        // The recorded raw input builds the SMC-PAD apps (219).
        Mode::SmcPadEditOn
        | Mode::SmcPadEditOff
        | Mode::SmcFileInHandOn
        | Mode::SmcFileInHandOff
        | Mode::SmcCopyOn
        | Mode::SmcCopyOff
        | Mode::SmcSwapOn
        | Mode::SmcSwapOff
        | Mode::SmcMarkOn
        | Mode::SmcMarkOff
        | Mode::SmcRecordingOn
        | Mode::SmcRecordingOff
        | Mode::SmcProjectOn
        | Mode::SmcProjectOff
        | Mode::SmcLearnOn
        | Mode::SmcLearnOff
        | Mode::SmcPatternRecordOn
        | Mode::SmcPatternRecordOff
        | Mode::SmcCountInOn
        | Mode::SmcCountInOff
        | Mode::SmcEraseOn
        | Mode::SmcEraseOff
        | Mode::SmcFinishingOn
        | Mode::SmcFinishingOff
        | Mode::SmcStepEditOn
        | Mode::SmcStepEditOff => {
            let (kind, latched) = case.mode.smc().unwrap();
            app = super::input_tests::controller_reach::smc_frames::app(kind, latched).0;
        }
        Mode::SourceLive
        | Mode::SourceOverflow
        | Mode::SourceSilent
        | Mode::SourcePinned
        | Mode::SourceRhythm => {
            let mut rt = pads_source::fixture(&mut app);
            let hits: &[usize] = match case.mode {
                Mode::SourceOverflow => &[2, 3, 4, 0, 1],
                Mode::SourceSilent => &[],
                _ => &[2, 0, 1],
            };
            if case.mode == Mode::SourcePinned {
                app.apply(Action::PadsSourcePin);
            }
            if case.mode == Mode::SourceRhythm {
                app.apply(Action::PadsStripToggle);
                let pattern = session::PatternState {
                    slot: "A1".into(),
                    bars: 2,
                    quantize: "off".into(),
                    strength: 100,
                    hits: vec![[0, 0, 100, 0], [240, 1, 78, 0], [480, 2, 90, 0]],
                };
                app.send(Command::SetPattern {
                    pattern: Some(Arc::new(pattern.checked().unwrap().compile())),
                });
                app.pads.pattern = Some(pattern);
                app.send(Command::TransportPlay);
            }
            for &pad in hits {
                app.send(Command::PadPress {
                    pad,
                    velocity: 0.85,
                });
            }
            rt.process(&mut [0.0; 1_024], &mut [0.0; 1_024]);
        }
        Mode::PatternCountIn
        | Mode::PatternRecording
        | Mode::PatternErase
        | Mode::PatternFinishing => add_recording(&mut app, case.mode),
        Mode::PatternSafety => {
            add_recording(&mut app, Mode::PatternRecording);
            app.session_write_error = Some("Save refused.".into());
        }
        Mode::PatternControls => {
            app.apply(Action::PatternControls);
            app.apply(Action::PatternParamNext);
        }
        Mode::PitchGateOff | Mode::PitchGateA1 | Mode::PitchGateSource | Mode::PitchGatePitch => {
            set_pitch_gate_fixture(&mut app, case.mode);
        }
        Mode::PatternActive | Mode::PatternStopped | Mode::PatternEmpty | Mode::PatternPending => {
            add_pattern(&mut app, case.mode);
        }
        Mode::PatternViewFine
        | Mode::PatternViewTriplet
        | Mode::PatternViewOffGrid
        | Mode::PatternViewMultiple
        | Mode::PatternViewHidden
        | Mode::PatternViewSafety => add_pattern_view(&mut app, case.mode),
        Mode::PatternOverviewAbsent => {
            let (audio, mut realtime) = audio::offline(48_000);
            realtime.process(&mut [], &mut []);
            app.audio = Some(audio);
            app.pads.pattern = None;
            app.pattern_view.overview = true;
        }
        Mode::PatternOverviewEmpty => {
            add_pattern(&mut app, Mode::PatternEmpty);
            app.pattern_view.overview = true;
        }
        Mode::PatternOverviewStraight
        | Mode::PatternOverviewTriplet
        | Mode::PatternOverviewOffGrid
        | Mode::PatternOverviewMultiple
        | Mode::PatternOverviewVelocity
        | Mode::PatternOverviewHiddenHit
        | Mode::PatternOverviewSafety => add_pattern_overview(&mut app, case.mode),
        Mode::PatternStepEmpty
        | Mode::PatternStepStraight
        | Mode::PatternStepTriplet
        | Mode::PatternStepOffGrid
        | Mode::PatternStepMultiple
        | Mode::PatternStepCursor
        | Mode::PatternStepTarget
        | Mode::PatternStepAdd
        | Mode::PatternStepSafety
        | Mode::PatternStepSteps
        | Mode::PatternStepSounds
        | Mode::PatternStepFinePage => add_pattern_step(&mut app, case.mode),
        Mode::PatternKnobs => add_pattern_overview(&mut app, Mode::PatternOverviewStraight),
        // The Pattern actions view of change 177 opens over the Pattern screen.
        Mode::PatternActions | Mode::PatternActionsStep => {
            if case.mode == Mode::PatternActions {
                add_pattern_overview(&mut app, Mode::PatternOverviewStraight);
            } else {
                add_pattern_step(&mut app, Mode::PatternStepStraight);
            }
            app.panel.press("SMC-PAD-Master offline", 1);
            if case.mode == Mode::PatternActionsStep {
                app.move_panel_page(1);
            }
        }
        Mode::PatternErasePads => {
            add_pattern_view(&mut app, Mode::PatternViewMultiple);
            app.apply(Action::PatternErase);
            assert!(app.erase_pads);
        }
    }
    if case.mode == Mode::Safety {
        app.session_write_error = Some("Save refused.".into());
    }
    app
}

fn set_pitch_gate_fixture(app: &mut App, mode: Mode) {
    app.pads.pitch_gate[0] = mode != Mode::PitchGateOff;
    app.pads.pitch[0] = if mode == Mode::PitchGatePitch { 0 } else { 12 };
    app.pads.link[0] = (mode != Mode::PitchGateSource).then_some((0, 0));
    app.pads.slice[0] = Some(1);
}

fn add_pattern(app: &mut App, mode: Mode) {
    let (audio, mut realtime) = audio::offline(48_000);
    app.audio = Some(audio);
    let raw = session::PatternState {
        slot: "A1".into(),
        bars: 1,
        quantize: "1/16".into(),
        strength: 100,
        hits: if mode == Mode::PatternEmpty {
            Vec::new()
        } else {
            vec![[0, 0, 100, 0]]
        },
    };
    app.send(Command::SetPadSound {
        pad: 0,
        sound: app.pads.sound[0].clone(),
    });
    app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    app.pads.pattern = Some(raw.clone());
    if mode != Mode::PatternStopped {
        app.send(Command::TransportPlay);
    }
    realtime.process(&mut [0.0; 128], &mut [0.0; 128]);
    assert_eq!(app.transport_state().pattern_ticks, 3840);
    if mode == Mode::PatternPending {
        let mut next = raw;
        next.bars = 4;
        app.send(Command::SetPattern {
            pattern: Some(Arc::new(next.checked().unwrap().compile())),
        });
        app.pads.pattern = Some(next);
        assert_eq!(app.transport_state().pattern_ticks, 3840);
    }
}

fn add_pattern_view(app: &mut App, mode: Mode) {
    let (audio, mut rt) = audio::offline(48_000);
    app.audio = Some(audio);
    let raw = session::PatternState {
        slot: "A1".into(),
        bars: 2,
        quantize: "off".into(),
        strength: 100,
        hits: if mode == Mode::PatternViewMultiple {
            vec![[0, 0, 80, 0], [1, 0, 100, 960], [240, 0, 70, 0]]
        } else {
            vec![
                [1, 0, 100, 0],
                [241, 0, 80, 0],
                [1920, 0, 100, 0],
                [2001, 0, 80, 0],
            ]
        },
    };
    app.send(Command::SetPattern {
        pattern: Some(Arc::new(raw.checked().unwrap().compile())),
    });
    app.pads.pattern = Some(raw);
    let changes = match mode {
        Mode::PatternViewFine => 4,
        Mode::PatternViewTriplet => 1,
        _ => 0,
    };
    for _ in 0..changes {
        app.pattern_view.division.change(true);
    }
    app.ui.hide_pads = mode == Mode::PatternViewHidden;
    app.session_write_error = (mode == Mode::PatternViewSafety).then(|| "Save refused.".into());
    if matches!(mode, Mode::PatternViewFine | Mode::PatternViewTriplet) {
        app.send(Command::TransportPlay);
        rt.process(&mut vec![0.0; 48_001], &mut vec![0.0; 48_001]);
    } else {
        rt.process(&mut [], &mut []);
    }
}

fn add_pattern_overview(app: &mut App, mode: Mode) {
    let view_mode = match mode {
        Mode::PatternOverviewTriplet => Mode::PatternViewTriplet,
        Mode::PatternOverviewMultiple => Mode::PatternViewMultiple,
        Mode::PatternOverviewSafety => Mode::PatternViewSafety,
        _ => Mode::PatternViewOffGrid,
    };
    add_pattern_view(app, view_mode);
    app.pattern_view.overview = true;
    if mode == Mode::PatternOverviewSafety {
        app.pattern_view.hide_empty_banks = false;
    }
    let raw = app.pads.pattern.as_mut().unwrap();
    if mode == Mode::PatternOverviewStraight {
        raw.quantize = "1/8".into();
    }
    raw.hits.extend([[960, 20, 90, 0], [1920, 54, 70, 0]]);
    for (pad, name) in [
        (20, "rec-20261031-200404 20 minute take"),
        (54, "rec-20261101-091500 21 minute take"),
    ] {
        app.pads.sound[pad] = app.pads.sound[0].clone();
        app.pads.file[pad] = Some(format!("/offline/samples/{name}.wav").into());
        app.pads.custom_name[pad] = Some(name.into());
    }
    if mode == Mode::PatternOverviewHiddenHit {
        raw.bars = 1;
        raw.hits.push([5000, 20, 100, 0]);
    }
    if mode == Mode::PatternOverviewVelocity {
        raw.hits.retain(|row| row[1] != 0);
        raw.hits
            .extend([[0, 0, 30, 0], [240, 0, 60, 0], [480, 0, 110, 0]]);
    }
}

fn add_pattern_step(app: &mut App, mode: Mode) {
    match mode {
        Mode::PatternStepEmpty => {
            add_pattern(app, Mode::PatternEmpty);
            app.pattern_view.overview = true;
        }
        Mode::PatternStepTriplet => add_pattern_overview(app, Mode::PatternOverviewTriplet),
        Mode::PatternStepMultiple => add_pattern_overview(app, Mode::PatternOverviewMultiple),
        Mode::PatternStepSafety => add_pattern_overview(app, Mode::PatternOverviewSafety),
        _ => add_pattern_overview(app, Mode::PatternOverviewOffGrid),
    }
    app.pattern_view.edit = true;
    // pads = steps is the default of Step Edit; the older fixtures show pads = sounds,
    // where a pad is a row and the cursor is the cell
    app.pattern_view.pads_steps =
        matches!(mode, Mode::PatternStepSteps | Mode::PatternStepFinePage);
    app.pattern_view.cursor_visited = true;
    app.pattern_view.cursor_cell = match mode {
        Mode::PatternStepEmpty => 3,
        Mode::PatternStepCursor => 20,
        Mode::PatternStepTarget => 1,
        Mode::PatternStepAdd => 3,
        Mode::PatternStepOffGrid => 1,
        _ => 0,
    };
    if mode == Mode::PatternStepAdd {
        app.step_pad_hit(0, 80.0 / 127.0, 0);
    }
    if mode == Mode::PatternStepMultiple {
        app.pads.selected = 0;
    }
    if mode == Mode::PatternStepTarget {
        app.pads.selected = 4;
        app.pads
            .pattern
            .as_mut()
            .unwrap()
            .hits
            .push([240, 4, 90, 0]);
    }
    if matches!(
        mode,
        Mode::PatternStepSafety | Mode::PatternStepSteps | Mode::PatternStepSounds
    ) {
        // a row with a long name
        app.pads.bank = 1;
        app.pads.selected = 4;
    }
    if mode == Mode::PatternStepFinePage {
        // 1/32: half a bar is one page at 80 columns
        for _ in 0..2 {
            app.pattern_view.division.change(true);
        }
    }
}

fn add_recording(app: &mut App, mode: Mode) {
    let (audio, mut realtime) = audio::offline(48_000);
    app.audio = Some(audio);
    app.apply(Action::PatternRecord);
    realtime.process(&mut [], &mut []);
    assert_eq!(
        app.pattern_record_state().unwrap().phase,
        engine::capture::Phase::CountIn
    );
    if mode == Mode::PatternCountIn {
        return;
    }
    realtime.process(&mut vec![0.0; 96_000], &mut vec![0.0; 96_000]);
    assert_eq!(
        app.pattern_record_state().unwrap().phase,
        engine::capture::Phase::Recording
    );
    if mode == Mode::PatternErase {
        app.apply(Action::PatternErase);
        let pass = app.pattern_record_state().unwrap().pass;
        for pad in [0, 18] {
            app.send(Command::PatternEraseTarget {
                pass,
                pad,
                one_loop: false,
            });
        }
        realtime.process(&mut [], &mut []);
        assert!(app.pattern_record_state().unwrap().erasing);
    } else if mode == Mode::PatternFinishing {
        app.apply(Action::PatternRecord);
        realtime.process(&mut [], &mut []);
        assert_eq!(
            app.pattern_record_state().unwrap().phase,
            engine::capture::Phase::Finishing
        );
    }
}

fn render(case: Case, keymap: &Keymap) -> (Vec<u8>, Buffer) {
    render_at(case, keymap, Instant::now())
}

fn render_at(case: Case, keymap: &Keymap, now: Instant) -> (Vec<u8>, Buffer) {
    // An SMC-PAD frame is the app after recorded raw input; it brings its own time (219).
    if let Some((kind, latched)) = case.mode.smc() {
        let (app, now) = super::input_tests::controller_reach::smc_frames::app(kind, latched);
        return render_app(case, keymap, app, now);
    }
    render_app(case, keymap, fixture(case, now), now)
}

fn render_app(case: Case, keymap: &Keymap, app: App, now: Instant) -> (Vec<u8>, Buffer) {
    render_app_layers(case, keymap, app, now, true)
}

fn render_app_layers(
    case: Case,
    keymap: &Keymap,
    mut app: App,
    now: Instant,
    show_pattern_controls: bool,
) -> (Vec<u8>, Buffer) {
    let panel_view = app.panel_view();
    app.panel.sync_view(panel_view);
    let inputs = if case.mode.smc().is_some() {
        app.input_sources.snapshot(now).into()
    } else {
        vec![
            tui::InputSource {
                normal: "KB".into(),
                compact: "KB".into(),
                active: false,
            },
            tui::InputSource {
                normal: "M1".into(),
                compact: if case.mode == Mode::Device {
                    "M1"
                } else {
                    "  "
                }
                .into(),
                active: case.mode == Mode::Device,
            },
        ]
        .into()
    };
    let feedback = tui::Feedback {
        inputs,
        recording_seconds: app.recording.map(|_| 12),
        knob_strip: app.smc_knob_strip(now),
    };
    app.resize_help_for_frame(Rect::new(0, 0, case.size.0, case.size.1), &feedback);
    let pattern_recording = app.pattern_record_state();
    let kitty = !matches!(
        case.mode,
        Mode::Safety
            | Mode::RepeatFallback
            | Mode::FilesLegacy
            | Mode::PatternSafety
            | Mode::PatternViewSafety
            | Mode::PatternStepSafety
            | Mode::PanelImageOff
            | Mode::PanelMarkOff
            | Mode::PanelPlaceOff
            | Mode::PanelEraseOff
            | Mode::PanelToPadsOff
            | Mode::PanelManualOff
    );
    let help_keys = app.help_page_rows(keymap, kitty, pattern_recording);
    if app.help_open {
        app.prepare_key_help(keymap, &help_keys, pattern_recording);
    }
    let notice = app.frame_notice_at(now);
    let mut pads = pads_view(
        &mut app.pads,
        None,
        app.pad_in_hand,
        vec![0.2; 64],
        None,
        app.rate,
    );
    // The live view uses wall time for hit flashes. Catalogue frames use the fixture time.
    for (index, pad) in pads.pads.iter_mut().enumerate() {
        let abs = app.pads.bank * PADS_PER_BANK + index;
        pad.flash = app.pads.held[abs]
            || app.pads.hit_at[abs].is_some_and(|at| now.saturating_duration_since(at) < HIT_FLASH);
    }
    preview_pad_name(&mut pads, app.pads.bank, app.pad_naming.as_ref());
    if app.ask.is_none() && !app.help_open {
        pads.edit_key = keys(keymap, Screen::Pads, &[Action::PadEdit]);
    }
    let mut pads = app.mark_pads_recording(pads, pattern_recording);
    pads.bank_pattern = app.bank_pattern();
    if app.screen == Screen::Pads {
        if matches!(
            case.mode,
            Mode::SourceLive
                | Mode::SourceOverflow
                | Mode::SourceSilent
                | Mode::SourcePinned
                | Mode::SourceRhythm
        ) {
            let source = app.live_source_strip(now);
            app.pads_strip(&mut pads, keymap, case.size.0, source);
        } else if app.pattern_view.overview {
            pads.overview = Some(app.pattern_overview_at(keymap, case.size.0));
        } else {
            pads.pattern = Some(app.pattern_strip(keymap));
        }
    }
    let mut chop = app.chop_display_recording(app.chop.as_ref().unwrap(), pattern_recording);
    if chop.slice_keys.is_none() {
        bank_waves(&mut chop.pads, &mut app.pads, app.rate);
    }
    chop.which = app.which_chop();
    app.learn_grid(&mut chop.pads.pads);
    let learning = app.learning_view(keymap);
    let question = app.question_view(keymap);
    let panel = app.panel_for_frame();
    let groups = if app.screen_learn.is_some() {
        vec![]
    } else if app.project_picker.is_some() {
        picker_help(
            app.project_picker
                .as_ref()
                .is_some_and(|picker| picker.naming.is_some()),
        )
    } else {
        let groups = app.pattern_help_groups(
            keymap,
            help_groups(keymap, app.screen, &app.help_state()),
            pattern_recording,
            kitty,
        );
        app.filter_help_groups(keymap, groups, kitty, None)
    };
    let history = app.message_history();
    let hint = hint_for(&app);
    let help = tui::Help {
        groups: &groups,
        hint: hint.as_deref(),
        full: app
            .help_open
            .then(|| app.full_help_view(&help_keys, &history))
            .flatten(),
        question: question.as_ref(),
        learn: learning.as_ref(),
    };
    let status = tui::Status {
        badges: view::FrameText::default()
            .badges_for(&app, now, pattern_recording)
            .to_vec(),
        save: app.save_status(),
        backend: (!matches!(
            case.mode,
            Mode::Safety | Mode::PatternSafety | Mode::PatternViewSafety | Mode::PatternStepSafety
        ))
        .then_some("offline"),
        recording: app.recording.is_some(),
        buffer_size: 128,
        sample_rate: 48_000,
        load_peak: 15.0,
        xruns: if matches!(
            case.mode,
            Mode::Safety | Mode::PatternSafety | Mode::PatternViewSafety | Mode::PatternStepSafety
        ) {
            3
        } else {
            0
        },
        master_db: 0,
        meters: if case.mode == Mode::ClipEvent || app.meters.snapshot(now).3 {
            app.meters.snapshot(now)
        } else {
            ([-18.0, -12.0], [-20.0, -16.0], None, false)
        },
        notice: notice.as_deref().map(|text| tui::NoticeLine {
            text,
            level: app.frame_notice_level.map(|level| match level {
                Level::Info => tui::NoticeLevel::Info,
                Level::Done => tui::NoticeLevel::Done,
                Level::Warn => tui::NoticeLevel::Warn,
                Level::Error => tui::NoticeLevel::Error,
            }),
        }),
        no_releases: !kitty,
        project: Some(
            app.project
                .as_ref()
                .map_or("offline catalogue", |project| project.name.as_str()),
        ),
    };
    let midi_rows = app.midi_screen();
    let midi_learning = app.learning_line();
    let hand = app.browser.in_hand.as_deref().map(file_name);
    let screen = if let Some(picker) = app.picker_view() {
        tui::Screen::ProjectPicker(picker)
    } else {
        match case.screen {
            Screen::Pads => tui::Screen::Pads(pads),
            Screen::Fx => tui::Screen::Fx(app.fx_view()),
            Screen::Chop => tui::Screen::Chop(Box::new(app.mark_chop_recording(
                chop,
                None,
                pattern_recording,
            ))),
            Screen::Files => tui::Screen::Files(tui::Files {
                dir: "/offline/samples",
                entries: app
                    .browser
                    .entries
                    .iter()
                    .map(|entry| (entry.name.as_str(), entry.is_dir, false))
                    .collect(),
                selected: app.browser.selected,
                in_hand: hand.as_deref(),
                error: None,
                pads,
                filter: &app.browser.filter,
                editing: app.browser.editing,
                preview: None,
                playhead: None,
            }),
            Screen::Settings => tui::Screen::Settings(tui::Settings {
                row: app.settings_row,
                graphics: false,
                output: Some("Offline fixture output"),
                output_missing: None,
                input: Some("Offline fixture input"),
                input_missing: None,
                input_level: 0.25,
                buffer_size: 128,
                buffer_choice: 128,
                click_level: app.cfg.click_level,
                click_encoder: app.click_encoder_available(),
                routing: true,
                backend_jack: true,
                tab: app.settings_tab,
                midi_devices: &[],
                input_log: &[],
                midi_rows: &midi_rows,
                midi_row: app.midi_row,
                learning: midi_learning.as_deref(),
                paths: Some(("/offline/projects", "/offline/samples")),
                picker: app.path_picker.as_ref().map(PathPicker::view),
            }),
        }
    };
    let pattern_controls = show_pattern_controls
        .then(|| app.pattern_side_panel(keymap))
        .flatten();
    let value = (case.mode == Mode::Value).then(|| tui::Value {
        object: "Master".into(),
        parameter: "volume".into(),
        formatted: "+0 dB".into(),
        position: Some(0.85),
    });
    let mut bytes = b"\x1b[2J\x1b[H".to_vec();
    let buffer;
    {
        // A fixed viewport and vector writer never query or write to a real terminal.
        let backend = CrosstermBackend::new(&mut bytes);
        let mut term = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fixed(Rect::new(0, 0, case.size.0, case.size.1)),
            },
        )
        .unwrap();
        let mut cache = tui::TextCache::default();
        buffer = term
            .draw(|frame| {
                tui::draw_cached(frame, &status, &screen, &help, &feedback, &mut cache, None);
                if let Some(panel) = &panel {
                    tui::command_panel_for(
                        frame,
                        feedback.screen_content_area(frame.area(), &screen, &help),
                        &screen,
                        panel,
                        &help,
                    );
                }
                if let Some(value) = &value {
                    tui::value_popup(frame, value);
                }
                if let Some(controls) = &pattern_controls {
                    tui::pattern_controls_in(
                        frame,
                        feedback.screen_content_area(frame.area(), &screen, &help),
                        &screen,
                        controls,
                    );
                }
            })
            .unwrap()
            .buffer
            .clone();
    }
    bytes.extend_from_slice(b"\x1b[0m\x1b[?25h");
    (bytes, buffer)
}

fn check_frame(case: Case, buffer: &Buffer) {
    let rows = buffer
        .content()
        .chunks(case.size.0 as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), case.size.1 as usize);
    let text = rows.join("\n");
    let require = |label: &str| {
        assert!(
            text.contains(label),
            "{} clips required text {label:?}\n{text}",
            case.name()
        )
    };
    match case.mode {
        Mode::RepeatGrid
        | Mode::RepeatGroup
        | Mode::RepeatPanel
        | Mode::RepeatPattern
        | Mode::RepeatFallback => {
            require("ROLL");
            require("roll off");
            if case.mode == Mode::RepeatFallback {
                require("1 bar");
            }
        }
        Mode::Picker | Mode::PickerName | Mode::SmcProjectOn | Mode::SmcProjectOff => {
            require("PROJECT")
        }
        Mode::PanelMain
        | Mode::PanelContext
        | Mode::PanelQuestion
        | Mode::PanelTargets
        | Mode::PanelUnavailable
        | Mode::PanelImageOn
        | Mode::PanelImageOff => require(" │ "),
        Mode::PatternOverviewAbsent
        | Mode::PatternOverviewEmpty
        | Mode::PatternOverviewStraight
        | Mode::PatternOverviewTriplet
        | Mode::PatternOverviewOffGrid
        | Mode::PatternOverviewMultiple
        | Mode::PatternOverviewVelocity
        | Mode::PatternOverviewHiddenHit
        | Mode::PatternOverviewSafety => require("F5 PATTERN"),
        Mode::PatternStepEmpty
        | Mode::PatternStepStraight
        | Mode::PatternStepTriplet
        | Mode::PatternStepOffGrid
        | Mode::PatternStepMultiple
        | Mode::PatternStepCursor
        | Mode::PatternStepTarget
        | Mode::PatternStepAdd
        | Mode::PatternStepSafety => require("STEP · pads = sounds"),
        Mode::PatternStepSteps => require("STEP · pads = steps of rec-20261031-200404"),
        Mode::PatternStepSounds => require("STEP · pads = sounds"),
        Mode::PatternStepFinePage => require("STEP · pads = steps of kick"),
        Mode::Help
        | Mode::HelpKeys
        | Mode::PatternHelp
        | Mode::PatternHelpKeys
        | Mode::Messages => {
            require("THIS SCREEN");
            require("KEYS");
            require("MESSAGES");
            match case.mode {
                Mode::Help if case.screen == Screen::Pads => {
                    require("[THIS SCREEN]");
                    require("Play pads");
                    require("Pad setup");
                }
                Mode::HelpKeys => {
                    require("[KEYS]");
                    require("PADS · PLAY");
                }
                Mode::PatternHelp => {
                    require("Record a beat");
                    require("Bars, tempo, grid");
                }
                Mode::PatternHelpKeys => require("PATTERN · "),
                _ => {}
            }
        }
        _ => assert!(
            rows[1].contains(case.screen.title()) || rows[1].contains("F5 PATTERN"),
            "{} loses screen identity: {}",
            case.name(),
            rows[1]
        ),
    }
    match case.mode {
        Mode::PanelEdit => {
            require("[Edit]");
            require("tone");
        }
        // A work mode keeps the framed cells. P1 wraps its exit label by words.
        // The keyboard needs no PAD BANK route; the SMC-PAD line has it (layout_216).
        Mode::PanelMarkOn | Mode::PanelMarkOff => {
            require("mark");
            require("┌1─");
        }
        Mode::PanelPlaceOn | Mode::PanelPlaceOff => {
            require("place");
            require("┌1─");
        }
        Mode::PanelEraseOn | Mode::PanelEraseOff => {
            require("erase");
            require("┌1─");
        }
        Mode::PanelToPadsOn | Mode::PanelToPadsOff => {
            require("TO PADS");
            require("by hand");
            require("cancel");
        }
        Mode::PanelManualOn | Mode::PanelManualOff => {
            // by hand has nothing to apply; P1 reads "place off" (222)
            require("TO PADS");
            require("by hand");
            require("place");
        }

        Mode::PanelMain | Mode::PanelImageOn | Mode::PanelImageOff => {
            require("‹ Screens · [");
            require("screens");
            require("redo");
        }
        Mode::PatternActions => {
            require("[Pattern]");
            require("metro");
        }
        Mode::PatternActionsStep => {
            require("STEP");
            // Framed cells wrap a label by words: P1 reads "place off" over two lines.
            require("place");
            require("undo");
            require("┌1─");
        }
        Mode::PatternKnobs => {
            require("F5 PATTERN");
            require("quantize");
            require("strength");
        }
        Mode::PanelContext => {
            require("[Screens]");
            require("files");
            require("exit");
            require("redo");
        }
        Mode::PanelTargets => {
            require("pads 1-4: playing layer");
            require("redo");
            // Chop opens the placement by hand: P1 ends it, and nothing waits for apply (222)
            require(if case.screen == Screen::Chop {
                "place"
            } else {
                "cancel"
            });
        }
        Mode::PanelQuestion => {
            require("ASK");
            require("KB");
            require("PANEL │ QUESTION");
            require("yes");
        }
        Mode::PanelUnavailable => {
            require("redo");
        }
        Mode::PanelDisconnected => assert!(!text.contains("‹ screens"), "{text}"),
        Mode::QuietEmpty => require("—"),
        Mode::ClipEvent => require("CLIP +01:02:03"),
        Mode::LongLabels => {
            require("whole file");
            require(if case.size.0 == 80 {
                "warm…"
            } else {
                "warm dusty snare…"
            });
            require("Save failed");
        }
        Mode::Tone | Mode::Envelope | Mode::Filter | Mode::Source | Mode::Sends => require("EDIT"),
        Mode::HitEdit => {
            require("HIT");
            require("30 dB");
        }
        Mode::Bounds => {
            require("EDIT · BOUNDS");
            require("─ SLICE");
            require("cursor");
        }
        Mode::PitchGateOff | Mode::PitchGateA1 | Mode::PitchGateSource | Mode::PitchGatePitch => {
            let (label, explanation) = match case.mode {
                Mode::PitchGateOff => ("PG off", "PG off, manual unchanged"),
                Mode::PitchGateA1 => ("PG A1", "PG on: A1 only, manual unchanged"),
                Mode::PitchGateSource => ("PG n/a", "PG on: needs linked slice, manual unchanged"),
                Mode::PitchGatePitch => ("PG n/a", "PG on: needs Pitch > 0, manual unchanged"),
                _ => unreachable!(),
            };
            let mode = rows.iter().find(|row| row.contains("mode ")).unwrap();
            assert_eq!(
                mode.contains(label),
                case.mode != Mode::PitchGatePitch,
                "{text}"
            );
            let detail = match (case.size.0, case.mode) {
                (80, Mode::PitchGateSource) => "PG on: needs slice",
                (_, Mode::PitchGateSource) => "PG on: needs linked slice",
                (_, Mode::PitchGatePitch) => "PG on: needs Pitch > 0",
                (_, Mode::PitchGateA1) => "PG on: A1 only",
                _ => "PG off",
            };
            assert!(rows.iter().any(|row| row.contains(detail)), "{text}");
            // the help row explains Pitch Gate only for a linked slice with it on
            let applies = matches!(case.mode, Mode::PitchGateA1 | Mode::PitchGatePitch);
            let last = &rows[case.size.1 as usize - 1];
            assert_eq!(last.contains(explanation), applies, "{text}");
            assert_eq!(last.contains("PG "), applies, "{text}");
        }
        // the lit slot is checked by colour in the tui tests (98e)
        Mode::Fx2 => {
            require("EDIT · FX 1 FX 2");
            require("─ FX 2 ·");
        }
        Mode::Mark => require("MARK"),
        Mode::Marked => require("2 MARKED"),
        Mode::File => require("IN HAND"),
        Mode::Copy => require("COPY"),
        Mode::Swap => require("SWAP"),
        Mode::Placements => {
            require("COPY");
            require("SWAP");
            require("IN HAND");
        }
        Mode::Assign | Mode::AssignOrder => require("ASSIGN"),
        Mode::Learn | Mode::MidiLearn => require("LEARN"),
        Mode::Question
        | Mode::QuestionFile
        | Mode::QuestionClear
        | Mode::QuestionCopy
        | Mode::QuestionPlan => {
            require("ASK");
            require("KB");
            require("Ctrl+Z");
        }
        Mode::QuestionProfile => {
            require("ASK");
            require("KB");
            require("learned bindings");
        }
        Mode::PickerName => require("new set"),
        Mode::Recording => {
            require("REC");
            require("rec 12s");
        }
        Mode::Value => require("volume · Master"),
        Mode::PatternCountIn => require("COUNT 4"),
        Mode::PatternRecording => require("REC A1"),
        Mode::PatternErase => {
            require("ERASE A1");
            require("1-1");
        }
        Mode::PatternFinishing => require("Finishing A1"),
        Mode::PatternErasePads => {
            require("ERASE");
            require(" hits");
        }
        Mode::PatternViewFine => {
            require("view 1/64");
            require("A1 · bar 1/2 beat 3");
        }
        Mode::PatternViewTriplet => {
            require("view 1/16 triplet");
            require("A1 · bar 1/2 beat 3");
        }
        Mode::PatternViewOffGrid | Mode::PatternViewHidden => require("~"),
        Mode::PatternViewMultiple => require(" 2"),
        Mode::PatternViewSafety => {
            require("Save failed");
            require("no audio");
            require("xruns 3");
            require("~");
        }
        Mode::PatternOverviewAbsent => require("records what you play"),
        Mode::PatternOverviewEmpty => require("writes steps"),
        Mode::PatternOverviewStraight => require("grid 1/16"),
        Mode::PatternOverviewTriplet => require("grid 1/16T"),
        Mode::PatternOverviewOffGrid | Mode::PatternOverviewHiddenHit => require("~"),
        Mode::PatternOverviewMultiple => require(" 2"),
        Mode::PatternOverviewVelocity => require("velocity"),
        Mode::PatternOverviewSafety => {
            require("Save failed");
            require("F5 PATTERN");
        }
        Mode::PatternStepEmpty => require("no hit"),
        Mode::PatternStepAdd => {
            require("vel 80");
            require("hit added");
        }
        Mode::PatternStepTriplet => require("grid 1/16T"),
        Mode::PatternStepTarget => {
            assert!(
                rows.iter()
                    .any(|row| row.contains(" Q empty") && row.contains('▶')),
                "{} has no selected Q row",
                case.name()
            );
        }
        Mode::PatternStepOffGrid => require("~"),
        Mode::PatternStepMultiple => require(" 2"),
        Mode::PatternStepSafety => require("Save failed"),
        Mode::PatternSafety => {
            require("REC A1");
            for label in [
                "Save failed",
                "no audio",
                "xruns 3",
                "no key releases: gate pads play one-shot",
            ] {
                assert!(rows[0].contains(label), "{text}");
            }
        }
        Mode::PatternControls => {
            // The fields need a valid pattern; the frame test checks them.
            require("SETUP");
        }
        Mode::Info => require("Offline fixture: the target is unchanged"),
        Mode::Done => require("Offline fixture: operation complete"),
        Mode::Warn => require("Offline fixture: wait for loading"),
        Mode::Error => require("Offline fixture: save refused"),
        Mode::Messages => require("Offline fixture: operation complete"),
        Mode::Unsaved => {
            require("*");
            assert!(!text.contains("Unsaved"));
        }
        Mode::SaveFailed => require("Save failed"),
        Mode::ExitRecovery => {
            require("Save failed · Live set");
            require("Permission denied (os error 13)");
            require("Enter: Retry Save · Esc: Back");
            require("P1: Back · P4: Retry Save");
        }
        Mode::Safety => {
            for label in [
                "Save failed",
                "no audio",
                "rec",
                "xruns 3",
                "no key releases: gate pads play one-shot",
            ] {
                assert!(
                    rows[0].contains(label),
                    "{} clips safety {label:?}: {}",
                    case.name(),
                    rows[0]
                );
            }
        }
        Mode::Device => require("▸M1"),
        Mode::Text if case.screen == Screen::Pads => require("fixture name"),
        Mode::Text => require("kick"),
        Mode::FolderPicker => require("PICK THE PROJECTS ROOT"),
        Mode::Slices128 => require("128 slices"),
        Mode::Loop => require("LOOP"),
        Mode::AsPad => require("AS PAD"),
        Mode::PatternActive | Mode::PatternStopped | Mode::PatternEmpty | Mode::PatternPending => {
            require("A1");
            require("120.0");
            let compact = rows[1].replace(' ', "");
            assert!(compact.contains("A11:1"), "{}: {}", case.name(), rows[1]);
        }
        _ => {}
    }
    if matches!(case.mode, Mode::PatternViewFine | Mode::PatternViewTriplet) {
        let header = rows
            .iter()
            .position(|row| row.contains("A1 · bar"))
            .expect("pattern header");
        let dark = ratatui::style::Color::Rgb(0x07, 0x08, 0x0A);
        let plate = ratatui::style::Color::Rgb(0xBC, 0xBC, 0xBC);
        let width = case.size.0 as usize;
        let mut columns = Vec::new();
        // the all-pads row and the selected pad's row carry the same centred plate
        for row in [header + 1, header + 2] {
            let events = &buffer.content()[row * width..(row + 1) * width];
            let lit: Vec<usize> = (0..width).filter(|&x| events[x].bg == plate).collect();
            assert_eq!(lit.len(), 3, "{} needs one three-column plate", case.name());
            assert_eq!(lit[2] - lit[0], 2, "{} splits its plate", case.name());
            assert_eq!(events[lit[0]].symbol(), " ");
            assert_eq!(events[lit[2]].symbol(), " ");
            for &x in &lit {
                assert_eq!(events[x].fg, dark, "{} loses its plate text", case.name());
            }
            assert!(
                !events.iter().any(|cell| cell.symbol() == ">"),
                "playback has no arrow"
            );
            columns.push((lit[1], events[lit[1]].symbol().to_string()));
        }
        assert_eq!(columns[0].0, columns[1].0, "{} plates differ", case.name());
        // the bank row underlines bank 1, which holds the A1 onsets
        let bank_row = rows
            .iter()
            .position(|row| row.starts_with("bank"))
            .expect("bank row");
        let underlined: String = buffer.content()[bank_row * width..(bank_row + 1) * width]
            .iter()
            .filter(|cell| cell.modifier.contains(ratatui::style::Modifier::UNDERLINED))
            .map(|cell| cell.symbol())
            .collect();
        assert_eq!(underlined, "1", "{} bank row", case.name());
        assert_eq!(columns[0].1, "■", "{} all-pads row", case.name());
        assert_eq!(
            columns[1].1,
            if case.mode == Mode::PatternViewFine {
                "■"
            } else {
                "2"
            },
            "{} pad row",
            case.name()
        );
    }
    for (index, cell) in buffer.content().iter().enumerate() {
        let x = index % case.size.0 as usize;
        assert!(
            x + ratatui::text::Line::from(cell.symbol()).width() <= case.size.0 as usize,
            "{} crosses its last column at ({x}, {}): {:?}\n{text}",
            case.name(),
            index / case.size.0 as usize,
            cell.symbol()
        );
        assert!(
            !cell.symbol().chars().any(char::is_control),
            "{} contains a text control character",
            case.name()
        );
    }
    assert!(
        rows[case.size.1 as usize - 3..]
            .iter()
            .any(|row| !row.trim().is_empty()),
        "{} loses the fixed help band",
        case.name()
    );
}

#[cfg(test)]
mod tests {
    mod one_look;

    use super::*;

    /// Scenario "Audio help names the click level controls".
    #[test]
    fn audio_help_names_the_click_level_controls() {
        for size in SIZES {
            for smc in [false, true] {
                let case = Case {
                    screen: Screen::Settings,
                    mode: Mode::Normal,
                    size,
                };
                let at = Instant::now();
                let mut app = fixture(case, at);
                app.settings_row = 4;
                app.cfg.click_level = 55;
                if smc {
                    fixture_smc_knob_strip(&mut app, at);
                }
                let rows = drawn_rows(case, app, at);
                assert!(
                    rows.iter()
                        .any(|r| r.contains("▸ click level") && r.contains("55 %")),
                    "{rows:?}"
                );
                assert!(rows.iter().any(|r| r.contains("change")), "{rows:?}");
                assert_eq!(
                    rows.iter()
                        .any(|r| r.contains("SMC-PAD E2 changes the level")),
                    smc,
                    "{rows:?}"
                );
            }
        }
    }

    #[test]
    fn smc_pad_bank_setting_fits_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Settings,
                mode: Mode::MidiTab,
                size,
            };
            let (_, frame) = render(case, &keymap);
            let text: String = frame.content().iter().map(|cell| cell.symbol()).collect();
            for label in ["SMC-PAD PAD BANK", "Hold panel", "select Off or Hold panel"] {
                assert!(text.contains(label), "{}: {label}\n{text}", case.name());
            }
            check_frame(case, &frame);
        }
    }

    #[test]
    fn controller_picker_controls_fit_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for (screen, mode, labels) in [
                (
                    Screen::Pads,
                    Mode::Picker,
                    ["↑↓ select", "Enter open", "Esc close"],
                ),
                (
                    Screen::Settings,
                    Mode::FolderPicker,
                    ["↑↓ select", "Enter pick", "Esc cancel"],
                ),
            ] {
                let case = Case { screen, mode, size };
                let (_, frame) = render(case, &keymap);
                let text = frame
                    .content()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                for label in labels {
                    assert!(text.contains(label), "{}: {label}\n{text}", case.name());
                }
                check_frame(case, &frame);
            }
            let case = Case {
                screen: Screen::Settings,
                mode: Mode::Normal,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.settings_row = 4;
            let (_, frame) = render_app(case, &keymap, app, now);
            let text = frame
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(text.contains("J L change"), "{}\n{text}", case.name());
        }
    }

    /// Scenario "Long names stay readable at both sizes".
    #[test]
    fn long_names_stay_readable_at_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let pads = Case {
                screen: Screen::Pads,
                mode: Mode::LongLabels,
                size,
            };
            let (_, frame) = render(pads, &keymap);
            check_frame(pads, &frame);

            let files = Case {
                screen: Screen::Files,
                mode: Mode::Normal,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(files, now);
            app.browser.dir = "/offline/warm dusty folder with 音 e\u{301}".into();
            let name = "warm dusty sample with 音 e\u{301} and more words.wav";
            app.browser.entries = vec![browser::Entry {
                name: name.into(),
                is_dir: false,
                favorite: None,
            }];
            app.browser.selected = 0;
            app.browser.in_hand = Some(format!("/offline/{name}").into());
            let (_, frame) = render_app(files, &keymap, app, now);
            let text = frame
                .content()
                .chunks(size.0 as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("← in hand"), "{text}");
            assert!(text.contains("warm dusty"), "{text}");
            assert!(text.contains('…'), "{text}");

            let picker = Case {
                screen: Screen::Pads,
                mode: Mode::Picker,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(picker, now);
            app.project_picker.as_mut().unwrap().entries = vec![
                "warm dusty project with 音 e\u{301} and many more words repeated to fill the screen and another long sequence of project words"
                    .into(),
            ];
            let (_, frame) = render_app(picker, &keymap, app, now);
            let text = frame
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(text.contains("warm dusty project"), "{text}");
            assert!(text.contains('…'), "{text}");
        }
    }

    /// Scenario "Screen words name the same concepts".
    #[test]
    fn screen_words_name_the_same_concepts() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for screen in Screen::ALL {
                let case = Case {
                    screen,
                    size,
                    mode: Mode::Normal,
                };
                let (_, buffer) = render(case, &keymap);
                let text = buffer
                    .content()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(!text.contains("rhythm"), "{}", case.name());
                assert!(text.contains("PATTERN"), "{}", case.name());
            }
            let case = Case {
                screen: Screen::Settings,
                size,
                mode: Mode::MidiLearn,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.learning = Some(learn::Learning::new(action_info("screen.pattern")));
            let (_, buffer) = render_app(case, &keymap, app, now);
            let text = buffer
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(text.contains("pattern"), "{}", case.name());
            assert!(!text.contains("rhythm"), "{}", case.name());
            assert_eq!(action_info("screen.pattern").group, input::Group::Global);
        }
    }

    /// Scenario "Pattern warnings explain limits without claiming success".
    #[test]
    fn pattern_warning_recovery_and_safety_remain_visible_with_long_project_names() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for screen in Screen::ALL {
            for size in SIZES {
                for cause in ["phase", "newer", "full", "overflow"] {
                    for controls in [false, true] {
                        let case = Case {
                            screen,
                            size,
                            mode: Mode::PatternSafety,
                        };
                        let now = Instant::now();
                        let mut app = fixture(case, now);
                        app.project = Some(Project {
                            name: "very long owner project ".repeat(12),
                            folder: "/offline/project".into(),
                        });
                        let (audio, mut rt) = audio::offline(48000);
                        app.audio = Some(audio);
                        let raw = session::PatternState {
                            slot: "A1".into(),
                            bars: 1,
                            quantize: "off".into(),
                            strength: 100,
                            hits: if cause == "full" {
                                vec![[5000, 127, 1, 0]; 4096]
                            } else {
                                vec![]
                            },
                        };
                        let rows = (0..raw.hits.len())
                            .map(|slot| {
                                engine::pattern::PlaybackRow::existing(
                                    engine::pattern::RowId::new(slot, 1).unwrap(),
                                )
                            })
                            .collect::<Vec<_>>();
                        let pattern = app.pads.restore_recorded_pattern(&raw, &rows).unwrap();
                        app.send(pattern);
                        rt.process(&mut [], &mut []);
                        app.send(Command::TransportPlay);
                        assert!(
                            app.try_send(Command::PatternRecordStart { pass: 1 }),
                            "{screen:?}/{cause}/{controls}: pending {}, recording {:?}, accepted {:?}",
                            app.pending_audio.len(),
                            app.recording,
                            app.pattern_record_state()
                        );
                        rt.process(&mut [], &mut []);
                        if matches!(cause, "newer" | "full" | "overflow") {
                            for _ in 0..if cause == "overflow" { 640 } else { 1 } {
                                assert!(app.try_send(Command::PadPress {
                                    pad: 0,
                                    velocity: 1.0
                                }));
                            }
                            for _ in 0..3 {
                                rt.process(&mut [0.0; 128], &mut [0.0; 128]);
                            }
                            app.flush_audio();
                        }
                        if cause == "newer" {
                            app.send(Command::PatternRecordEnd { pass: 1 });
                            rt.process(&mut [], &mut []);
                            app.flush_audio();
                            rt.process(&mut [], &mut []);
                            assert_eq!(app.history.len(), 1);
                            let before = app.before();
                            app.pads.volume_db[5] -= 1;
                            app.note_step(before, "pad.5.volume".into());
                            assert_eq!(app.history.len(), 2);
                            app.apply(Action::PatternUndo);
                            assert_eq!(app.history.len(), 2);
                        } else if cause == "phase" {
                            app.apply(Action::PatternControls);
                            app.apply(Action::PatternValueInc);
                        }
                        // the newest notice: a pass that ended first has its own Done notice
                        let warning = app.notices.history().front().unwrap().clone();
                        assert_eq!(warning.level, Level::Warn, "{cause}: {warning:?}");
                        let expected = match cause {
                            "phase" => "idle",
                            "newer" => "newer",
                            "full" => "row-limit refusals",
                            _ => "omitted onsets",
                        };
                        // an interrupted take gives one count of lost hits (220)
                        assert!(
                            warning.text.contains(expected) || warning.text.contains("hits lost"),
                            "{cause}: {}",
                            warning.text
                        );
                        if cause == "full" {
                            assert_eq!(app.pads.pattern.as_ref().unwrap().hits.len(), 4096);
                            assert_eq!(app.pattern_record_state().unwrap().captured_onsets, 0);
                        }
                        if cause == "overflow" {
                            assert_eq!(app.pads.pattern.as_ref().unwrap().hits.len(), 512);
                            assert_eq!(app.pattern_record_state().unwrap().dropped_onsets, 128);
                        }
                        if app.pattern_panel.is_some() != controls {
                            app.apply(Action::PatternControls);
                        }
                        let (_, frame) =
                            render_app(case, &keymap, app, now + Duration::from_millis(1));
                        let rows = frame
                            .content()
                            .chunks(size.0 as usize)
                            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                            .collect::<Vec<_>>();
                        let text = rows.join("\n");
                        for safety in [
                            "Save failed",
                            "no audio",
                            "xruns 3",
                            "no key releases: gate pads play one-shot",
                        ] {
                            assert!(
                                rows[0].contains(safety),
                                "{screen:?}/{cause}/{controls}: {text}"
                            );
                        }
                        assert!(
                            rows[size.1 as usize - 4].contains(&warning.text),
                            "{screen:?}/{cause}/{controls}: {text}"
                        );
                        // Setup opens the Pattern screen, whose header shows the pass badge (175).
                        assert!(
                            rows[1].contains(if cause == "newer" { "A1" } else { "REC A1" })
                                || rows[1].contains("F5 PATTERN"),
                            "{text}"
                        );
                        assert!(
                            text.contains(if controls {
                                "close"
                            } else if cause == "newer" {
                                "record A1"
                            } else {
                                "end A1"
                            }),
                            "{text}"
                        );
                        check_frame(
                            Case {
                                mode: Mode::Normal,
                                ..case
                            },
                            &frame,
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn pattern_short_help_uses_effective_edit_keys_none_and_visible_arrow_bindings() {
        for screen in Screen::ALL {
            for size in SIZES {
                for removed in [false, true] {
                    let (mut keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
                    keymap
                        .overlay(if removed {
                            r#"[edit]
"Ctrl+R"="none"
"Alt+E"="none"
"Alt+Z"="none"
I="none"
K="none"
Up="none"
Down="none"
J="none"
L="none"
Left="none"
Right="none"
"#
                        } else {
                            r#"[edit]
"Ctrl+R"="none"
"Alt+E"="pattern.record"
"Alt+Z"="none"
"Ctrl+J"="pattern.erase"
"Ctrl+U"="pattern.undo"
I="none"
K="none"
J="none"
L="none"
"#
                        })
                        .unwrap();
                    let case = Case {
                        screen,
                        size,
                        mode: Mode::PatternRecording,
                    };
                    let now = Instant::now();
                    let mut app = fixture(case, now);
                    app.edit = true;
                    let groups =
                        app.pattern_help_groups(&keymap, vec![], app.pattern_record_state(), true);
                    assert_eq!(
                        groups[0].items,
                        vec![
                            (
                                if removed { "none" } else { "Alt E" }.into(),
                                "end A1".into()
                            ),
                            (
                                if removed { "none" } else { "Ctrl J" }.into(),
                                "erase pads".into()
                            ),
                            (
                                if removed { "none" } else { "Ctrl U" }.into(),
                                "pass undo".into()
                            )
                        ]
                    );
                    let (_, frame) = render_app(case, &keymap, app, now);
                    let text = frame
                        .content()
                        .chunks(size.0 as usize)
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    for role in ["end A1", "erase pads", "pass undo"] {
                        assert!(text.contains(role), "{screen:?}/{removed}: {text}");
                    }
                    if removed {
                        assert!(text.matches("none").count() >= 3, "{text}");
                    } else {
                        for key in ["Alt E", "Ctrl J", "Ctrl U"] {
                            assert!(text.contains(key), "{text}");
                        }
                    }
                    let mut app = fixture(case, now);
                    app.apply(Action::PatternControls);
                    let controls = app.pattern_controls_view(&keymap).unwrap();
                    if removed {
                        assert_eq!(controls.controls[0], "none select  none change");
                    } else {
                        for key in ["↑", "↓", "←", "→"] {
                            assert!(controls.controls[0].contains(key));
                        }
                    }
                    let (_, frame) = render_app(case, &keymap, app, now);
                    let text = frame
                        .content()
                        .chunks(size.0 as usize)
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    // The setup focus names its keys in the help band (175).
                    assert!(text.contains("select") && text.contains("change"), "{text}");
                    if removed {
                        assert!(text.contains("none"), "{text}");
                    }
                    check_frame(
                        Case {
                            mode: Mode::Normal,
                            ..case
                        },
                        &frame,
                    );
                }
            }
        }
    }

    /// Scenario "Catalogue includes recording states and safety combinations".
    #[test]
    fn recording_feedback_catalogue_has_phases_controls_blockers_and_safety() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/screens/recording");
        std::fs::create_dir_all(&directory).unwrap();
        let mut count = 0;
        for screen in Screen::ALL {
            for size in SIZES {
                for mode in [
                    Mode::PatternCountIn,
                    Mode::PatternRecording,
                    Mode::PatternErase,
                    Mode::PatternFinishing,
                ] {
                    let case = Case { screen, size, mode };
                    let label = match mode {
                        Mode::PatternCountIn => "COUNT 4",
                        Mode::PatternRecording => "REC A1",
                        Mode::PatternErase => "ERASE A1",
                        _ => "Finishing A1",
                    };
                    for layer in ["hidden", "edit", "controls", "question"] {
                        let now = Instant::now();
                        let mut app = fixture(case, now);
                        match layer {
                            "hidden" => app.ui.hide_pads = true,
                            "edit" => app.edit = true,
                            "controls" => {
                                app.apply(Action::PatternControls);
                            }
                            "question" => {
                                app.ask = Some(Ask::ResetPads {
                                    pads: vec![0],
                                    lines: vec![
                                        "Reset this pad?".into(),
                                        "Enter: reset · Esc: keep".into(),
                                    ],
                                })
                            }
                            _ => unreachable!(),
                        }
                        // Setup opens the Pattern screen, which the Pads frame draws (175).
                        let shown = if layer == "controls" {
                            Case {
                                screen: Screen::Pads,
                                ..case
                            }
                        } else {
                            case
                        };
                        let mut reference = fixture(case, now);
                        reference.ui.hide_pads = app.ui.hide_pads;
                        reference.edit = app.edit;
                        let (_, baseline) = render_app(case, &keymap, reference, now);
                        let (bytes, frame) = render_app(shown, &keymap, app, now);
                        check_frame(
                            Case {
                                mode: Mode::Normal,
                                ..case
                            },
                            &frame,
                        );
                        let rows: Vec<String> = frame
                            .content()
                            .chunks(size.0 as usize)
                            .map(|r| r.iter().map(|c| c.symbol()).collect())
                            .collect();
                        // Setup opens the Pattern screen from every screen (175).
                        let title = if layer == "controls" {
                            "F5 PATTERN"
                        } else {
                            label
                        };
                        assert!(
                            rows[1].contains(title),
                            "{screen:?}/{mode:?}/{layer}: {}",
                            rows.join("\n")
                        );
                        if layer == "controls" {
                            assert!(rows[1].contains("SETUP"));
                        }
                        if layer == "question" {
                            assert!(rows[1].contains("ASK"), "{}", rows[1]);
                            assert!(rows.iter().any(|r| r.contains("Reset this pad?")));
                        }
                        // The Pattern screen keeps the status row; the body is its own.
                        let fixed: &[u16] = if layer == "controls" {
                            &[0]
                        } else {
                            &[0, 2, 3]
                        };
                        for &y in fixed {
                            for x in 0..size.0 {
                                assert_eq!(
                                    frame[(x, y)],
                                    baseline[(x, y)],
                                    "{screen:?}/{mode:?}/{layer}: fixed cell {x},{y} outside the controls"
                                );
                            }
                        }
                        std::fs::write(
                            directory.join(format!("{}-{layer}.ansi", case.name())),
                            bytes,
                        )
                        .unwrap();
                        count += 1;
                    }
                }
                let case = Case {
                    screen,
                    size,
                    mode: Mode::PatternSafety,
                };
                let (bytes, frame) = render(case, &keymap);
                check_frame(case, &frame);
                std::fs::write(directory.join(case.name()), bytes).unwrap();
            }
        }
        assert_eq!(count, Screen::ALL.len() * SIZES.len() * 4 * 4);
        println!("Recording: {count} additional phase/overlay frames and 10 safety frames");
    }

    /// Scenario "Pattern controls fit without moving the pads".
    #[test]
    fn pattern_panel_preserves_grid_cells_and_safety_at_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for screen in Screen::ALL {
            for size in SIZES {
                for safety in [false, true] {
                    let case = Case {
                        screen,
                        size,
                        mode: if safety { Mode::Safety } else { Mode::Normal },
                    };
                    let now = Instant::now();
                    let mut app = fixture(case, now);
                    app.apply(Action::PatternControls);
                    assert!(app.pattern_view.overview, "{screen:?}");
                    // Setup opens the Pattern screen, which the Pads frame draws.
                    let shown = Case {
                        screen: Screen::Pads,
                        ..case
                    };
                    let text = screen_text(shown, &keymap, app, now);
                    let rows = text.lines().collect::<Vec<_>>();
                    assert!(
                        rows[1].contains("F5 PATTERN") && rows[1].contains("SETUP"),
                        "{text}"
                    );
                    assert!(text.contains("[bars "), "the focused field shows: {text}");
                    for label in ["record quantize", "strength", "clear"] {
                        assert!(text.contains(label), "{label}: {text}");
                    }
                    if safety {
                        assert!(rows[0].contains("Save failed"), "{}", rows[0]);
                    }
                    let mut closed = fixture(case, now);
                    closed.apply(Action::PatternControls);
                    closed.apply(Action::Back);
                    let text = screen_text(shown, &keymap, closed, now);
                    assert!(
                        !text.contains("SETUP") && text.contains(" setup  bars"),
                        "{text}"
                    );
                }
            }
        }
    }

    /// Scenario "Setup line focus shows its badge and keys".
    #[test]
    fn setup_line_focus_shows_its_badge_and_keys() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.apply(Action::PatternControls);
            app.apply(Action::PatternParamNext);
            let text = screen_text(case, &keymap, app, now);
            let rows = text.lines().collect::<Vec<_>>();
            assert!(rows[1].contains("SETUP"), "{size:?}: {}", rows[1]);
            assert!(text.contains("[record quantize"), "{size:?}: {text}");
            assert!(
                rows.iter()
                    .any(|row| row.contains(" setup  bars") && row.contains("clear")),
                "{size:?}: the focused line fits whole: {text}"
            );
            let help = rows[usize::from(size.1) - 3..].join("\n");
            for key in ["I K", "J L", "Esc", " N "] {
                assert!(help.contains(key), "{size:?} {key}: {help}");
            }
        }
    }

    /// Scenario "Pattern labels and hints stay whole".
    #[test]
    fn pattern_labels_and_hints_stay_whole() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                size,
                mode: Mode::Normal,
            };
            let now = Instant::now();
            let text = |app: App| -> String {
                let (_, frame) = render_app(case, &keymap, app, now);
                frame
                    .content()
                    .chunks(size.0 as usize)
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let make = || {
                let mut app = fixture(case, now);
                app.pads.pattern = Some(session::PatternState {
                    slot: "A1".into(),
                    bars: 1,
                    quantize: "1/4".into(),
                    strength: 100,
                    hits: vec![[0, 4, 90, 0], [960, 4, 90, 0], [1920, 5, 90, 0]],
                });
                app.pads.selected = 4;
                app
            };
            let shown = text(make());
            assert!(
                shown.contains("pad Q "),
                "{size:?}: the whole label\n{shown}"
            );
            for (rows, hint) in [(1, "next hits"), (2, "next hits, step 10"), (3, "Enter")] {
                let mut app = make();
                app.apply(Action::PatternControls);
                for _ in 0..rows {
                    app.apply(Action::PatternParamNext);
                }
                let shown = text(app);
                assert!(shown.contains(hint), "{size:?}: {hint}\n{shown}");
                // N also closes the focus (175), so the keys read Enter Esc N.
                let enter = if rows == 3 {
                    "Enter clear"
                } else {
                    "Enter Esc N close"
                };
                assert!(shown.contains(enter), "{size:?}: {enter}\n{shown}");
            }
        }
    }

    #[test]
    fn long_assignment_target_names_stay_in_the_sidebar() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Chop,
                mode: Mode::AssignOrder,
                size,
            };
            let (_, buffer) = render(case, &keymap);
            check_frame(case, &buffer);
            let rows = buffer
                .content()
                .chunks(size.0 as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>();
            let text = rows.join("\n");
            for name in ["kick", "snare", "音", "e\u{301} sample"] {
                assert!(
                    text.contains(name),
                    "a target name disappeared: {name}\n{text}"
                );
            }
        }
    }

    /// Scenario "Pattern titles retain safety and actual playback slots".
    #[test]
    fn pattern_titles_retain_safety_and_actual_playback_slots() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for case in matrix() {
            let now = Instant::now();
            let mut app = fixture(case, now);
            if !matches!(
                case.mode,
                Mode::PatternViewFine
                    | Mode::PatternViewTriplet
                    | Mode::PatternViewOffGrid
                    | Mode::PatternViewMultiple
                    | Mode::PatternViewHidden
                    | Mode::PatternViewSafety
                    | Mode::PatternOverviewAbsent
                    | Mode::PatternOverviewEmpty
                    | Mode::PatternOverviewStraight
                    | Mode::PatternOverviewTriplet
                    | Mode::PatternOverviewOffGrid
                    | Mode::PatternOverviewMultiple
                    | Mode::PatternOverviewVelocity
                    | Mode::PatternOverviewHiddenHit
                    | Mode::PatternOverviewSafety
                    | Mode::PatternStepEmpty
                    | Mode::PatternStepStraight
                    | Mode::PatternStepTriplet
                    | Mode::PatternStepOffGrid
                    | Mode::PatternStepMultiple
                    | Mode::PatternStepCursor
                    | Mode::PatternStepTarget
                    | Mode::PatternStepAdd
                    | Mode::PatternStepSafety
                    | Mode::PatternStepSteps
                    | Mode::PatternStepSounds
                    | Mode::PatternStepFinePage
                    | Mode::RepeatGrid
                    | Mode::RepeatGroup
                    | Mode::RepeatPanel
                    | Mode::RepeatPattern
                    | Mode::RepeatFallback
            ) && !app
                .pattern_record_state()
                .is_some_and(|state| state.phase != engine::capture::Phase::Idle)
            {
                add_pattern(&mut app, Mode::PatternActive);
            }
            let (_, buffer) = render_app(case, &keymap, app, now);
            check_frame(case, &buffer);
            if !matches!(
                case.mode,
                Mode::Help
                    | Mode::HelpKeys
                    | Mode::PatternHelp
                    | Mode::PatternHelpKeys
                    | Mode::Messages
                    | Mode::Picker
                    | Mode::PickerName
            ) {
                let title = buffer.content()[case.size.0 as usize..2 * case.size.0 as usize]
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(
                    title.contains("A1") || title.contains("F5 PATTERN"),
                    "{} loses pattern identity: {title}",
                    case.name()
                );
            }
            if case.screen == Screen::Pads && case.mode == Mode::Normal {
                let title = &buffer.content()[case.size.0 as usize..2 * case.size.0 as usize];
                let text = title.iter().map(|cell| cell.symbol()).collect::<String>();
                let start = text.find(" PLAY").unwrap();
                assert_eq!(
                    title[start..start + 10]
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>(),
                    " PLAY ▶   "
                );
            }
        }
    }

    /// Scenario "Pitch Gate explanations fit the existing frame".
    /// Scenario "Pitch Gate help row appears only where it applies".
    #[test]
    fn pitch_gate_explanations_fit_the_existing_frame() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/screens");
        std::fs::create_dir_all(&directory).unwrap();
        let mut count = 0;
        for size in SIZES {
            for mode in [
                Mode::PitchGateOff,
                Mode::PitchGateA1,
                Mode::PitchGateSource,
                Mode::PitchGatePitch,
            ] {
                for hidden in [false, true] {
                    for page in
                        std::iter::once(None).chain(pads::page_names().into_iter().map(Some))
                    {
                        for safety in [false, true] {
                            let case = Case {
                                screen: Screen::Pads,
                                mode: if safety { Mode::Safety } else { Mode::Normal },
                                size,
                            };
                            let now = Instant::now();
                            let make_app = || {
                                let mut app = fixture(case, now);
                                app.ui.hide_pads = hidden;
                                app.edit = page.is_some();
                                if let Some(page) = page {
                                    let index =
                                        pads::page_names().iter().position(|p| *p == page).unwrap();
                                    app.pads.set_page_pos(
                                        (index as f32 + 0.5) / pads::page_names().len() as f32,
                                    );
                                }
                                app
                            };
                            let mut app = make_app();
                            set_pitch_gate_fixture(&mut app, mode);
                            // F1 gives the state and its reason for every pad
                            let f1 = app
                                .full_help_recording_keys(&keymap, true, None)
                                .into_iter()
                                .map(|(_, text)| text)
                                .collect::<Vec<_>>()
                                .join("\n");
                            let description = match mode {
                                Mode::PitchGateOff => "PG off",
                                Mode::PitchGateA1 => "PG on: A1 only",
                                Mode::PitchGateSource => "PG on: needs linked slice",
                                _ => "PG on: needs Pitch > 0",
                            };
                            assert!(f1.contains(description), "{mode:?}: {f1}");
                            let (bytes, before) = render_app(case, &keymap, app, now);
                            check_frame(case, &before);
                            let rows = before
                                .content()
                                .chunks(size.0 as usize)
                                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                                .collect::<Vec<_>>();
                            let (label, reason) = match mode {
                                Mode::PitchGateOff => ("PG off", "PG off, manual unchanged"),
                                Mode::PitchGateA1 => ("PG A1", "PG on: A1 only, manual unchanged"),
                                Mode::PitchGateSource => {
                                    ("PG n/a", "PG on: needs linked slice, manual unchanged")
                                }
                                Mode::PitchGatePitch => {
                                    ("PG n/a", "PG on: needs Pitch > 0, manual unchanged")
                                }
                                _ => unreachable!(),
                            };
                            let mode_row = rows.iter().find(|row| row.contains("mode ")).unwrap();
                            assert_eq!(
                                mode_row.contains(label),
                                mode != Mode::PitchGatePitch,
                                "{rows:?}"
                            );
                            let panel_detail = if size.0 == 80 && mode == Mode::PitchGateSource {
                                "PG on: needs slice"
                            } else {
                                description
                            };
                            assert!(
                                rows.iter().any(|row| row.contains(panel_detail)),
                                "{rows:?}"
                            );
                            let applies = matches!(mode, Mode::PitchGateA1 | Mode::PitchGatePitch);
                            assert_eq!(
                                rows[size.1 as usize - 1].contains(reason),
                                applies,
                                "{rows:?}"
                            );
                            assert!(!rows[1].contains("PG"));
                            let (_, reference) = render_app(case, &keymap, make_app(), now);
                            let reference_rows = reference
                                .content()
                                .chunks(size.0 as usize)
                                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                                .collect::<Vec<_>>();
                            for word in ["mode ", "scope ", "volume ", "pitch "] {
                                assert_eq!(
                                    rows.iter().position(|row| row.contains(word)),
                                    reference_rows.iter().position(|row| row.contains(word)),
                                    "fixed {word} row"
                                );
                            }
                            if let Some(page) = page {
                                assert!(rows.join("\n").contains(&format!("EDIT · {page}")));
                            }
                            let name = format!(
                                "pads-{}-{}-{}-{}-{}x{}.ansi",
                                mode.name(),
                                if hidden { "hidden" } else { "shown" },
                                page.unwrap_or("closed"),
                                if safety { "safety" } else { "normal" },
                                size.0,
                                size.1
                            );
                            std::fs::write(directory.join(name), bytes).unwrap();
                            count += 1;
                        }
                    }
                }
            }
        }
        println!("Pitch Gate: {count} additional ANSI frames with fixed rows and safety checks");
    }

    const PATTERN_VIEW_MODES: [Mode; 6] = [
        Mode::PatternViewFine,
        Mode::PatternViewTriplet,
        Mode::PatternViewOffGrid,
        Mode::PatternViewMultiple,
        Mode::PatternViewHidden,
        Mode::PatternViewSafety,
    ];

    #[test]
    fn sound_strip_names_hidden_sounding_pads() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for (size, count, heads) in [
            ((80, 26), "+ 2 more · 3, 4", 3),
            ((120, 40), "+ 1 more · 3", 4),
        ] {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::SourceOverflow,
                size,
            };
            let (_, buffer) = render(case, &keymap);
            let rows = buffer
                .content()
                .chunks(usize::from(size.0))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>();
            let start = rows.iter().position(|row| row.contains("Sound ·")).unwrap();
            let end = rows.iter().position(|row| row.contains("bank [")).unwrap();
            let strip = rows[start..end].join("\n");
            assert!(strip.contains(count), "{strip}");
            assert!(strip.contains("noise.wav"), "{strip}");
            assert_eq!(strip.contains("hat.wav"), size.0 == 120, "{strip}");
            assert!(
                strip
                    .lines()
                    .map(|row| row.matches('│').count())
                    .sum::<usize>()
                    >= heads,
                "{strip}"
            );
        }
    }

    #[test]
    fn sound_strip_catalogue_shows_live_silent_and_pinned_states() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for (mode, status) in [
                (Mode::SourceLive, "3 voices"),
                (Mode::SourceSilent, "silent"),
                (Mode::SourcePinned, "pinned"),
            ] {
                let case = Case {
                    screen: Screen::Pads,
                    mode,
                    size,
                };
                let (_, frame) = render(case, &keymap);
                let header = frame
                    .content()
                    .chunks(usize::from(size.0))
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                    .find(|row| row.starts_with("Sound ·"))
                    .unwrap();
                assert!(
                    header.contains("break.wav") && header.contains(status),
                    "{header}"
                );
            }
        }
    }

    #[test]
    fn rhythm_shows_other_pad_rows_when_space_permits() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::SourceRhythm,
                size,
            };
            let (_, buffer) = render(case, &keymap);
            let rows = buffer
                .content()
                .chunks(usize::from(size.0))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>();
            assert!(rows.iter().any(|row| row.starts_with("Rhythm · A1")));
            assert!(rows.iter().any(|row| row.starts_with("pad 1")));
            if size.0 == 120 {
                for name in ["pad 2", "pad 3"] {
                    let line = rows.iter().position(|row| row.starts_with(name)).unwrap();
                    assert!(rows[line].contains('■'));
                    assert!(
                        buffer
                            .content()
                            .chunks(usize::from(size.0))
                            .nth(line)
                            .unwrap()
                            .iter()
                            .any(|cell| cell.modifier.contains(ratatui::style::Modifier::BOLD))
                    );
                }
            }
        }
    }

    /// Scenario "Compact Rhythm keeps its rows and MIDI roles".
    #[test]
    fn compact_rhythm_keeps_its_rows_and_midi_roles() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let now = Instant::now();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::SourceRhythm,
            size: (80, 26),
        };
        let make = || {
            let mut app = fixture(case, now);
            fixture_smc_knob_strip(&mut app, now);
            app.post_system_notice(Level::Warn, ("Check the session.".into(), now));
            app
        };
        let rows = |app| {
            render_app(case, &keymap, app, now)
                .1
                .content()
                .chunks(80)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
        };
        for present in [None, Some(false), Some(true)] {
            let mut app = make();
            match present {
                None => app.pads.pattern = None,
                Some(false) => app.pads.pattern.as_mut().unwrap().hits.clear(),
                Some(true) => {}
            }
            let rows = rows(app);
            assert_eq!(
                rows.iter().filter(|row| row.starts_with('┌')).count(),
                4,
                "{rows:?}"
            );
            match present {
                None => assert!(rows[2].contains("F5 pattern")),
                Some(_) => {
                    assert!(rows[2].starts_with("Rhythm · A1"), "{rows:?}");
                    assert!(rows[3].starts_with("all"), "{rows:?}");
                    assert!(rows[4].starts_with("pad 1"), "{rows:?}");
                }
            }
            assert!(rows[22].contains("! Check the session."), "{rows:?}");
            assert!(rows[23].contains("B1 7") && rows[23].contains("B2 8 master"));
            let roles = rows[25].chars().take(40).collect::<String>();
            for knob in [3, 4, 1, 2] {
                assert!(roles.contains(&format!("{knob} ")), "{roles}");
            }
        }
        let mut edit = make();
        edit.apply(Action::PadEdit);
        let rows = rows(edit);
        assert!(!rows[2].starts_with("Rhythm"), "{rows:?}");
        assert!(rows[22].starts_with("B1 7"), "{rows:?}");
    }

    /// Scenario "Catalogue covers the pattern view".
    #[test]
    fn catalogue_covers_the_pattern_view() {
        let cases = matrix();
        for mode in PATTERN_VIEW_MODES {
            for size in SIZES {
                assert!(
                    cases.iter().any(|case| case.screen == Screen::Pads
                        && case.mode == mode
                        && case.size == size),
                    "{mode:?} at {size:?}"
                );
            }
        }
        // a missing pattern-view entry fails coverage
        let mut missing = cases.clone();
        let gone = missing
            .iter()
            .position(|case| case.mode == Mode::PatternViewTriplet)
            .unwrap();
        let case = missing.remove(gone);
        assert!(validate(&missing).unwrap_err().contains(&case.name()));
        // offline fixtures: repeatable bytes, no devices, no project writes
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for case in cases
            .iter()
            .filter(|case| PATTERN_VIEW_MODES.contains(&case.mode))
        {
            let now = Instant::now();
            let app = fixture(*case, now);
            assert!(app.session_path.starts_with("/offline"));
            let (first, first_frame) = render_at(*case, &keymap, now);
            let (second, second_frame) = render_at(*case, &keymap, now);
            if first != second {
                let at = first.iter().zip(&second).position(|(a, b)| a != b).unwrap();
                let cell = first_frame
                    .content()
                    .iter()
                    .zip(second_frame.content())
                    .position(|(a, b)| a != b);
                panic!(
                    "{} differs at byte {at}, cell {cell:?}: {:?} versus {:?}",
                    case.name(),
                    cell.map(|i| &first_frame.content()[i]),
                    cell.map(|i| &second_frame.content()[i])
                );
            }
        }
    }

    const OVERVIEW_MODES: [Mode; 9] = [
        Mode::PatternOverviewAbsent,
        Mode::PatternOverviewEmpty,
        Mode::PatternOverviewStraight,
        Mode::PatternOverviewTriplet,
        Mode::PatternOverviewOffGrid,
        Mode::PatternOverviewMultiple,
        Mode::PatternOverviewVelocity,
        Mode::PatternOverviewHiddenHit,
        Mode::PatternOverviewSafety,
    ];

    const STEP_MODES: [Mode; 9] = [
        Mode::PatternStepEmpty,
        Mode::PatternStepStraight,
        Mode::PatternStepTriplet,
        Mode::PatternStepOffGrid,
        Mode::PatternStepMultiple,
        Mode::PatternStepCursor,
        Mode::PatternStepTarget,
        Mode::PatternStepAdd,
        Mode::PatternStepSafety,
    ];

    /// Scenario "Catalogue covers correction without devices".
    /// Scenario "Edit screen keeps names, targets and safety visible".
    /// Scenario "Edit cursor does not follow playback".
    #[test]
    fn correction_catalogue_has_both_sizes_and_keeps_the_selected_bank() {
        let cases = matrix();
        for mode in STEP_MODES {
            for size in SIZES {
                let case = Case {
                    screen: Screen::Pads,
                    mode,
                    size,
                };
                assert!(
                    cases.iter().any(|listed| listed.screen == case.screen
                        && listed.mode == case.mode
                        && listed.size == case.size),
                    "{} is absent",
                    case.name()
                );
                let (bytes, buffer) = render(case, &Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0);
                assert!(!bytes.is_empty());
                check_frame(case, &buffer);
                let rows = buffer
                    .content()
                    .chunks(size.0 as usize)
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                    .collect::<Vec<_>>();
                assert!(rows.iter().any(|row| row.contains("STEP · pads = sounds")));
                assert!(rows.iter().any(|row| row.contains("F5 PATTERN")));
                if mode == Mode::PatternStepSafety {
                    assert!(
                        rows.iter().any(|row| row.contains("Q rec-202")),
                        "{}: {rows:#?}",
                        case.name()
                    );
                } else {
                    assert!(
                        rows.iter().any(|row| row.contains("1 kick")),
                        "{}: {rows:#?}",
                        case.name()
                    );
                }
            }
        }
        let mut missing = cases.clone();
        let gone = missing
            .iter()
            .position(|case| case.mode == Mode::PatternStepMultiple)
            .unwrap();
        let case = missing.remove(gone);
        assert!(validate(&missing).unwrap_err().contains(&case.name()));
    }

    /// Scenario "Step Edit badge and pad keys show the pads mode".
    #[test]
    fn step_edit_badge_and_pad_keys_show_the_pads_mode() {
        let keymap = Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0;
        // The header line and the row over the steps, each with runs of spaces as one.
        let lines = |mode: Mode, size: (u16, u16)| -> (String, String) {
            let case = Case {
                screen: Screen::Pads,
                mode,
                size,
            };
            let (_, buffer) = render(case, &keymap);
            let rows: Vec<String> = buffer
                .content()
                .chunks(size.0 as usize)
                .map(|row| {
                    row.iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            let title = rows
                .iter()
                .position(|row| row.contains("F5 PATTERN"))
                .unwrap();
            let ruler = title + 1 + usize::from(rows[title + 1].starts_with("loop "));
            (rows[title].clone(), rows[ruler].clone())
        };
        for size in SIZES {
            let long = if size.0 == 80 {
                "STEP · pads = steps of rec-20261031-200404 20…"
            } else {
                "STEP · pads = steps of rec-20261031-200404 20 minute take"
            };
            let (title, over) = lines(Mode::PatternStepSteps, size);
            assert!(
                title.contains(long) && title.contains("F5 PATTERN"),
                "{size:?}: {title}"
            );
            assert!(
                over.ends_with("1 2 3 4 Q W E R A S D F Z X C V"),
                "{size:?}: {over}"
            );
            let (title, over) = lines(Mode::PatternStepSounds, size);
            assert!(title.contains("STEP · pads = sounds"), "{size:?}: {title}");
            assert!(
                over.ends_with("1 · · · 2 · · · 3 · · · 4 · · ·"),
                "{size:?}: {over}"
            );
            let (title, over) = lines(Mode::PatternStepFinePage, size);
            assert!(
                title.contains("STEP · pads = steps of kick"),
                "{size:?}: {title}"
            );
            let beyond = if size.0 == 80 {
                // half a bar: one page of 16 cells
                String::new()
            } else {
                // one bar of 32 cells: the pads reach the first 16
                " ·".repeat(16)
            };
            assert!(
                over.ends_with(&format!("1 2 3 4 Q W E R A S D F Z X C V{beyond}")),
                "{size:?}: {over}"
            );
        }
    }

    /// Scenario "Pattern key names its destination".
    #[test]
    fn pattern_key_names_its_destination() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let case = Case {
            screen: Screen::Files,
            mode: Mode::Normal,
            size: (120, 40),
        };
        let now = Instant::now();
        let mut app = fixture(case, now);
        let (_, files) = render_app(case, &keymap, app, now);
        let files_rows = files
            .content()
            .chunks(case.size.0 as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        assert!(
            files_rows
                .iter()
                .any(|row| row.contains("F5") && row.contains("pattern")),
            "{:?}",
            &files_rows[files_rows.len() - 3..]
        );

        app = fixture(case, now);
        app.apply(Action::ScreenPattern);
        assert!(app.pattern_view.overview);
        let overview_case = Case {
            screen: Screen::Pads,
            ..case
        };
        let (_, overview) = render_app(overview_case, &keymap, app, now);
        let title = overview.content()[case.size.0 as usize..2 * case.size.0 as usize]
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(title.contains("F5 PATTERN"), "{title}");
    }

    /// Scenario "Catalogue covers the overview without devices".
    #[test]
    fn catalogue_covers_the_overview_without_devices() {
        let cases = matrix();
        for mode in OVERVIEW_MODES {
            for size in SIZES {
                assert!(cases.iter().any(|case| {
                    case.screen == Screen::Pads && case.mode == mode && case.size == size
                }));
            }
        }
        let mut missing = cases.clone();
        let gone = missing
            .iter()
            .position(|case| case.mode == Mode::PatternOverviewTriplet)
            .unwrap();
        let case = missing.remove(gone);
        assert!(validate(&missing).unwrap_err().contains(&case.name()));
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for case in cases
            .into_iter()
            .filter(|case| OVERVIEW_MODES.contains(&case.mode))
        {
            let app = fixture(case, Instant::now());
            assert!(app.session_path.starts_with("/offline"));
            let (first, _) = render_app(case, &keymap, app, Instant::now());
            assert_eq!(first, render(case, &keymap).0);
        }
    }

    /// Scenario "Overview keeps 16 rows and safety text visible".
    #[test]
    fn overview_keeps_sixteen_rows_and_safety_text_visible() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewSafety,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.pads.custom_name[0] = Some("long wide 界 name that must stay in one row".into());
            let (_, buffer) = render_app(case, &keymap, app, now);
            check_frame(case, &buffer);
            let rows = buffer
                .content()
                .chunks(size.0 as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>();
            assert!(rows[1].contains("F5 PATTERN"), "{}", rows[1]);
            let text = rows.join("\n");
            // The selected row stays visible; rows that do not fit are counted.
            assert!(text.contains("▶ 1 long w"), "{text}");
            for line in ["velocity", "step 1.", " setup  bars"] {
                assert!(text.contains(line), "{line}: {text}");
            }
            assert!(rows[0].contains("Save failed"));
            let help = rows[size.1 as usize - 3..].join("\n");
            for text in ["PATTERN", "BANK", "CLOCK", "view", "all rows shown"] {
                assert!(help.contains(text), "{text}: {help}");
            }
            assert!(
                rows[size.1 as usize - 4].contains("empty rows shown"),
                "{}",
                rows[size.1 as usize - 4]
            );
        }
    }

    /// Scenario "A1 next step preserves the screen frame".
    #[test]
    fn a1_next_step_preserves_the_screen_frame() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let (mut remapped, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        remapped
            .overlay("[global]\nEsc = 'none'\n'Ctrl+R' = 'none'\n'Ctrl+Alt+Shift+Enter' = 'pattern.record'\n")
            .unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewAbsent,
                size,
            };
            for (keys, mode, instruction) in [
                (&keymap, Some(Mode::PatternCountIn), "Esc cancel count"),
                (&remapped, None, "Ctrl+Alt+Shift+Enter record"),
                (
                    &remapped,
                    Some(Mode::PatternCountIn),
                    "Ctrl+Alt+Shift+Enter cancel",
                ),
                (
                    &remapped,
                    Some(Mode::PatternRecording),
                    "Pad Ctrl+Alt+Shift+Enter end",
                ),
                (
                    &remapped,
                    Some(Mode::PatternFinishing),
                    "Finishing the pattern · wait",
                ),
                (&remapped, Some(Mode::PatternStopped), "Space play pattern"),
            ] {
                let now = Instant::now();
                let mut app = fixture(case, now);
                match mode {
                    None => {}
                    Some(Mode::PatternStopped) => add_pattern(&mut app, Mode::PatternStopped),
                    Some(mode) => add_recording(&mut app, mode),
                }
                app.session_write_error = Some("Save refused.".into());

                let (_, buffer) = render_app(case, keys, app, now);
                let rows: Vec<String> = buffer
                    .content()
                    .chunks(size.0 as usize)
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                    .collect();
                assert!(rows[0].contains("Save failed"), "{}", rows[0]);
                if let Some(label) = match mode {
                    Some(Mode::PatternRecording) => Some("First pass"),
                    Some(Mode::PatternStopped) => Some("Stopped"),
                    _ => None,
                } {
                    assert!(rows[1].contains(label), "{label}: {}", rows[1]);
                    assert!(rows.iter().any(|row| row.contains("step ")), "{rows:?}");
                    assert!(
                        rows.iter().any(|row| row.contains("record quantize")),
                        "{rows:?}"
                    );
                }
                assert!(rows[1].contains("F5 PATTERN"), "{}", rows[1]);
                assert!(rows.iter().any(|row| row.contains(instruction)), "{rows:?}");
                let help = rows[size.1 as usize - 3..].join("\n");
                assert!(help.contains("F1"), "{help}");
            }
        }
    }

    /// Scenario "Editing and erasing keep only the recording lines".
    #[test]
    fn editing_and_erasing_keep_only_the_recording_lines() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            let mut app = fixture(case, Instant::now());
            let (audio, mut rt) = audio::offline(48_000);
            app.audio = Some(audio);
            let raw = app.pads.pattern.as_ref().unwrap().checked().unwrap();
            app.send(Command::SetPattern {
                pattern: Some(Arc::new(raw.compile())),
            });
            app.send(Command::TransportPlay);
            rt.process(&mut [0.0; 128], &mut [0.0; 128]);
            let check = |app: &App, live| {
                let view = app.pattern_overview_at(&keymap, size.0);
                assert!(view.playhead.is_some());
                assert_eq!(view.recording_lines.iter().filter(|&&line| line).count(), 8);
                assert_eq!(view.hit_destination.is_some(), live);
            };
            check(&app, true);
            app.apply(Action::PatternStepEdit);
            assert!(app.pattern_view.edit);
            check(&app, false);
            app.apply(Action::PatternStepEdit);
            check(&app, true);
            app.apply(Action::PatternRecord);
            rt.process(&mut [], &mut []);
            app.apply(Action::PatternErase);
            check(&app, false);
            rt.process(&mut [], &mut []);
            check(&app, false);
            app.apply(Action::PatternErase);
            rt.process(&mut [], &mut []);
            check(&app, true);
        }
    }

    #[test]
    fn playing_pattern_frame_shows_the_next_recorded_step() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            let (audio, mut rt) = audio::offline(48_000);
            app.audio = Some(audio);
            let raw = app.pads.pattern.as_ref().unwrap().checked().unwrap();
            app.send(Command::SetPattern {
                pattern: Some(Arc::new(raw.compile())),
            });
            app.send(Command::TransportPlay);
            app.send(Command::SetPadSound {
                pad: 0,
                sound: app.pads.sound[0].clone(),
            });
            rt.process(&mut [], &mut []);
            app.apply(Action::PatternRecord);
            rt.process(&mut vec![0.0; 6_120], &mut vec![0.0; 6_120]);
            let view = app.pattern_overview_at(&keymap, size.0);
            assert_eq!(view.playhead, Some(1));
            assert_eq!(view.hit_destination, Some(2));
            assert_eq!(
                app.pattern_record_state().unwrap().phase,
                engine::capture::Phase::Recording
            );
            app.apply(Action::PadPress {
                pad: 0,
                velocity: 1.0,
            });
            rt.process(&mut [0.0; 1], &mut [0.0; 1]);
            app.flush_audio();
            let recorded = &app.pads.pattern.as_ref().unwrap().hits;
            assert!(
                recorded
                    .iter()
                    .any(|hit| hit[0] == 480 && hit[1] == 0 && hit[2] == 127),
                "{recorded:?}"
            );
            let (_, buffer) = render_app(case, &keymap, app, now);
            let ruler = (0..size.0)
                .map(|x| buffer[(x, 3)].symbol())
                .collect::<String>();
            assert_eq!(ruler.matches('•').count(), 7);
            assert_eq!(ruler.matches('◆').count(), 1);
        }
    }

    /// Scenario "A1 position remains visible across a bar line".
    #[test]
    fn a1_position_remains_visible_across_a_bar_line() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            for (step, bar) in [(15, 1), (16, 2)] {
                let now = Instant::now();
                let mut app = fixture(case, now);
                let raw = app.pads.pattern.as_mut().unwrap();
                raw.bars = 2;
                raw.quantize = "1/8".into();
                raw.strength = 70;
                app.pattern_view.browse_cell = Some(step);
                let (_, buffer) = render_app(case, &keymap, app, now);
                let width = usize::from(size.0);
                let row = |n| {
                    buffer.content()[n * width..(n + 1) * width]
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>()
                };
                let title = row(1);
                let text = (0..usize::from(size.1))
                    .map(row)
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(title.contains(&format!("bar {bar}/2")), "{title}");
                assert!(
                    text.contains(&format!("step {bar}.{} ·", step % 16 + 1)),
                    "{text}"
                );
                assert!(
                    text.contains("grid 1/16 · record quantize 1/8 · strength 70 %"),
                    "{text}"
                );
            }
        }
    }

    /// Scenario "Overview uses wide terminal space for names and steps".
    #[test]
    fn overview_uses_wide_terminal_space_for_names_and_steps() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::PatternOverviewStraight,
            size: (120, 40),
        };
        let (_, buffer) = render(case, &keymap);
        let rows = buffer
            .content()
            .chunks(case.size.0 as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        // Cells grow past three columns when the terminal is wide.
        let ruler = &rows[3];
        let one = ruler.chars().position(|c| c == '1').unwrap();
        let two = ruler.chars().position(|c| c == '2').unwrap();
        assert_eq!(ruler.matches('•').count(), 8);
        assert!(two - one > 4 * 3, "{ruler}");
        assert!(
            rows.iter().any(|row| row.contains(" Q rec-2026")),
            "{rows:?}"
        );
        assert!(
            rows.iter().any(|row| row.contains("step 1.1 · kick")),
            "the detail line names the full selected pad"
        );

        let absent = Case {
            mode: Mode::PatternOverviewAbsent,
            ..case
        };
        let now = Instant::now();
        let mut app = fixture(absent, now);
        let long_name = "rec-20261031-200404 20 minute take from the room";
        app.pads.custom_name[0] = Some(long_name.into());
        let (_, buffer) = render_app(absent, &keymap, app, now);
        let text = buffer
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(text.contains("records what you play"), "{text}");
        assert!(text.contains("opens setup"), "{text}");
    }

    /// Scenario "Overview hides empty banks without losing access".
    /// Scenario "Overview bank navigation reaches a hidden empty bank".
    #[test]
    fn overview_hides_empty_bank_sections_without_losing_access() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::PatternOverviewStraight,
            size: (120, 40),
        };
        let now = Instant::now();
        let text = |app: App| screen_text(case, &keymap, app, now);
        let used = text(fixture(case, now));
        assert!(
            used.contains("▶ 1 kick") && used.contains("  Q rec-"),
            "{used}"
        );
        assert!(!used.contains(" 2 snare"), "empty rows stay hidden: {used}");
        assert!(!used.contains("BANK 1 / 8"), "no bank frames: {used}");
        let mut app = fixture(case, now);
        let before = app.pads.pattern.clone();
        app.pattern_view.hide_empty_banks = false;
        let all = text(app);
        assert!(all.contains("  2 snare") && all.contains("  V "), "{all}");
        let mut selected = fixture(case, now);
        selected.pads.bank = 2;
        selected.pads.selected = 15;
        let selected_text = text(selected);
        assert!(selected_text.contains("▶ V "), "{selected_text}");
        assert_eq!(fixture(case, now).pads.pattern, before);
    }

    /// Scenario "Overview shows occupied and selected pad rows".
    /// Scenario "Overview shows all pad rows and source events".
    #[test]
    fn overview_filters_rows_and_restores_all_rows_at_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.pads.selected = 5;
            let text = screen_text(case, &keymap, app, now);
            assert!(text.contains("  1 kick"), "{text}");
            assert!(text.contains("▶ W empty"), "{text}");
            assert!(!text.contains(" 2 snare"), "{text}");
            assert!(text.contains(" ─"), "a rule separates two banks: {text}");

            let mut app = fixture(case, now);
            app.pattern_view.hide_empty_banks = false;
            let text = screen_text(case, &keymap, app, now);
            assert!(text.contains("  2 snare"), "{text}");
        }
    }

    fn screen_text(case: Case, keymap: &Keymap, app: App, now: Instant) -> String {
        let (_, buffer) = render_app(case, keymap, app, now);
        buffer
            .content()
            .chunks(case.size.0 as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Scenario "Files keeps its controls in a narrow terminal" (screen-help).
    /// Scenario "Files in hand puts the placement controls first" (screen-help).
    #[test]
    fn files_keeps_its_controls_in_a_narrow_terminal() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for mode in [Mode::FilesLegacy, Mode::Normal] {
            for size in SIZES {
                let case = Case {
                    screen: Screen::Files,
                    mode,
                    size,
                };
                let now = Instant::now();
                let footer = |app| {
                    screen_text(case, &keymap, app, now)
                        .lines()
                        .skip(usize::from(size.1) - 3)
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                let shown = footer(fixture(case, now));
                assert!(
                    shown.trim_start().starts_with("FILES"),
                    "{}:\n{shown}",
                    case.name()
                );
                for cue in ["select", "preview:", "filter", "F1 help"] {
                    assert!(shown.contains(cue), "{}: {cue}\n{shown}", case.name());
                }

                let mut app = fixture(case, now);
                app.browser.in_hand = Some("/offline/samples/kick.wav".into());
                let shown = footer(app);
                assert!(
                    shown.trim_start().starts_with("IN HAND"),
                    "{}:\n{shown}",
                    case.name()
                );
                assert!(
                    shown.contains("hit a pad") && shown.contains("put back"),
                    "{shown}"
                );
            }
        }
    }

    /// Scenario "The Pattern pass keeps its controls first on Files" (screen-help).
    #[test]
    fn the_pattern_pass_keeps_its_controls_first_on_files() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for (mode, cue) in [
                (Mode::PatternCountIn, "cancel count"),
                (Mode::PatternRecording, "end A1"),
                (Mode::PatternFinishing, "finishing: wait"),
            ] {
                let case = Case {
                    screen: Screen::Files,
                    mode,
                    size,
                };
                let now = Instant::now();
                let shown = screen_text(case, &keymap, fixture(case, now), now);
                let footer = shown
                    .lines()
                    .skip(usize::from(size.1) - 3)
                    .collect::<Vec<_>>();
                assert!(footer[0].trim_start().starts_with("PATTERN"), "{footer:?}");
                assert!(footer.iter().any(|line| line.contains(cue)), "{footer:?}");
            }
        }
    }

    /// Scenario "Files keeps Pattern recovery controls while the warning shows" (screen-help).
    #[test]
    fn files_keeps_pattern_recovery_controls_while_the_warning_shows() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for mode in [Mode::Normal, Mode::FilesLegacy] {
            for size in SIZES {
                let case = Case {
                    screen: Screen::Files,
                    mode,
                    size,
                };
                let fixture_with_warning = || {
                    let mut app = fixture(case, Instant::now());
                    add_pattern(&mut app, Mode::PatternStopped);
                    let before = app.before();
                    app.pads.volume_db[5] -= 1;
                    app.note_step(before, "pad.5.volume".into());
                    app.apply(Action::PatternUndo);
                    app
                };
                let check = |app, now, group: &str, warning: bool| {
                    let text = screen_text(case, &keymap, app, now);
                    let footer = text.lines().nth(usize::from(size.1) - 3).unwrap();
                    assert!(footer.trim_start().starts_with(group), "{text}");
                    assert_eq!(text.contains("Pattern Undo blocked"), warning, "{text}");
                };

                check(fixture_with_warning(), Instant::now(), "PATTERN", true);
                check(
                    fixture_with_warning(),
                    Instant::now() + Duration::from_secs(7),
                    "FILES",
                    false,
                );
                let mut app = fixture_with_warning();
                app.browser.in_hand = Some("/offline/samples/kick.wav".into());
                check(app, Instant::now(), "IN HAND", true);

                let mut app = fixture_with_warning();
                app.post_notice(Level::Warn, ("Another warning.".into(), Instant::now()));
                check(app, Instant::now(), "FILES", false);
            }
        }
    }

    /// Scenario "The Help entry survives a dropped group" (screen-help).
    #[test]
    fn the_help_entry_survives_a_dropped_group() {
        for (binding, expected) in [
            ("", Some("F1")),
            ("F1 = 'none'\nF9 = 'help.toggle'", Some("F9")),
            (
                "F1 = 'none'\n'Ctrl+Shift+F9' = 'help.toggle'",
                Some("Ctrl+Shift+F9"),
            ),
            ("F1 = 'none'", None),
        ] {
            let (mut keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
            assert!(
                keymap
                    .overlay(&format!("[global]\n{binding}"))
                    .unwrap()
                    .is_empty()
            );
            keymap
                .overlay("[screens.pads]\nEnter = 'none'\n'Ctrl+Shift+Backspace' = 'pad.edit'")
                .unwrap();
            for size in SIZES {
                for (screen, mode) in Screen::ALL
                    .into_iter()
                    .map(|screen| (screen, Mode::Normal))
                    .chain([(Screen::Pads, Mode::PatternOverviewStraight)])
                {
                    let case = Case { screen, size, mode };
                    let now = Instant::now();
                    for connected in [false, true] {
                        let mut app = fixture(case, now);
                        if connected {
                            fixture_smc_knob_strip(&mut app, now);
                        }
                        let text = screen_text(case, &keymap, app, now);
                        for key in ["F1", "F9", "Ctrl+Shift+F9"] {
                            let visible = text.lines().any(|line| {
                                let words: Vec<_> = line.split_whitespace().collect();
                                words.windows(2).any(|pair| {
                                    pair[0] == key && matches!(pair[1], "help" | "marks")
                                })
                            });
                            assert_eq!(
                                visible,
                                expected == Some(key),
                                "{}: {key}, controller connected: {connected}\n{text}",
                                case.name()
                            );
                        }
                    }
                }
            }
        }
    }

    /// Scenario "Pad Edit entry shows a complete effective key" (pad-playback).
    #[test]
    fn pad_edit_entry_shows_a_complete_effective_key() {
        for (binding, expected) in [
            ("", Some("Enter")),
            ("Enter = 'none'\nF8 = 'pad.edit'", Some("F8")),
            (
                "Enter = 'none'\n'Ctrl+Shift+Backspace' = 'pad.edit'",
                Some("Ctrl+Shift+Bksp"),
            ),
            (
                "Enter = 'none'\n'Ctrl+Alt+Shift+Enter' = 'pad.edit'",
                Some("Ctrl+Alt+Shift+Enter"),
            ),
            ("Enter = 'none'", None),
        ] {
            let (mut keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
            assert!(
                keymap
                    .overlay(&format!("[screens.pads]\n{binding}"))
                    .unwrap()
                    .is_empty()
            );
            for size in SIZES {
                let case = Case {
                    screen: Screen::Pads,
                    size,
                    mode: Mode::Normal,
                };
                let now = Instant::now();
                let text = screen_text(case, &keymap, fixture(case, now), now);
                let rows: Vec<_> = text.lines().collect();
                let title = rows
                    .iter()
                    .position(|row| row.contains("pad 1  bank 1"))
                    .unwrap();
                let panel_header = rows[title - 1..=title].join("\n");
                if let Some(key) = expected {
                    assert!(
                        panel_header.contains(key) && panel_header.contains("edit"),
                        "{panel_header}"
                    );
                } else {
                    assert!(!panel_header.contains("edit"), "{panel_header}");
                }
            }
        }
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                size,
                mode: Mode::Question,
            };
            let now = Instant::now();
            let text = screen_text(case, &keymap, fixture(case, now), now);
            assert!(!text.contains(": edit"), "{text}");
        }
    }

    /// Scenario "Pattern strip distinguishes subdivisions and event density".
    #[test]
    fn pattern_strip_distinguishes_subdivisions_and_event_density() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::Normal,
            size: (120, 40),
        };
        let raw = session::PatternState {
            slot: "A1".into(),
            bars: 2,
            quantize: "off".into(),
            strength: 100,
            // pad 1 on a line, between lines, twice on one tick; pad 6 of the bank alone
            hits: vec![
                [0, 0, 100, 0],
                [250, 0, 90, 480],
                [480, 0, 80, 0],
                [480, 0, 70, 0],
                [720, 5, 60, 0],
            ],
        };
        let shade = ratatui::style::Color::Rgb(0x1E, 0x22, 0x2A);
        for (finer, label, beat, pad, all) in [
            (
                0,
                "view 1/16",
                4,
                ["■", "~", "2", "·", "·"],
                ["■", "■", "■", "■", "·"],
            ),
            (
                1,
                "view 1/16 triplet",
                6,
                ["■", "~", "·", "2", "·"],
                ["■", "■", "·", "■", "■"],
            ),
        ] {
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.pads.bank = 0;
            app.pads.selected = 0;
            app.pads.pattern = Some(raw.clone());
            for _ in 0..finer {
                app.pattern_view.division.change(true);
            }
            let header = app.pattern_strip(&keymap).header;
            assert!(header.contains(label), "{header}");
            assert_eq!(
                app.pads.pattern.as_ref(),
                Some(&raw),
                "drawing changes no raw row"
            );
            let (_, buffer) = render_app(case, &keymap, app, now);
            let width = case.size.0 as usize;
            let rows: Vec<&[ratatui::buffer::Cell]> = buffer.content().chunks(width).collect();
            let text =
                |row: &[ratatui::buffer::Cell]| row.iter().map(|c| c.symbol()).collect::<String>();
            let at = rows
                .iter()
                .position(|row| text(row).starts_with("all  "))
                .expect("all-pads row");
            assert!(text(rows[at - 1]).contains(label));
            for (row, expected) in [(rows[at], all), (rows[at + 1], pad)] {
                let glyphs: Vec<usize> = (5..width)
                    .filter(|&x| !matches!(row[x].symbol(), " " | "│"))
                    .collect();
                let shown: Vec<&str> = glyphs[..5].iter().map(|&x| row[x].symbol()).collect();
                assert_eq!(shown, expected, "{label}");
                // the second beat lies on the darker plate, the first does not
                assert_ne!(row[glyphs[0]].bg, shade, "{label}");
                assert_eq!(row[glyphs[beat]].bg, shade, "{label}");
                // a two-bar page has one bar line and no line between beats
                assert_eq!(
                    row.iter().filter(|c| c.symbol() == "│").count(),
                    1,
                    "{label}"
                );
            }
        }
    }

    /// Scenario "A1 tap tempo uses the notice row".
    /// Scenario "A1 shows the first keyboard tempo tap without a controller".
    #[test]
    fn a1_tap_tempo_uses_the_notice_row() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            for (second_tap, warning) in [
                (false, None),
                (true, None),
                (false, Some("Pattern warning")),
                (true, Some("Pattern warning")),
            ] {
                let now = Instant::now();
                let mut app = fixture(case, now);
                if let Some(text) = warning {
                    app.post_system_notice(Level::Warn, (text.into(), now));
                }
                let bpm = app.transport.bpm;
                app.transport.tap_input_at = Some(now - Duration::from_millis(400));
                app.apply(Action::TapTempo);
                assert_eq!(app.transport.bpm, bpm);
                if second_tap {
                    app.transport.tap_input_at = Some(now);
                    app.apply(Action::TapTempo);
                }
                let after = Instant::now();
                assert!(app.current_value_at(after).is_none());
                let (_, buffer) = render_app(case, &keymap, app, after);
                let rows: Vec<String> = buffer
                    .content()
                    .chunks(size.0 as usize)
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                    .collect();
                assert!(rows[1].contains("F5 PATTERN"), "{}", rows[1]);
                assert!(
                    rows[3].contains(" 1 ") && rows[3].contains(" 4 "),
                    "{}",
                    rows[3]
                );
                let notice = warning.unwrap_or(if second_tap {
                    "Tempo 150.0 BPM"
                } else {
                    "TAP · 1 hit · tap again"
                });
                assert!(rows[size.1 as usize - 4].contains(notice), "{rows:?}");
            }
        }
    }

    /// Scenario "Absent A1 offers Setup".
    /// Scenario "A1 Setup shows only applicable edit actions".
    /// Draws each Setup view on both terminal sizes.
    #[test]
    fn a1_setup_names_the_working_controls() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewAbsent,
                size,
            };
            let now = Instant::now();
            let render_text = |app| {
                render_app(case, &keymap, app, now)
                    .1
                    .content()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>()
            };
            let mut absent = fixture(case, now);
            fixture_smc_knob_strip(&mut absent, now);
            let shown = render_text(absent);
            for cue in ["no pattern yet", "Alt+N", "setup", "F1"] {
                assert!(shown.contains(cue), "{cue}: {shown}");
            }
            assert!(!shown.contains("F7"), "{shown}");

            let mut app = fixture(case, now);
            add_pattern_step(&mut app, Mode::PatternStepEmpty);
            app.pattern_view.edit = false;
            assert!(render_text(app).contains("F7"));

            let make_setup = || {
                let mut setup = fixture(case, now);
                fixture_smc_knob_strip(&mut setup, now);
                setup.pattern_panel = Some(0);
                setup.panel.reveal("SMC-PAD-Master offline");
                setup
            };
            let mut setup_with_help = make_setup();
            setup_with_help.toggle_help();
            let rows = setup_with_help.full_help_keys(&keymap, true);
            assert_eq!(
                rows.first().map(|(_, label)| label.as_str()),
                Some("A1 SETUP")
            );
            assert!(
                rows.iter()
                    .any(|(_, label)| label == "Select an A1 setting.")
            );
            assert!(rows.iter().any(|(_, label)| label == "Close A1 Setup."));
            assert!(!rows.iter().any(|(keys, _)| {
                keys.split_whitespace()
                    .any(|key| matches!(key, "Bksp" | "Ctrl+C" | "Ctrl+X" | "F7"))
            }));
            let help = render_text(setup_with_help);
            assert!(help.contains("Close A1 Setup."), "{help}");
            assert!(help.contains("Alt+N Enter Esc N close"), "{help}");
            assert!(!help.contains("Bksp clear"), "{help}");
            assert!(!help.contains("PANEL │ HELP"), "{help}");

            let shown = render_text(make_setup());
            assert!(
                shown.contains("A1 SETUP") && shown.contains("Enter Esc N close"),
                "{shown}"
            );
            assert!(!shown.contains("Bksp clear"), "{shown}");
            // Setup is a line on the Pattern screen; the command panel stays (175).
            assert!(
                shown.contains("SETUP") && !shown.contains("BANKS · pads"),
                "{shown}"
            );
        }
    }

    /// Scenario "A1 clear question hides underlying edit help".
    #[test]
    fn a1_clear_question_hides_underlying_edit_help() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PatternOverviewStraight,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            fixture_smc_knob_strip(&mut app, now);
            let port = "SMC-PAD-Master offline";
            let (producer, _consumer) = rtrb::RingBuffer::new(1);
            let (midi, worker) = midi::Midi::recorded(
                app.profiles.clone(),
                producer,
                Arc::new(engine::rt::ProjectState::default()),
                Arc::new(midi::Shared::default()),
            );
            midi.recorded_connect(port);
            midi.recorded_fence();
            for event in midi.events.try_iter() {
                app.input_sources.observe(&event, now);
            }
            drop(midi);
            worker.join().unwrap();
            app.panel.reveal(port);
            app.pattern_panel = Some(crate::pattern_record::CLEAR_ROW);
            app.apply(input::Action::PatternClear);
            let shown = render_app(case, &keymap, app, now)
                .1
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            for cue in ["Enter: clear", "Esc: keep", "P1: keep", "P4: clear"] {
                assert!(shown.contains(cue), "{cue}: {shown}");
            }
            assert!(!shown.contains("Bksp clear"), "{shown}");
            assert!(!shown.contains("mark: off"), "{shown}");
        }
    }

    /// Scenario "Help pages follow the visible rows with MIDI".
    #[test]
    fn help_pages_follow_the_visible_rows_with_midi() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let now = Instant::now();
        for (size, connected, height) in [
            ((80, 26), false, 19),
            ((80, 26), true, 18),
            ((120, 40), false, 33),
            ((120, 40), true, 32),
        ] {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::HelpKeys,
                size,
            };
            let make = || {
                let mut app = fixture(case, now);
                if connected {
                    fixture_smc_knob_strip(&mut app, now);
                }
                app
            };
            let title = |app| {
                render_app(case, &keymap, app, now)
                    .1
                    .content()
                    .chunks(usize::from(size.0))
                    .nth(1)
                    .unwrap()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>()
            };
            // KEYS shows two columns at 120 columns, so a page holds twice the rows (178).
            let height = height * if size.0 >= 120 { 2 } else { 1 };
            let first = title(make());
            assert!(first.contains(&format!("1-{height}/")), "{first}");

            let total: usize = first
                .split('/')
                .nth(1)
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|count| count.parse().ok())
                .unwrap();
            let mut app = make();
            app.apply(Action::HelpPageNext);
            let next = title(app);
            // The last page ends at the last row.
            let start = height.min(total - height);
            let expected = format!("{}-{}/", start + 1, (start + height).min(total));
            assert!(next.contains(&expected), "{next}");

            if connected {
                let mut app = make();
                app.help_panel_cell(10);
                assert!(title(app).contains(&expected));

                let mut app = make();
                app.help_panel_cell(10);
                app.help_panel_cell(9);
                assert_eq!(title(app), first);
            }
        }
    }

    /// Scenario "Panel and Full Help stay readable together".
    /// Render three tabs at two sizes on each work screen.
    #[test]
    fn panel_and_full_help_stay_readable_together() {
        use crate::help::Page;
        use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let now = Instant::now();
        let text = |frame: Buffer| {
            frame
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };
        for size in SIZES {
            for screen in [
                Screen::Pads,
                Screen::Chop,
                Screen::Files,
                Screen::Fx,
                Screen::Settings,
            ] {
                let case = Case {
                    screen,
                    mode: Mode::Normal,
                    size,
                };
                let make = || {
                    let mut app = fixture(case, now);
                    app.panel.reveal("SMC-PAD-Master offline");
                    app.toggle_help();
                    app
                };
                for (page, title, cue) in [
                    // the last input is a key: the footer names keys only (224)
                    (Page::Tasks, "[THIS SCREEN]", "↑↓ recipe"),
                    (Page::Help, "[KEYS]", "Tab tabs"),
                    (Page::Messages, "[MESSAGES]", "PgUp PgDn page"),
                    (Page::Controller, "[CONTROLLER]", "↑↓←→ select"),
                ] {
                    let mut app = make();
                    app.help_overlay.page = page;
                    let shown = text(render_app(case, &keymap, app, now).1);
                    assert!(shown.contains(title) && shown.contains(cue), "{shown}");
                    assert!(shown.contains("F1 Esc close"), "{shown}");
                    assert!(!shown.contains("PANEL │ HELP"), "{shown}");
                }
                let mut app = make();
                assert!(app.help_key(&KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
                assert_eq!(app.screen, screen);
                let shown = text(render_app(case, &keymap, app, now).1);
                assert!(shown.contains("‹ Screens · ["), "{shown}");
            }
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::Question,
                size,
            };
            let mut app = fixture(case, now);
            app.panel.reveal("SMC-PAD-Master offline");
            app.toggle_help();
            let shown = text(render_app(case, &keymap, app, now).1);
            assert!(shown.contains("Reset 2 pads to clean?") && shown.contains("Esc: keep"));
            assert!(shown.contains("[THIS SCREEN]") && !shown.contains("PANEL │ HELP"));
        }
    }

    /// Scenario "Compact A1 panel and picker stay readable".
    #[test]
    fn compact_a1_panel_and_picker_stay_readable() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let case = Case {
            screen: Screen::Pads,
            mode: Mode::PatternOverviewStraight,
            size: (80, 26),
        };
        let now = Instant::now();
        let make = || {
            let mut app = fixture(case, now);
            fixture_smc_knob_strip(&mut app, now);
            app.panel.reveal("SMC-PAD-Master offline");
            app
        };
        let text = |buffer: &Buffer| {
            buffer
                .content()
                .chunks(80)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let (_, open) = render_app(case, &keymap, make(), now);
        let shown = text(&open);
        assert!(
            shown.contains("F5 PATTERN") && shown.contains("[Pattern]"),
            "{shown}"
        );
        assert!(!shown.contains("BANKS · pads"), "{shown}");
        assert_eq!(open[(79, 3)].symbol(), "┐", "{shown}");
        assert!(
            shown.contains("clear") && shown.contains("metro"),
            "{shown}"
        );

        let mut picker = make();
        picker.project_picker = Some(ProjectPicker {
            entries: vec![
                "First take".into(),
                "Second take".into(),
                "Third take".into(),
            ],
            selected: 2,
            naming: None,
        });
        let shown = text(&render_app(case, &keymap, picker, now).1);
        assert!(
            shown.contains("Third take") && shown.contains("Esc close"),
            "{shown}"
        );
        assert!(!shown.contains("PANEL │ LIST"), "{shown}");

        let mut help = make();
        help.help_open = true;
        let shown = text(&render_app(case, &keymap, help, now).1);
        assert!(shown.contains("[THIS SCREEN]"), "{shown}");
        assert!(!shown.contains("PANEL │ HELP"), "{shown}");

        let mut question = make();
        question.ask_clear_pattern();
        let shown = text(&render_app(case, &keymap, question, now).1);
        assert!(
            shown.contains("Clear all") && shown.contains("keep"),
            "{shown}"
        );

        let mut closed = make();
        closed.panel.hide();
        closed.pattern_view.hide_empty_banks = false;
        let shown = text(&render_app(case, &keymap, closed, now).1);
        assert!(
            shown.contains("F5 PATTERN") && shown.contains("record quantize"),
            "{shown}"
        );
        assert!(
            shown.contains("▶ 1 ") && shown.contains(" rows "),
            "{shown}"
        );
    }

    /// Scenario "Compact A1 keeps navigation help with MIDI".
    #[test]
    fn compact_a1_keeps_navigation_help_with_midi() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for (mode, cues) in [
            (
                Mode::PatternOverviewStraight,
                ["bank", "view", "F1", "marks"],
            ),
            (
                Mode::PatternStepStraight,
                ["STEP EDIT", "leave", "Tab", "pads = "],
            ),
        ] {
            let case = Case {
                screen: Screen::Pads,
                mode,
                size: (80, 26),
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            fixture_smc_knob_strip(&mut app, now);
            let (_, buffer) = render_app(case, &keymap, app, now);
            let title: String = buffer.content()[80..160]
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
            assert!(title.contains("bar ") && text.contains("step "), "{title}");
            let footer: String = buffer.content()[23 * 80..]
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            if mode == Mode::PatternStepStraight {
                assert!(
                    footer.contains("hit a pad to add or remove · Esc close"),
                    "{footer}"
                );
            } else {
                assert!(footer.contains("◀ ▶"), "{footer}");
            }
            for cue in cues {
                assert!(footer.contains(cue), "{cue}: {footer}");
            }
        }
    }

    /// Scenario "Panel grid fits both supported sizes" (screen-layout).
    /// Scenario "Panel feedback follows the active connection and page" (screen-layout).
    #[test]
    fn panel_grid_fits_both_supported_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for screen in [
                Screen::Pads,
                Screen::Files,
                Screen::Chop,
                Screen::Fx,
                Screen::Settings,
            ] {
                let case = Case {
                    screen,
                    mode: Mode::Normal,
                    size,
                };
                let now = Instant::now();
                for page in 0..=1_i32 {
                    let mut app = fixture(case, now);
                    assert_eq!(
                        app.panel.press("SMC-PAD-Master", 1),
                        crate::panel::Press::Revealed
                    );
                    app.panel.move_view(page - 1);
                    let (_, buffer) = render_app(case, &keymap, app, now);
                    let rows: Vec<String> = buffer
                        .content()
                        .chunks(size.0 as usize)
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                        .collect();
                    let text = rows.join("\n");
                    assert!(!text.contains("PANEL · SMC"), "{screen:?} {size:?} {page}");
                    let shown = if page == 0 {
                        "[Screens]".to_string()
                    } else {
                        let name = match screen {
                            Screen::Pads => "Pad",
                            Screen::Files => "FILES",
                            Screen::Chop => "Chop",
                            Screen::Fx => "FX",
                            Screen::Settings => "SETTINGS",
                        };
                        format!("[{name}]")
                    };
                    assert!(text.contains(&shown), "{screen:?} {size:?} {page}: {shown}");
                    for label in ["undo", "redo"] {
                        assert!(text.contains(label), "{screen:?} {size:?} {page}: {label}");
                    }
                    if page == 1 {
                        assert!(text.contains("screens"), "{text}");
                    }
                    let first = match (page, screen) {
                        (0, _) => "files",
                        (1, Screen::Pads) => "pitch",
                        (1, Screen::Files) => "take",
                        (1, Screen::Chop) => "cut",
                        (1, Screen::Settings) => "choose",
                        _ => "slot",
                    };
                    assert!(text.contains(first), "{screen:?} {size:?} {page}: {first}");
                }
            }
        }
    }

    /// Scenario "The strip identifies page, list and roles at both sizes" (screen-layout).
    /// Scenario "The panel title names the screen without overlap" (command-panel).
    #[test]
    fn the_panel_title_names_the_screen_without_overlap() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            for (screen, mode, name) in [
                (Screen::Chop, Mode::PanelMain, "CHOP"),
                (Screen::Files, Mode::PanelTargets, "FILES"),
            ] {
                let case = Case { screen, mode, size };
                let now = Instant::now();
                let app = fixture(case, now);
                let (_, buffer) = render_app(case, &keymap, app, now);
                let rows: Vec<String> = buffer
                    .content()
                    .chunks(usize::from(size.0))
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                    .collect();
                let text = rows.join("\n");
                assert!(rows[1].contains(name), "{text}");
                assert!(!text.contains("PANEL · SMC"), "{text}");
                if mode == Mode::PanelMain {
                    assert!(text.contains("◀ ▶ View · PANEL"), "{text}");
                } else {
                    assert!(rows[1].contains("· hit a pad ·"), "{text}");
                }
            }
        }
    }

    /// Scenario "The folder picker keeps the selection and controls visible" (controller-reach).
    #[test]
    fn the_folder_picker_keeps_the_selection_and_controls_visible() {
        for size in SIZES {
            let case = Case {
                screen: Screen::Settings,
                mode: Mode::FolderPicker,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            fixture_smc_knob_strip(&mut app, now);
            app.panel.reveal("SMC-PAD-Master offline");
            assert!(app.panel_snapshot().is_some());
            let picker = app.path_picker.as_mut().unwrap();
            picker.entries = (0..40)
                .map(|index| format!("/offline/projects/folder-{index:02}").into())
                .collect();
            picker.selected = 39;
            let rows = drawn_rows(case, app, now).join("\n");
            for label in [
                "PICK THE PROJECTS ROOT",
                "folder-39",
                // the controls of the last input device only (224)
                " folder",
                " pick · ",
                " cancel",
            ] {
                assert!(rows.contains(label), "{size:?} {label}: {rows}");
            }
            assert!(!rows.contains("PANEL │ LIST"), "{size:?} {rows}");
        }
    }

    /// Scenario "The MIDI tab names the keyboard path" (midi-learn).
    #[test]
    fn the_midi_tab_names_the_keyboard_path() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Settings,
                mode: Mode::MidiTab,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.midi_row = app
                .midi_list()
                .iter()
                .position(|row| matches!(row, crate::learn::MidiListRow::Group { .. }))
                .unwrap();
            let (_, buffer) = render_app(case, &keymap, app, now);
            let text: String = buffer
                .content()
                .chunks(usize::from(size.0))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
                .collect();
            assert!(
                text.contains("Bindings: keyboard only (F10, Enter)"),
                "{size:?}\n{text}"
            );
        }
    }

    #[test]
    fn a_midi_run_keeps_the_pending_control_visible_after_scrolling() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Settings,
                mode: Mode::MidiTab,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.midi_open.push(input::Group::Global);
            app.midi_row = app
                .midi_list()
                .iter()
                .position(|row| {
                    matches!(
                        row,
                        crate::learn::MidiListRow::Set {
                            name: "pads 1–16",
                            ..
                        }
                    )
                })
                .unwrap();
            app.apply(Action::SettingsLearn);
            app.midi_run
                .as_mut()
                .unwrap()
                .learner
                .hold("SMC-PAD".into(), input::midi::Key::Cc(84));
            let hint = app.learning_line().unwrap();
            let (_, buffer) = render_app(case, &keymap, app, now);
            let text: String = buffer
                .content()
                .chunks(usize::from(size.0))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
                .collect();
            assert!(
                hint.contains("Enter saves") && hint.contains("84"),
                "{hint}"
            );
            assert!(text.contains(hint.trim()), "{size:?}\n{text}");
            assert!(text.contains("▸  pads 1–16"), "{size:?}\n{text}");
        }
    }

    #[test]
    fn the_strip_identifies_page_list_and_roles_at_both_sizes() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for size in SIZES {
            let case = Case {
                screen: Screen::Chop,
                mode: Mode::PanelMain,
                size,
            };
            let now = Instant::now();
            let app = fixture(case, now);
            let (_, buffer) = render_app(case, &keymap, app, now);
            let rows: Vec<String> = buffer
                .content()
                .chunks(usize::from(size.0))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                .collect();
            let top = rows.iter().position(|row| row.contains("B1 7")).unwrap();
            let rows_text = rows.join("\n");
            assert!(
                rows[top].contains("B2 8 master") && rows[top].contains("◀ ▶ View · PANEL"),
                "{rows_text}"
            );
            assert!(rows[top].matches("8 master").count() == 2);
            assert!(rows[top + 1].contains("5 trim<") && !rows[top + 1].contains("B2"));
            assert!(rows[top + 2].contains("3 start"));
            assert!(rows[top + 3].contains("1 cursor"));
            assert!(
                rows.iter().any(|row| row.contains("PAD BANK hold")),
                "{rows_text}"
            );
            assert!(rows[..top].iter().any(|row| row.contains("redo")));
        }
    }

    /// Scenario "Limiter feedback names a loud master".
    #[test]
    fn limiter_feedback_names_a_loud_master() {
        let at = Instant::now();
        for size in SIZES {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::Warn,
                size,
            };
            let mut app = fixture(case, at);
            let stats = std::sync::Arc::new(engine::rt::Stats::default());
            let mut engine = engine::Engine::with_sounds(48_000, vec![], vec![vec![1.5; 512]]);
            engine.enable_master_output();
            engine.set_stats(stats.clone());
            engine.handle(
                0,
                engine::Command::PadPress {
                    pad: 0,
                    velocity: 1.0,
                },
            );
            engine.process(&mut [0.0; 384], &mut [0.0; 384]);
            app.meters.observe(&stats, at);
            assert!(app.meters.snapshot(at).3);
            assert!(
                !app.meters
                    .snapshot(at + std::time::Duration::from_secs(1))
                    .3
            );
            let rows = drawn_rows(case, app, at);
            assert!(rows.iter().any(|row| row.contains("LIMIT")), "{rows:?}");
            assert!(
                rows.iter()
                    .any(|row| row.contains("Offline fixture: wait for loading")),
                "{rows:?}"
            );
        }
    }

    #[test]
    fn return_level_and_mute_fit_at_both_sizes() {
        for size in SIZES {
            let at = Instant::now();
            let case = Case {
                screen: Screen::Fx,
                mode: Mode::Normal,
                size,
            };
            let mut app = fixture(case, at);
            fixture_smc_knob_strip(&mut app, at);
            app.pads.fx[0].return_level = 72;
            app.pads.fx[0].return_muted = true;
            app.fx_param = 3;
            let rows = drawn_rows(case, app, at);
            assert!(
                rows.iter()
                    .any(|row| row.contains("return") && row.contains("72 % · muted")),
                "{rows:?}"
            );
            assert!(
                rows.iter()
                    .any(|row| row.contains("return") && row.contains("100 %")),
                "{rows:?}"
            );
        }
    }

    /// Scenario "Sound shape values fit on both terminal sizes".
    #[test]
    fn sound_shape_values_fit_on_both_terminal_sizes() {
        for size in SIZES {
            for smc in [false, true] {
                let at = Instant::now();
                let case = Case {
                    screen: Screen::Pads,
                    mode: Mode::Normal,
                    size,
                };
                for (param, expected) in [
                    (
                        pads::Param::FineTune,
                        vec!["TONE", "L 100 %", "fine", "-12 ct"],
                    ),
                    (
                        pads::Param::Velocity,
                        vec!["HIT", "velocity  30 dB", "exponential"],
                    ),
                ] {
                    let mut app = fixture(case, at);
                    if smc {
                        fixture_smc_knob_strip(&mut app, at);
                        let port = "SMC-PAD-Master offline";
                        let (producer, _consumer) = rtrb::RingBuffer::new(4);
                        let project = Arc::new(engine::rt::ProjectState::default());
                        let shared = Arc::new(midi::Shared::default());
                        app.publish_midi(&shared);
                        let (midi, worker) = midi::Midi::recorded(
                            app.profiles.clone(),
                            producer,
                            project.clone(),
                            shared,
                        );
                        midi.recorded_connect(port);
                        midi.recorded_smc_setup();
                        midi.recorded_bytes_at(port, &[0x99, 48, 100], &project, at);
                        midi.recorded_fence();
                        for event in midi.events.try_iter() {
                            app.input_sources.observe(&event, at);
                        }
                        assert!(app.input_sources.last_is_smc());
                        drop(midi);
                        worker.join().unwrap();
                    }
                    app.edit = true;
                    app.pads.param = param;
                    let abs = app.pads.selected_abs();
                    app.pads.shape[abs] = session::PadShape {
                        pan: -100,
                        cents: -12,
                        hold_ms: 2000,
                        exponential: true,
                        velocity_db: Some(30),
                        ..Default::default()
                    };
                    let rows = drawn_rows(case, app, at);
                    let fine = if smc {
                        "PAD BANK+E6 1 ct"
                    } else {
                        "Shift 1 ct"
                    };
                    let back = if smc { "P1 close" } else { "Esc back" };
                    let mut expected = expected;
                    // the fine-step row of TONE names the step and the way back
                    if param == pads::Param::FineTune {
                        expected.extend([fine, back]);
                    }
                    for expected in expected {
                        assert!(
                            rows.iter().any(|row| row.contains(expected)),
                            "{size:?} {smc} {expected}: {rows:?}"
                        );
                    }
                }

                let mut app = fixture(case, at);
                if smc {
                    fixture_smc_knob_strip(&mut app, at);
                }
                app.edit = true;
                app.pads.param = pads::Param::Hold;
                let abs = app.pads.selected_abs();
                app.pads.shape[abs].hold_ms = 2000;
                let rows = drawn_rows(case, app, at);
                assert!(
                    rows.iter()
                        .any(|row| row.contains("hold") && row.contains("2000 ms")),
                    "{size:?} {smc} {rows:?}"
                );
            }
        }
    }

    /// The text rows of an app drawn at `case`.
    fn drawn_rows(case: Case, app: App, now: Instant) -> Vec<String> {
        let keymap = Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0;
        let (_, buffer) = render_app(case, &keymap, app, now);
        buffer
            .content()
            .chunks(usize::from(case.size.0))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect())
            .collect()
    }

    /// `lines` stand right under each other in one cell of `rows`.
    fn stacked(rows: &[String], lines: &[&str]) -> bool {
        rows.windows(lines.len()).any(|window| {
            window[0].match_indices(lines[0]).any(|(at, _)| {
                let column = window[0][..at].chars().count();
                window[1..].iter().zip(&lines[1..]).all(|(row, line)| {
                    let near: String = row
                        .chars()
                        .skip(column.saturating_sub(4))
                        .take(13)
                        .collect();
                    near.contains(line)
                })
            })
        })
    }

    /// Scenario "A short two-word label also uses two lines" (command-panel).
    /// Scenario "Play range shows its state" (command-panel): three lines at 120×40.
    /// Scenario "Loop play shows its state at 80×26" (command-panel): two lines.
    #[test]
    fn a_short_two_word_label_also_uses_two_lines() {
        let now = Instant::now();
        for size in [(80, 26), (120, 40)] {
            let case = Case {
                screen: Screen::Pads,
                mode: Mode::PanelMain,
                size,
            };
            let app = fixture(case, now);
            let rows = drawn_rows(case, app, now);
            let all = rows.join("\n");
            assert!(
                stacked(&rows, &["copy", "pad"]),
                "copy over pad at {size:?}\n{all}"
            );
            assert!(!all.contains("copy pad"), "{all}");
            let case = Case {
                screen: Screen::Chop,
                mode: Mode::PanelMain,
                size,
            };
            let mut app = fixture(case, now);
            app.move_panel_page(1);
            let rows = drawn_rows(case, app, now);
            let all = rows.join("\n");
            if size == (120, 40) {
                assert!(stacked(&rows, &["play", "range", "slice"]), "{all}");
                assert!(stacked(&rows, &["loop", "off"]), "{all}");
            } else {
                assert!(stacked(&rows, &["play range", "slice"]), "{all}");
                assert!(stacked(&rows, &["loop", "off"]), "{all}");
            }
        }
    }

    /// Scenario "The slice edit marks the bounds to join" (chopping).
    /// Scenario "A two-word label uses two lines" (command-panel).
    #[test]
    fn the_slice_edit_marks_the_bounds_to_join() {
        let keymap = Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0;
        let magenta = ratatui::style::Color::Rgb(0xFF, 0x5F, 0xAE);
        for size in [(80, 26), (120, 40)] {
            let case = Case {
                screen: Screen::Chop,
                mode: Mode::PanelMain,
                size,
            };
            let now = Instant::now();
            let mut app = fixture(case, now);
            app.edit = true;
            assert!(app.chop.as_mut().unwrap().select_slice(2));
            let (_, buffer) = render_app(case, &keymap, app, now);
            let width = usize::from(size.0);
            let rows: Vec<Vec<&ratatui::buffer::Cell>> = buffer
                .content()
                .chunks(width)
                .map(|row| row.iter().collect())
                .collect();
            let text: Vec<String> = rows
                .iter()
                .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                .collect();
            let all = text.join("\n");
            assert!(all.contains("[Chop]"), "{all}");
            // each two-word label: the first word, and the second word right under it
            for (first, second) in [("join", "left"), ("join", "right")] {
                let found = text.windows(2).any(|pair| {
                    pair[0].match_indices(first).any(|(at, _)| {
                        let column = pair[0][..at].chars().count();
                        let below: String = pair[1]
                            .chars()
                            .skip(column.saturating_sub(2))
                            .take(9)
                            .collect();
                        below.contains(second)
                    })
                });
                assert!(found, "{first} over {second} at {size:?}\n{all}");
            }
            // the two bounds of slice 3 are the magenta lines on the wave
            // the bounds are the magenta lines (or the cursor on one) in the rows of the wave
            let wave_rows = rows.iter().filter(|row| {
                row.iter().any(|cell| {
                    cell.symbol()
                        .chars()
                        .any(|c| ('\u{2801}'..='\u{28FF}').contains(&c))
                })
            });
            let columns: std::collections::BTreeSet<usize> = wave_rows
                .flat_map(|row| {
                    row.iter().enumerate().filter_map(|(column, cell)| {
                        // the cursor stands on the start of a selected slice, over its bound
                        (cell.symbol() == "│" && cell.fg == magenta || cell.symbol() == "┃")
                            .then_some(column)
                    })
                })
                .collect();
            // at 80×26 the open panel leaves no room for the wave: the slice row marks it
            if size == (120, 40) {
                assert_eq!(columns.len(), 2, "{columns:?}\n{all}");
            } else {
                assert!(text.iter().any(|row| row.contains("!○")), "{all}");
            }
        }
    }

    /// Scenario "A hits notice leaves the fields readable" (screen-layout).
    #[test]
    fn a_hits_notice_leaves_the_fields_readable() {
        let keymap = Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0;
        for mode in [Mode::Normal, Mode::PanelMain] {
            for size in [(80, 26), (120, 40)] {
                let case = Case {
                    screen: Screen::Chop,
                    mode,
                    size,
                };
                let now = Instant::now();
                let mut app = fixture(case, now);
                crate::destroy::yes(&mut app, Action::ChopHits);
                let (_, buffer) = render_app(case, &keymap, app, now);
                let rows: Vec<String> = buffer
                    .content()
                    .chunks(usize::from(size.0))
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect())
                    .collect();
                let all = rows.join("\n");
                let row_of = |text: &str| rows.iter().position(|row| row.contains(text));
                let notice = row_of("by hits at -6 dB").expect(&all);
                for field in ["start 0.000 s", "length 1000 ms", "cursor 0.000 s"] {
                    let at = row_of(field).unwrap_or_else(|| panic!("{field} {size:?}\n{all}"));
                    assert_ne!(at, notice, "{field} {size:?}\n{all}");
                }
                // the notice row sits under the work area, over the help rows
                assert!(
                    notice > row_of("cursor 0.000 s").unwrap(),
                    "{size:?}\n{all}"
                );
            }
        }
    }

    /// Scenario "Assign keeps apply and cancel at 80 by 26" (screen-layout).
    #[test]
    fn assign_keeps_apply_and_cancel_at_80_by_26() {
        // the mode line belongs to the SMC-PAD knob strip; the words come from `fit_mode`
        let keymap = Keymap::from_toml(DEFAULT_KEYMAP).unwrap().0;
        let case = Case {
            screen: Screen::Chop,
            mode: Mode::PanelMain,
            size: (80, 26),
        };
        let now = Instant::now();
        let mut app = fixture(case, now);
        app.apply(Action::ChopAssign);
        app.apply(Action::PadPress {
            pad: 0,
            velocity: 1.0,
        });
        let line = app.mode_line(now).expect("Assign has a mode line");
        let (_, buffer) = render_app(case, &keymap, app, now);
        let rows: Vec<String> = buffer
            .content()
            .chunks(80)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect())
            .collect();
        let all = rows.join("\n");
        // by hand has nothing to apply: the line keeps its exit (222)
        let (apply, cancel) = if line.contains("place off") {
            ("ASSIGN", "place off")
        } else if line.contains("Pad B2") {
            ("P4×2 apply", "P1×2 cancel")
        } else if line.contains("P4 apply") {
            ("P4 apply", "P1 cancel")
        } else if line.contains("PAD BANK") {
            ("4 apply", "1 cancel")
        } else {
            ("Enter apply", "Esc cancel")
        };
        assert!(
            rows.iter()
                .any(|row| row.contains("ASSIGN") && row.contains(apply) && row.contains(cancel)),
            "{line}\n{all}"
        );
    }

    /// Scenario "Catalogue covers panel pages and safety" (screen-layout).
    /// Scenario "Exit recovery shows the reason and controls".
    /// Scenario "Catalogue covers help tasks and keys".
    #[test]
    fn catalogue_covers_help_tasks_and_keys() {
        let cases = matrix();
        validate(&cases).unwrap();
        let names: BTreeSet<_> = cases.iter().map(|case| case.name()).collect();
        for mode in ["help", "help-keys", "pattern-help", "pattern-help-keys"] {
            for (width, height) in SIZES {
                let name = format!("pads-{mode}-{width}x{height}.ansi");
                assert!(names.contains(&name), "{name}");
            }
        }
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        for (mode, text) in [
            (Mode::Help, "[THIS SCREEN]"),
            (Mode::HelpKeys, "[KEYS]"),
            (Mode::PatternHelp, "Record a beat"),
            (Mode::PatternHelpKeys, "PATTERN · "),
        ] {
            for size in SIZES {
                let case = Case {
                    screen: Screen::Pads,
                    mode,
                    size,
                };
                let (_, buffer) = render(case, &keymap);
                let shown: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
                assert!(shown.contains(text), "{}", case.name());
            }
        }
    }

    #[test]
    fn catalogue_covers_screens_and_existing_modes() {
        let cases = matrix();
        validate(&cases).unwrap();
        let (keymap, warnings) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        assert!(warnings.is_empty());
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../renders/screens");
        std::fs::create_dir_all(&directory).unwrap();
        for case in &cases {
            let now = Instant::now();
            let (bytes, buffer) = render_at(*case, &keymap, now);
            check_frame(*case, &buffer);
            assert!(
                bytes == render_at(*case, &keymap, now).0,
                "{} is not deterministic",
                case.name()
            );
            assert!(
                !bytes.windows(3).any(|bytes| bytes == b"\x1b_G"),
                "ANSI is not a kitty-composition test"
            );
            std::fs::write(directory.join(case.name()), bytes).unwrap();
        }
        println!(
            "Catalogue: {} ANSI files at 120x40 and 80x26 in renders/screens/",
            cases.len()
        );
    }

    /// Scenario "Controller frames show the controller input" (controller-reach).
    #[test]
    fn controller_frames_show_the_controller_input() {
        let (keymap, _) = Keymap::from_toml(DEFAULT_KEYMAP).unwrap();
        let mut frames = 0;
        for case in matrix()
            .into_iter()
            .filter(|case| case.mode.smc().is_some())
        {
            let (kind, latched) = case.mode.smc().unwrap();
            let (app, now) = super::input_tests::controller_reach::smc_frames::app(kind, latched);
            let inputs = app.status_feedback_at(now).inputs;
            assert!(
                !inputs[0].active,
                "{}: the keyboard is inactive",
                case.name()
            );
            assert!(
                inputs[1].active,
                "{}: the controller is active",
                case.name()
            );
            assert_eq!(
                app.panel.visible(),
                latched,
                "{}: the panel follows PAD BANK",
                case.name()
            );
            assert!(
                inputs[1].normal.trim().starts_with('M'),
                "{}: the status line names the device",
                case.name()
            );
            render(case, &keymap);
            frames += 1;
        }
        assert_eq!(frames, 52);
    }

    #[test]
    fn missing_catalogue_entries_fail_coverage() {
        let all = matrix();
        let mut missing = all.clone();
        let first = missing.remove(0);
        assert!(validate(&missing).unwrap_err().contains(&first.name()));
        missing.retain(|case| case.size != (80, 26));
        assert!(validate(&missing).unwrap_err().contains("80x26.ansi"));
        let mut duplicate = all.clone();
        duplicate.push(all[0]);
        assert!(validate(&duplicate).unwrap_err().contains("duplicate"));
        let mut invalid = all;
        invalid[0].size = (79, 26);
        assert!(validate(&invalid).unwrap_err().contains("unsupported"));
        let pages = Mode::ALL
            .iter()
            .copied()
            .filter(|mode| mode.applies(Screen::Pads) && mode.name().starts_with("edit-"))
            .count();
        assert_eq!(
            pages,
            pads::page_names().len(),
            "every current pad edit page needs a fixture"
        );
    }
}
