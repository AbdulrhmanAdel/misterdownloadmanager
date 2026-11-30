//! This fork's "Extract when done" row of File Properties, kept out of properties.rs so that
//! upstream's changes to that file rarely collide with it. A child module of `properties`:
//! properties.rs holds one [`ExtractRow`] and calls the functions here.

use std::path::PathBuf;

use egui::{Pos2, Ui, vec2};

use crate::model::{Item, ItemExtract};
use crate::winui::{self, ButtonKind, r};

/// What the row adds to the window's height, in pixels.
const ROW: f32 = 28.0;

/// The row: shown for an archive that isn't a torrent, a video or a package's.
pub(super) struct ExtractRow {
    shown: bool,
    auto: bool,
    to: String,
    /// The row as it opened: OK keeps the download's own choice (or Options') when untouched.
    was: (bool, String),
}

impl ExtractRow {
    /// The row's start: the download's own choice (a blank folder there is the archive's),
    /// else Options → Archives'.
    pub(super) fn new(item: &Item, settings: &crate::settings::Settings) -> Self {
        let auto = item
            .extract
            .as_ref()
            .map_or(settings.extract_auto, |e| e.auto);
        let to = match &item.extract {
            Some(e) => e.to.clone(),
            None => (settings.extract_to_custom && !settings.extract_to.trim().is_empty())
                .then(|| PathBuf::from(settings.extract_to.trim())),
        };
        let to = to.map(|p| p.display().to_string()).unwrap_or_default();
        ExtractRow {
            shown: item.torrent.is_none()
                && item.video.is_none()
                && item.package.is_none()
                && crate::extractq::archive_name(&item.file_name),
            auto,
            was: (auto, to.clone()),
            to,
        }
    }

    /// The window grows by the row, what is below it moves down.
    pub(super) fn height(&self) -> f32 {
        if self.shown { ROW } else { 0.0 }
    }

    /// What OK changes: the choice, when the row was shown and touched.
    pub(super) fn changed(&self) -> Option<ItemExtract> {
        (self.shown && (self.auto, self.to.clone()) != self.was).then(|| {
            let to = self.to.trim();
            ItemExtract {
                auto: self.auto,
                to: (!to.is_empty()).then(|| PathBuf::from(to)),
            }
        })
    }

    /// Draws the row at `o` (nothing when it isn't shown): the folder box starts at `col` and
    /// the window is `w` wide.
    pub(super) fn draw(&mut self, ui: &mut Ui, o: Pos2, col: f32, w: f32) {
        if !self.shown {
            return;
        }
        winui::checkbox_light(
            ui,
            o + vec2(11.0, 241.0),
            &mut self.auto,
            // i18n: File Properties: a check box, ticked to extract the archive when it has downloaded
            crate::i18n::t("Extract when done"),
            true,
        );
        let on = self.auto;
        winui::edit_light(
            ui,
            r(o, col, 236.0, w - 10.0 - 34.0 - col, 23.0),
            &mut self.to,
            on,
            false,
        );
        // i18n: File Properties: the title of the window, and the tooltip of the button, that pick the folder to extract to
        let title = crate::i18n::t("Choose the folder to extract to");
        let kind = if on {
            ButtonKind::Normal
        } else {
            ButtonKind::Disabled
        };
        if winui::button_light(ui, r(o, w - 40.0, 236.0, 30.0, 23.0), "...", kind, false)
            .on_hover_text(title)
            .clicked()
        {
            winui::start_pick(ui.ctx(), "props-extract-to", move || {
                crate::winui::file_dialog(title).pick_folder()
            });
        }
        if let Some(dir) = winui::picked(ui.ctx(), "props-extract-to") {
            self.to = dir.display().to_string();
        }
    }
}
