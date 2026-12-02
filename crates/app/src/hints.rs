//! The hint line under the help groups (220): at most 5 items, each a control and at most
//! 2 words. After an SMC-PAD input only Settings shows it; the panel and the mode line
//! carry the device words on the other screens.

use super::{App, Screen};

pub(super) fn hint_for(app: &App) -> Option<String> {
    let undo = app.undo_words();
    let undo = (undo != "undo").then(|| format!(" · {undo} undo"));
    let text = match app.screen {
        Screen::Pads if app.pattern_view.edit => {
            format!("pads toggle hits{}", undo.unwrap_or_default())
        }
        Screen::Pads if app.pattern_view.overview => if app.pattern_view.hide_empty_banks {
            "pads play · empty rows hidden"
        } else {
            "pads play · empty rows shown"
        }
        .into(),
        Screen::Pads if app.pads.file.iter().all(Option::is_none) => {
            "F6 files · Enter take · pad place".into()
        }
        Screen::Pads => "1-V play · Shift full hit".into(),
        Screen::Fx => "Tab FX slot · I K select · J L change".into(),
        Screen::Files if app.browser.editing => "type filter · Enter keep · Esc clear".into(),
        Screen::Files => "Enter take · pad place · Ctrl+Enter selected pad".into(),
        Screen::Settings => app.settings_hint().into(),
        Screen::Chop if app.by_hand() => "pad place slice · Esc place off".into(),
        Screen::Chop if app.plan.is_some() => "pad start pad · Enter apply".into(),
        // the next step of the chop (35): start it, lay it out, then fine-tune the bounds
        Screen::Chop if app.edit => return None,
        Screen::Chop if app.chop.as_ref().is_some_and(|c| c.slices().len() > 1) => {
            if app.linked_pads() > 0 && app.slices_on_no_pad() > 0 {
                "P to pads · J L slice · pad place".into()
            } else if app.linked_pads() > 0 {
                "Ctrl+J Ctrl+L move bound".into()
            } else {
                "P to pads · pad hear slice".into()
            }
        }
        Screen::Chop => "Y equal parts · M cut · P to pads".into(),
    };
    Some(text)
}
