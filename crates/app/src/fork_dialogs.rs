//! This fork's "Extract when done" row of Download File Info, kept out of dialogs.rs so that
//! upstream's changes to that file rarely collide with it. A child module of `dialogs`: it uses
//! the dialog's private fields and layout; dialogs.rs only calls the functions here.

use std::path::{Path, PathBuf};

use egui::{Pos2, Ui, vec2};

use super::{FileInfo, FileInfoLayout};
use crate::winui::{self, ButtonKind, r};

/// What the extract row adds to the window's height, in pixels.
const ROW: f32 = 28.0;

impl FileInfo {
    /// Is the extract row shown: Save As names an archive.
    fn extract_row(&self) -> bool {
        crate::extractq::archive_name(
            &Path::new(&self.save_as)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        )
    }

    /// The row's height: the window grows by it, what is below moves down.
    pub(super) fn extract_row_height(&self) -> f32 {
        if self.extract_row() { ROW } else { 0.0 }
    }

    /// The choice made in the extract row, when it was shown.
    pub fn extraction(&self) -> Option<crate::model::ItemExtract> {
        let to = self.extract_to.trim();
        self.extract_row().then(|| crate::model::ItemExtract {
            auto: self.extract_auto,
            to: (!to.is_empty()).then(|| PathBuf::from(to)),
        })
    }

    /// Draws the row (nothing when Save As isn't an archive): the check box, the folder and its
    /// "..." button.
    pub(super) fn draw_extract_row(&mut self, ui: &mut Ui, o: Pos2) {
        if !self.extract_row() {
            return;
        }
        winui::checkbox(
            ui,
            o + vec2(96.0, 152.0),
            &mut self.extract_auto,
            // i18n: Download File Info: a check box, ticked to extract the archive when it has downloaded
            crate::i18n::t("Extract when done"),
            true,
        );
        let on = self.extract_auto;
        winui::edit(
            ui,
            r(o, 250.0, 148.0, 176.0, 23.0),
            &mut self.extract_to,
            on,
            false,
        );
        // i18n: Download File Info: the title of the window, and the tooltip of the button, that pick the folder to extract to
        let title = crate::i18n::t("Choose the folder to extract to");
        let kind = if on {
            ButtonKind::Normal
        } else {
            ButtonKind::Disabled
        };
        if winui::button(ui, r(o, 432.0, 148.0, 30.0, 23.0), "...", kind, false, None)
            .on_hover_text(title)
            .clicked()
        {
            winui::start_pick(ui.ctx(), "dfi-extract-to", move || {
                crate::winui::file_dialog(title).pick_folder()
            });
        }
        if let Some(dir) = winui::picked(ui.ctx(), "dfi-extract-to") {
            self.extract_to = dir.display().to_string();
        }
    }
}

impl FileInfoLayout {
    /// With the extract row in: what is below it (Description, "Download through") moves down.
    pub(super) fn with_extract_row(mut self, ey: f32) -> Self {
        let down = vec2(0.0, ey);
        self.description_label.y += ey;
        self.description = self.description.translate(down);
        self.through.y += ey;
        self
    }
}
