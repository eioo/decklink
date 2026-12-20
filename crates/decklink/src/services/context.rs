use std::any::Any;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;

use crate::artwork::cover_cache::CoverCache;
use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkGame, ArtworkPreferences, CandidateArtwork,
    OfficialArtworkSource,
};
use crate::catalog::CatalogState;
use crate::services::artwork::{ArtworkKeyStatus, ArtworkState};
use crate::services::discovery::DiscoveryState;
use crate::services::discovery::library::{
    CandidateEdit, IdentityEdit, InstallationEdit, LibrarySnapshot,
};
use crate::services::discovery::scan::ScanJobView;
use crate::services::offline_import::OfflineImportState;
use crate::services::steam::SteamTargetRequest;
use crate::steam::compatibility::CompatibilityTool;
use crate::steam::lifecycle::SteamLifecycleOutcome;
use crate::steam::live::models::{
    LiveArtworkResult, LiveShortcutDraft, LiveShortcutList, LiveShortcutUpdate,
    LiveShortcutWriteResult, SteamLiveStatus,
};
use crate::steam::offline_import::{
    ImportBackupList, ImportBackupSummary, OfflineImportOutcome, OfflineImportPlan,
    OfflineShortcutDraft,
};
use crate::steam::targets::SteamOverview;
use crate::storage::scan_roots::ScanRoot;

pub const APP_ID: &str = "com.eioo.decklink";

pub type ArtworkBatch = Vec<(String, Result<Vec<u8>, String>)>;

/// Filesystem roots resolved once at startup. Resolving them here keeps existing
/// user data: the previous desktop shell used `<config>/<identifier>`,
/// `<data>/<identifier>` and `<cache>/<identifier>` on Linux.
#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, String> {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .ok_or_else(|| "Could not resolve the home directory.".to_owned())?;

        let config_root = env_dir("XDG_CONFIG_HOME", &home, ".config");
        let data_root = env_dir("XDG_DATA_HOME", &home, ".local/share");
        let cache_root = env_dir("XDG_CACHE_HOME", &home, ".cache");

        let paths = Self {
            config: config_root.join(APP_ID),
            data: data_root.join(APP_ID),
            cache: cache_root.join(APP_ID),
        };
        for directory in [&paths.config, &paths.data, &paths.cache] {
            std::fs::create_dir_all(directory).map_err(|error| {
                format!(
                    "Could not create the app directory {}: {error}",
                    directory.display()
                )
            })?;
        }
        Ok(paths)
    }
}

fn env_dir(variable: &str, home: &std::path::Path, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(fallback))
}

/// The backend's owned state, shared with background workers.
pub struct AppContext {
    pub paths: AppPaths,
    pub discovery: DiscoveryState,
    pub artwork: ArtworkState,
    pub catalog: CatalogState,
    pub offline_import: OfflineImportState,
    runtime: tokio::runtime::Runtime,
    http: reqwest::Client,
}

