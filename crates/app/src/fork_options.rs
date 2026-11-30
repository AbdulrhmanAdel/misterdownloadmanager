//! This fork's "Extract to" rows of Options → Archives (JDownloader's "Extract to"), kept out of
//! options.rs so that upstream's changes to that file rarely collide with it. A child module of
//! `options`: options.rs calls [`extract_to_rows`] and moves what follows down by [`EXTRA`].

use egui::{Pos2, Ui, vec2};

use crate::settings::Settings;
use crate::winui::{self, ButtonKind, r};

/// What the rows add to the Archives page's height, in pixels: the group box grows by it and
/// the Link grabber group and what follows move down by it.
pub(super) const EXTRA: f32 = 46.0;

/// The check box, the folder box and its "..." button, at `o` (the page's origin).
pub(super) fn extract_to_rows(ui: &mut Ui, o: Pos2, s: &mut Settings) {
    // i18n: Options → Archives check box (JDownloader's "Extract to"): the folder below replaces the archive's own
    let to_tip = if s.extract_in_place {
        // i18n: Options → Archives, tooltip: extracting in place with HatchZip (a program's name) cannot go elsewhere
        "Extracting in place always uses the archive's folder."
    } else {
        // i18n: Options → Archives, tooltip of the "Extract to" check box
        "Where the files go: this folder instead of the one the archive is in."
    };
    winui::checkbox_light(
        ui,
        o + vec2(30.0, 347.0),
        &mut s.extract_to_custom,
        "Extract to this folder instead of the archive's:",
        true,
    )
    .on_hover_text(crate::i18n::t(to_tip));
    let to_on = s.extract_to_custom;
    winui::edit_light(
        ui,
        r(o, 30.0, 369.0, 330.0, 21.0),
        &mut s.extract_to,
        to_on,
        false,
    );
    // i18n: Options → Archives: the title of the window, and the tooltip of the button, that pick the folder to extract to
    let to_title = crate::i18n::t("Choose the folder to extract to");
    let to_kind = if to_on {
        ButtonKind::Normal
    } else {
        ButtonKind::Disabled
    };
    if winui::button_light(ui, r(o, 365.0, 369.0, 27.0, 21.0), "...", to_kind, false)
        .on_hover_text(to_title)
        .clicked()
    {
        let title = to_title.to_owned();
        winui::start_pick(ui.ctx(), "options-extract-to", move || {
            crate::winui::file_dialog(&title).pick_folder()
        });
    }
    if let Some(dir) = winui::picked(ui.ctx(), "options-extract-to") {
        s.extract_to = dir.display().to_string();
    }
}
