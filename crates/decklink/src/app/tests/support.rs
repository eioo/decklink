use crate::app::{
    AppState, Screen, sample_artwork_picker, sample_candidate_artwork, sample_catalog_status,
    sample_import_backups, sample_import_review, sample_library, sample_roots,
    sample_steam_overview, sample_steam_status,
};
use crate::services::artwork::ArtworkKeyStatus;

pub use rune::{Env, Key, KeyEvent, Mods, Runtime};

/// Canonical test-state builders for app and UI tests.
pub(crate) struct TestApp;

impl TestApp {
    /// An otherwise empty app with no filesystem context.
    pub(crate) fn empty() -> AppState {
        AppState {
            context: None,
            library_loading: false,
            ..AppState::default()
        }
    }

    /// The deterministic sample library and scan roots.
    pub(crate) fn library() -> AppState {
        let mut state = Self::empty();
        state.library = Some(sample_library());
        state.roots.replace(sample_roots());
        state.view = Default::default();
        state
    }

    /// The sample library with a live Steam status attached.
    pub(crate) fn with_steam() -> AppState {
        let mut state = Self::library();
        state.steam.replace(sample_steam_status());
        state
    }

    /// The sample library on the Settings scene.
    pub(crate) fn settings() -> AppState {
        let mut state = Self::library();
        state.screen = Screen::Settings;
        state.settings.steam.replace(sample_steam_overview());
        state.settings.catalog.status = Some(sample_catalog_status());
        state.settings.catalog.loading = false;
        state.settings.artwork.status = Some(ArtworkKeyStatus {
            configured: true,
            storage: "keyring",
        });
        state.settings.artwork.status_loading = false;
        state.settings.artwork.editing = false;
        state.settings.backups.replace(sample_import_backups());
        state
    }

    /// The sample library with the recommended Celeste target inspected.
    pub(crate) fn with_inspector() -> AppState {
        let mut state = Self::library();
        let id = state
            .library
            .as_ref()
            .expect("sample library")
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .expect("sample Celeste")
            .id
            .clone();
        state.open_inspector(&id);
        state
    }

    /// The inspected game with one saved artwork selection.
    pub(crate) fn inspector_artwork() -> AppState {
        let mut state = Self::with_inspector();
        let id = state
            .inspector
            .candidate_id()
            .expect("inspected candidate")
            .to_owned();
        state
            .artwork_ui
            .selections
            .value_mut()
            .expect("selections")
            .insert(id.clone(), sample_candidate_artwork(&id, "Celeste"));
        state
    }

    /// The inspected game with saved artwork and an open artwork picker.
    pub(crate) fn artwork_picker() -> AppState {
        let mut state = Self::inspector_artwork();
        let id = state
            .inspector
            .candidate_id()
            .expect("inspected candidate")
            .to_owned();
        state.artwork_ui.picker = Some(sample_artwork_picker(&id, "Celeste"));
        state
    }

    /// The inspected game with an import review pending.
    pub(crate) fn import() -> AppState {
        let mut state = Self::inspector_artwork();
        let id = state
            .inspector
            .candidate_id()
            .expect("inspected candidate")
            .to_owned();
        state.import = sample_import_review(&id);
        state
    }
}

pub(super) fn sample_state() -> AppState {
    TestApp::library()
}

pub(super) fn artwork_picker_state() -> AppState {
    TestApp::artwork_picker()
}

pub(super) fn inspector_artwork_state() -> AppState {
    TestApp::inspector_artwork()
}

pub(super) fn import_state() -> AppState {
    TestApp::import()
}