impl AppContext {
    pub fn new(paths: AppPaths) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("Could not start the background runtime: {error}"))?;
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("DeckLink")
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| format!("Could not start the artwork client: {error}"))?;
        Ok(Self {
            paths,
            discovery: DiscoveryState::default(),
            artwork: ArtworkState::default(),
            catalog: CatalogState::default(),
            offline_import: OfflineImportState::default(),
            runtime,
            http,
        })
    }

    pub fn path(&self) -> PathResolver<'_> {
        PathResolver(&self.paths)
    }

    pub fn library(self: &Arc<Self>) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::list_library(self.clone(), self.state())
    }

    pub fn update_candidate(
        self: &Arc<Self>,
        edit: CandidateEdit,
    ) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::update_candidate(self.clone(), self.state(), edit)
    }

    pub fn update_candidate_with_identity(
        self: &Arc<Self>,
        edit: CandidateEdit,
        identity: Option<IdentityEdit>,
    ) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::update_candidate_with_identity(
            self.clone(),
            self.state(),
            edit,
            identity,
        )
    }

    pub fn update_installation(
        self: &Arc<Self>,
        edit: InstallationEdit,
    ) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::update_installation(self.clone(), self.state(), edit)
    }

    pub fn validate_steam_identities(
        self: &Arc<Self>,
        requests: Vec<crate::services::discovery::identity::SteamIdentityRequest>,
    ) -> Result<Vec<crate::services::discovery::identity::SteamIdentityValidation>, String> {
        self.runtime.block_on(
            crate::services::discovery::identity::validate_steam_identities(
                self.clone(),
                self.state(),
                requests,
            ),
        )
    }

    pub fn compatibility_tools(self: &Arc<Self>) -> Result<Vec<CompatibilityTool>, String> {
        crate::services::steam::list_compatibility_tools()
    }

    pub fn scan_roots(self: &Arc<Self>) -> Result<Vec<ScanRoot>, String> {
        crate::services::discovery::roots::list_scan_roots(self.clone(), self.state())
    }

    pub fn add_scan_root(self: &Arc<Self>, path: String) -> Result<Vec<ScanRoot>, String> {
        crate::services::discovery::roots::add_scan_root(self.clone(), self.state(), path)
    }

    pub fn remove_scan_root(self: &Arc<Self>, id: String) -> Result<Vec<ScanRoot>, String> {
        crate::services::discovery::roots::remove_scan_root(self.clone(), self.state(), id)
    }

    pub fn add_manual_executable(
        self: &Arc<Self>,
        path: String,
    ) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::add_manual_executable(self.clone(), self.state(), path)
    }

    pub fn remove_manual_candidate(
        self: &Arc<Self>,
        id: String,
    ) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::remove_manual_candidate(self.clone(), self.state(), id)
    }

    pub fn start_scan(self: &Arc<Self>) -> Result<ScanJobView, String> {
        crate::services::discovery::scan::start_scan(self.clone(), self.state(), None)
    }

    pub fn scan_status(self: &Arc<Self>, job_id: String) -> Result<ScanJobView, String> {
        crate::services::discovery::scan::get_scan_status(self.state(), job_id)
    }

    pub fn cancel_scan(self: &Arc<Self>, job_id: String) -> Result<(), String> {
        crate::services::discovery::scan::cancel_scan(self.state(), job_id)
    }

    pub fn steam_live_status(self: &Arc<Self>) -> Result<SteamLiveStatus, String> {
        self.runtime
            .block_on(crate::services::steam::get_steam_live_status())
            .map_err(|error| error.message)
    }

    pub fn live_shortcuts(self: &Arc<Self>) -> Result<LiveShortcutList, String> {
        self.runtime
            .block_on(crate::services::steam::list_live_shortcuts())
            .map_err(|error| error.message)
    }

    pub fn close_steam(self: &Arc<Self>) -> Result<SteamLifecycleOutcome, String> {
        self.runtime
            .block_on(crate::services::steam::close_steam(true))
    }

    pub fn launch_steam(self: &Arc<Self>) -> Result<(), String> {
        crate::services::steam::launch_steam(self.clone(), true)
    }

    pub fn create_live_shortcut(
        self: &Arc<Self>,
        draft: LiveShortcutDraft,
    ) -> Result<LiveShortcutWriteResult, String> {
        self.runtime
            .block_on(crate::services::steam::create_live_shortcut(draft))
            .map_err(|error| error.message)
    }

    pub fn update_live_shortcut(
        self: &Arc<Self>,
        update: LiveShortcutUpdate,
    ) -> Result<LiveShortcutWriteResult, String> {
        self.runtime
            .block_on(crate::services::steam::update_live_shortcut(update))
            .map_err(|error| error.message)
    }

    pub fn apply_live_artwork(
        self: &Arc<Self>,
        candidate_id: String,
        app_id: u32,
    ) -> Result<LiveArtworkResult, String> {
        self.runtime
            .block_on(crate::services::artwork::apply_live_artwork(
                self.clone(),
                self.state(),
                candidate_id,
                app_id,
                true,
            ))
            .map_err(|error| error.message)
    }

    pub fn plan_offline_import(
        self: &Arc<Self>,
        drafts: Vec<OfflineShortcutDraft>,
    ) -> Result<OfflineImportPlan, String> {
        crate::services::offline_import::plan_offline_import(self.clone(), drafts)
    }

    pub fn apply_offline_import(
        self: &Arc<Self>,
        plan: OfflineImportPlan,
    ) -> Result<OfflineImportOutcome, String> {
        self.runtime
            .block_on(crate::services::offline_import::apply_offline_import(
                self.clone(),
                self.state(),
                self.state(),
                plan,
                true,
            ))
    }

    pub fn import_backups(self: &Arc<Self>) -> Result<ImportBackupList, String> {
        crate::services::offline_import::list_import_backups(self.clone())
    }

    pub fn restore_import_backup(
        self: &Arc<Self>,
        backup_id: String,
    ) -> Result<ImportBackupSummary, String> {
        crate::services::offline_import::restore_import_backup(
            self.clone(),
            self.state(),
            backup_id,
            true,
        )
    }

    pub fn steam_targets(self: &Arc<Self>) -> Result<SteamOverview, String> {
        crate::services::steam::list_steam_targets(self.clone())
    }

    pub fn set_steam_target(
        self: &Arc<Self>,
        installation_id: String,
        account_id: String,
    ) -> Result<SteamOverview, String> {
        crate::services::steam::set_steam_target(
            self.clone(),
            SteamTargetRequest {
                installation_id,
                account_id,
            },
        )
    }

    pub fn catalog_status(self: &Arc<Self>) -> crate::catalog::CatalogStatus {
        self.runtime
            .block_on(crate::services::catalog::steam_catalog_status(self.clone()))
    }

    pub fn refresh_catalog(self: &Arc<Self>) -> Result<crate::catalog::CatalogStatus, String> {
        self.refresh_catalog_with(true)
    }

    pub fn refresh_catalog_in_background(
        self: &Arc<Self>,
    ) -> Result<crate::catalog::CatalogStatus, String> {
        self.refresh_catalog_with(false)
    }

    fn refresh_catalog_with(
        self: &Arc<Self>,
        force: bool,
    ) -> Result<crate::catalog::CatalogStatus, String> {
        self.runtime
            .block_on(crate::services::catalog::steam_catalog_refresh(
                self.clone(),
                self.state(),
                force,
            ))
    }

    /// Saved artwork URLs for library covers. Only validated portrait choices are used;
    /// a saved candidate without a portrait falls back to its first valid choice.
    pub fn saved_artwork_urls(self: &Arc<Self>) -> Result<Vec<(String, String)>, String> {
        let saved = crate::services::artwork::load_saved_artwork(self, &self.artwork)?;
        let mut urls = Vec::new();
        for entry in saved {
            crate::artwork::model::validate_candidate_artwork(&entry)?;
            let choice = entry
                .choices
                .iter()
                .find(|choice| choice.category == ArtworkCategory::Portrait)
                .or_else(|| entry.choices.first());
            if let Some(choice) = choice {
                urls.push((entry.candidate_id, choice.asset.url.clone()));
            }
        }
        Ok(urls)
    }

    pub fn candidate_artwork(self: &Arc<Self>) -> Result<Vec<CandidateArtwork>, String> {
        crate::services::artwork::list_candidate_artwork(self.clone(), self.state())
    }

    pub fn artwork_preferences(self: &Arc<Self>) -> Result<ArtworkPreferences, String> {
        crate::services::artwork::get_artwork_preferences(self.clone())
    }

    pub fn set_artwork_source(
        self: &Arc<Self>,
        source: OfficialArtworkSource,
    ) -> Result<ArtworkPreferences, String> {
        crate::services::artwork::set_official_artwork_source(self.clone(), source)
    }

    pub fn artwork_key_status(self: &Arc<Self>) -> Result<ArtworkKeyStatus, String> {
        crate::services::artwork::get_artwork_key_status(self.clone(), self.state())
    }

    pub fn save_artwork_key(self: &Arc<Self>, key: String) -> Result<ArtworkKeyStatus, String> {
        crate::services::artwork::set_artwork_key(self.clone(), self.state(), key)
    }

    pub fn clear_artwork_key(self: &Arc<Self>) -> Result<ArtworkKeyStatus, String> {
        crate::services::artwork::clear_artwork_key(self.clone(), self.state())
    }

    pub fn test_artwork_key(self: &Arc<Self>) -> Result<(), String> {
        self.runtime
            .block_on(crate::services::artwork::test_artwork_key(
                self.clone(),
                self.state(),
            ))
    }

    pub fn apply_official_artwork(
        self: &Arc<Self>,
        candidate_id: String,
        title: String,
        review_match: Option<bool>,
        use_steam: Option<bool>,
    ) -> Result<crate::services::artwork::OfficialArtworkOutcome, String> {
        self.runtime
            .block_on(crate::services::artwork::apply_official_artwork(
                self.clone(),
                self.state(),
                self.state(),
                self.state(),
                candidate_id,
                title,
                review_match,
                use_steam,
            ))
    }

    pub fn clear_candidate_artwork(
        self: &Arc<Self>,
        candidate_id: String,
    ) -> Result<Vec<CandidateArtwork>, String> {
        crate::services::artwork::clear_candidate_artwork(self.clone(), self.state(), candidate_id)
    }

    pub fn save_candidate_artwork(
        self: &Arc<Self>,
        artwork: CandidateArtwork,
    ) -> Result<Vec<CandidateArtwork>, String> {
        crate::services::artwork::save_candidate_artwork(
            self.clone(),
            self.state(),
            self.state(),
            artwork,
        )
    }

    pub fn search_artwork_games(
        self: &Arc<Self>,
        query: String,
    ) -> Result<Vec<ArtworkGame>, String> {
        self.runtime
            .block_on(crate::services::artwork::search_artwork_games(
                self.clone(),
                self.state(),
                query,
            ))
    }

    pub fn list_artwork(
        self: &Arc<Self>,
        game_id: u64,
        category: ArtworkCategory,
    ) -> Result<Vec<ArtworkAsset>, String> {
        self.runtime
            .block_on(crate::services::artwork::list_artwork(
                self.clone(),
                self.state(),
                game_id,
                category,
            ))
    }

    pub fn confirm_steam_match(
        self: &Arc<Self>,
        game_key: String,
        app_id: u32,
    ) -> Result<(), String> {
        crate::services::catalog::steam_confirm_match(self.clone(), game_key, app_id)
    }

    pub fn fetch_artwork(self: &Arc<Self>, urls: Vec<(String, String)>) -> ArtworkBatch {
        use futures_util::StreamExt;

        const MAX_BYTES: usize = 8 * 1024 * 1024;
        let client = self.http.clone();
        let cache = CoverCache::new(self.paths.cache.join("cover-cache"));
        self.runtime.block_on(async move {
            futures_util::stream::iter(urls.into_iter().map(|(candidate_id, url)| {
                let client = client.clone();
                let cache = cache.clone();
                async move {
                    let result = async {
                        if let Some(bytes) = cache.get(&url) {
                            return Ok(bytes);
                        }
                        let response = client
                            .get(&url)
                            .send()
                            .await
                            .map_err(|error| format!("Artwork request failed: {error}"))?;
                        if !response.status().is_success() {
                            return Err(format!(
                                "Artwork request returned HTTP {}.",
                                response.status()
                            ));
                        }
                        if response
                            .content_length()
                            .is_some_and(|length| length > MAX_BYTES as u64)
                        {
                            return Err("Artwork image is too large.".to_owned());
                        }
                        let mut bytes = Vec::new();
                        let mut stream = response.bytes_stream();
                        while let Some(chunk) = stream.next().await {
                            let chunk = chunk
                                .map_err(|error| format!("Could not read artwork: {error}"))?;
                            if bytes.len() + chunk.len() > MAX_BYTES {
                                return Err("Artwork image is too large.".to_owned());
                            }
                            bytes.extend_from_slice(&chunk);
                        }
                        if bytes.is_empty() {
                            return Err("Artwork image was empty.".to_owned());
                        }
                        let _ = cache.put(&url, &bytes);
                        Ok(bytes)
                    }
                    .await;
                    (candidate_id, result)
                }
            }))
            .buffer_unordered(4)
            .collect()
            .await
        })
    }
}

