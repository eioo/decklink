//! Settings requests, Steam target confirmation and catalog refresh state.

mod artwork;
mod backups;
mod catalog;
mod manual;
mod roots;
mod steam;

pub use artwork::{
    begin_artwork_key_edit, cancel_artwork_key_edit, clear_artwork_key, open_artwork_source_menu,
    save_artwork_key, test_artwork_key,
};
pub use backups::{
    begin_restore_backup, cancel_restore_backup, refresh as refresh_backups, restore_backup,
};
pub use manual::add as add_manual_executable;
pub use roots::{add as add_scan_root, remove as remove_scan_root, set_error as set_roots_error};
pub use steam::{refresh as refresh_steam, select as select_steam};

use rune::{Latest, TextEdit};

use crate::app::AppState;
use crate::app::load::Load;
use crate::artwork::model::{ArtworkPreferences, OfficialArtworkSource};
use crate::catalog::CatalogStatus;
use crate::services::artwork::ArtworkKeyStatus;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::offline_import::{ImportBackupList, ImportBackupSummary};
use crate::steam::targets::SteamOverview;
use crate::storage::scan_roots::ScanRoot;

#[derive(Clone)]
pub struct ArtworkFeedback {
    pub error: bool,
    pub text: String,
}

#[derive(Default)]
pub struct SteamPanel {
    pub load: Load<SteamOverview>,
    pub target_busy: bool,
    target_select: Latest<Result<SteamOverview, String>>,
}

impl SteamPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker.clone());
        self.target_select.set_waker(waker);
    }
}

impl std::ops::Deref for SteamPanel {
    type Target = Load<SteamOverview>;

    fn deref(&self) -> &Self::Target {
        &self.load
    }
}

impl std::ops::DerefMut for SteamPanel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.load
    }
}

#[derive(Default)]
pub struct RootsPanel {
    pub load: Load<Vec<ScanRoot>>,
}

impl RootsPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker);
    }
}

impl std::ops::Deref for RootsPanel {
    type Target = Load<Vec<ScanRoot>>;

    fn deref(&self) -> &Self::Target {
        &self.load
    }
}

impl std::ops::DerefMut for RootsPanel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.load
    }
}

#[derive(Default)]
pub struct ManualPanel {
    pub load: Load<LibrarySnapshot>,
    pub notice: Option<String>,
}

impl ManualPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker);
    }
}

impl std::ops::Deref for ManualPanel {
    type Target = Load<LibrarySnapshot>;

    fn deref(&self) -> &Self::Target {
        &self.load
    }
}

impl std::ops::DerefMut for ManualPanel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.load
    }
}

#[derive(Default)]
pub struct ArtworkPanel {
    pub source: OfficialArtworkSource,
    pub source_loading: bool,
    pub source_busy: bool,
    pub source_error: Option<String>,
    pub status: Option<ArtworkKeyStatus>,
    pub status_loading: bool,
    pub status_error: Option<String>,
    pub key: TextEdit,
    pub editing: bool,
    pub key_busy: bool,
    pub feedback: Option<ArtworkFeedback>,
    source_load: Latest<Result<ArtworkPreferences, String>>,
    status_load: Latest<Result<ArtworkKeyStatus, String>>,
    source_save: Latest<Result<ArtworkPreferences, String>>,
    key_write: Latest<Result<ArtworkKeyStatus, String>>,
    key_test: Latest<Result<(), String>>,
    key_clear: Latest<Result<ArtworkKeyStatus, String>>,
}

impl ArtworkPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.source_load.set_waker(waker.clone());
        self.status_load.set_waker(waker.clone());
        self.source_save.set_waker(waker.clone());
        self.key_write.set_waker(waker.clone());
        self.key_test.set_waker(waker.clone());
        self.key_clear.set_waker(waker);
    }
}

#[derive(Default)]
pub struct CatalogPanel {
    pub status: Option<CatalogStatus>,
    pub loading: bool,
    pub error: Option<String>,
    bootstrap: bool,
    load: Latest<CatalogStatus>,
    poll_load: Latest<CatalogStatus>,
    refresh: Latest<Result<CatalogStatus, String>>,
    last_poll: f64,
}

impl CatalogPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker.clone());
        self.poll_load.set_waker(waker.clone());
        self.refresh.set_waker(waker);
    }
}

#[derive(Default)]
pub struct BackupsPanel {
    pub load: Load<ImportBackupList>,
    pub restore: Load<ImportBackupSummary>,
    pub notice: Option<String>,
    pub confirm: Option<String>,
    pub restoring: Option<String>,
}

impl BackupsPanel {
    fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker.clone());
        self.restore.set_waker(waker);
    }
}

impl std::ops::Deref for BackupsPanel {
    type Target = Load<ImportBackupList>;

    fn deref(&self) -> &Self::Target {
        &self.load
    }
}

impl std::ops::DerefMut for BackupsPanel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.load
    }
}

#[derive(Default)]
pub struct SettingsState {
    pub steam: SteamPanel,
    pub roots: RootsPanel,
    pub manual: ManualPanel,
    pub artwork: ArtworkPanel,
    pub catalog: CatalogPanel,
    pub backups: BackupsPanel,
}

impl SettingsState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.steam.set_waker(waker.clone());
        self.roots.set_waker(waker.clone());
        self.manual.set_waker(waker.clone());
        self.artwork.set_waker(waker.clone());
        self.catalog.set_waker(waker.clone());
        self.backups.set_waker(waker);
    }
}

pub fn open(s: &mut AppState) {
    if s.context.is_none() {
        return;
    }
    if s.settings.steam.value().is_none() && !s.settings.steam.loading() {
        steam::refresh(s);
    }
    if s.settings.catalog.status.is_none() && !s.settings.catalog.loading {
        catalog::refresh_status(s);
    }
    artwork::refresh(s);
    backups::refresh(s);
}

pub fn bootstrap_catalog(s: &mut AppState) {
    catalog::bootstrap(s);
}

pub fn refresh_catalog(s: &mut AppState) {
    catalog::refresh(s);
}

pub fn poll(s: &mut AppState, now: f64) -> bool {
    let mut changed = false;
    changed |= steam::poll(s);
    changed |= artwork::poll(s);
    changed |= roots::poll(s);
    changed |= manual::poll(s);
    changed |= backups::poll(s);
    changed |= catalog::poll(s, now);
    changed
}

#[cfg(test)]
mod tests;
