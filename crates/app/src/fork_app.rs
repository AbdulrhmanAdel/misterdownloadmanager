//! This fork's commands in the main window: "Extract when done" for the selected downloads, and
//! the More Options menu that holds them. Kept out of app.rs so that upstream's changes to that
//! file rarely collide with it. A child module of `app`: app.rs lists the [`Cmd`] variants and
//! calls the functions here.

use std::path::PathBuf;

use super::{App, Cmd};
use crate::chrome::MenuEntry;
use crate::model::{self, Item, Status};

impl App {
    /// An archive that hasn't finished: "Extract when done" can still be changed.
    fn can_toggle_extract(i: &Item) -> bool {
        i.status != Status::Complete
            && i.torrent.is_none()
            && i.video.is_none()
            && crate::extractq::archive_name(&i.file_name)
    }

    /// Is "Extract when done" on for every one of these downloads that can change it.
    fn extract_checked(&self, ids: &[u64]) -> bool {
        let mut any = false;
        for i in self
            .items
            .iter()
            .filter(|i| ids.contains(&i.id) && Self::can_toggle_extract(i))
        {
            any = true;
            let on = i.package.as_ref().map_or_else(
                || {
                    i.extract
                        .as_ref()
                        .map_or(self.settings.extract_auto, |e| e.auto)
                },
                |p| p.extract,
            );
            if !on {
                return false;
            }
        }
        any
    }

    /// More Options → Extract when done: switched for the selected archives that haven't finished.
    pub(super) fn toggle_extract(&mut self, target: Option<u64>) {
        let ids = self.targets(target);
        let on = !self.extract_checked(&ids);
        let global = (self.settings.extract_to_custom
            && !self.settings.extract_to.trim().is_empty())
        .then(|| PathBuf::from(self.settings.extract_to.trim()));
        for item in self
            .items
            .iter_mut()
            .filter(|i| ids.contains(&i.id) && Self::can_toggle_extract(i))
        {
            if let Some(p) = item.package.as_mut() {
                p.extract = on;
            } else {
                let to = item
                    .extract
                    .as_ref()
                    .and_then(|e| e.to.clone())
                    .or_else(|| global.clone());
                item.extract = Some(model::ItemExtract { auto: on, to });
            }
        }
        self.dirty = true;
    }

    /// More Options → Extract to a folder of my choice: the Options setting, switched here.
    pub(super) fn toggle_extract_to(&mut self) {
        self.settings.extract_to_custom = !self.settings.extract_to_custom;
        self.dirty = true;
    }

    /// More Options → Extract options…: Options, on the Archives page.
    pub(super) fn archive_options(&mut self, ctx: &egui::Context) {
        self.run(Cmd::Options, None, ctx);
        self.options = self.options.take().map(|o| o.on_page(10));
        self.raise_options = true;
    }

    /// The More Options menu: this fork's commands. "Extract when done" acts on the selected
    /// downloads, as it did in the right-click menu.
    pub(super) fn more_options_menu(&self) -> Vec<MenuEntry<Cmd>> {
        use MenuEntry::{Item as I, Sep};
        let ids = self.targets(None);
        let can_toggle = self
            .items
            .iter()
            .any(|i| ids.contains(&i.id) && Self::can_toggle_extract(i));
        vec![
            // i18n: More Options menu: check item: unpack the selected archives into their folder when they have downloaded
            I(
                "&Extract when done",
                Cmd::ToggleExtract,
                can_toggle,
                self.extract_checked(&ids),
            ),
            Sep,
            // i18n: More Options menu: check item: extracted files go to the folder set in Options → Archives instead of the archive's own
            I(
                "Extract to a &folder of my choice",
                Cmd::ToggleExtractTo,
                true,
                self.settings.extract_to_custom,
            ),
            // i18n: More Options menu: opens Options on the Archives page (the folder to extract to, and more)
            I("Extract &options...", Cmd::ArchiveOptions, true, false),
        ]
    }
}