pub struct PathResolver<'a>(&'a AppPaths);

impl PathResolver<'_> {
    pub fn app_config_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.config.clone())
    }

    pub fn app_data_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.data.clone())
    }

    pub fn app_cache_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.cache.clone())
    }
}

pub type AppHandle = Arc<AppContext>;

/// The old command boundary took managed state separately. The native app owns it in
/// `AppContext`; this shim keeps the service bodies unchanged while the boundary is removed.
pub trait Manager {
    fn state<T: 'static>(&self) -> State<'_, T>;
}

impl Manager for AppContext {
    fn state<T: 'static>(&self) -> State<'_, T> {
        if let Some(value) = (&self.discovery as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.artwork as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.catalog as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.offline_import as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        panic!(
            "managed state {} is not part of AppContext",
            std::any::type_name::<T>()
        );
    }
}

pub struct State<'a, T>(&'a T);

impl<T> State<'_, T> {
    pub fn inner(&self) -> &T {
        self.0
    }
}

impl<T> Deref for State<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<T> Clone for State<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for State<'_, T> {}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn context() -> (tempfile::TempDir, Arc<AppContext>) {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths {
            config: temp.path().join("config"),
            data: temp.path().join("data"),
            cache: temp.path().join("cache"),
        };
        (temp, Arc::new(AppContext::new(paths).expect("context")))
    }

    #[test]
    fn artwork_bytes_are_reused_from_the_local_cover_cache() {
        let runtime = tokio::runtime::Runtime::new().expect("mock runtime");
        let server = runtime.block_on(MockServer::start());
        runtime.block_on(
            Mock::given(method("GET"))
                .and(path("/cached.png"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![9, 8, 7]))
                .mount(&server),
        );

        let (_temp, context) = context();
        let request = vec![("cached".to_owned(), format!("{}/cached.png", server.uri()))];
        let first = context.fetch_artwork(request.clone());
        assert_eq!(first[0].1.as_ref().unwrap(), &[9, 8, 7]);
        let requests = runtime
            .block_on(server.received_requests())
            .expect("received requests")
            .len();
        assert_eq!(requests, 1);

        let second = context.fetch_artwork(request);
        assert_eq!(second[0].1.as_ref().unwrap(), &[9, 8, 7]);
        let requests = runtime
            .block_on(server.received_requests())
            .expect("received requests")
            .len();
        assert_eq!(requests, 1, "second load must use the local cover cache");
    }

    #[test]
    fn fetches_artwork_bytes_and_reports_http_errors() {
        let runtime = tokio::runtime::Runtime::new().expect("mock runtime");
        let server = runtime.block_on(MockServer::start());
        runtime.block_on(
            Mock::given(method("GET"))
                .and(path("/cover.png"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![1, 2, 3]))
                .mount(&server),
        );
        runtime.block_on(
            Mock::given(method("GET"))
                .and(path("/missing.png"))
                .respond_with(ResponseTemplate::new(404))
                .mount(&server),
        );

        let (_temp, context) = context();
        let results = context.fetch_artwork(vec![
            ("ok".to_owned(), format!("{}/cover.png", server.uri())),
            (
                "missing".to_owned(),
                format!("{}/missing.png", server.uri()),
            ),
        ]);
        let results: std::collections::HashMap<_, _> = results.into_iter().collect();
        assert_eq!(results["ok"].as_ref().unwrap(), &[1, 2, 3]);
        assert!(results["missing"].is_err());
    }
}
