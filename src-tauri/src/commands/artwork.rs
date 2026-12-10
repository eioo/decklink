//! SteamGridDB credential, search and local artwork-selection commands.
//!
//! The key is persisted through the system keyring when available, with a
//! disclosed owner-only file fallback. It is cached in process memory, never
//! returned to the webview and never attached to image requests.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::artwork::client::SteamGridDbClient;
use crate::artwork::credentials::{CREDENTIALS_FILE_NAME, CredentialStorage, CredentialStore};
use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkGame, ArtworkPreferences, ArtworkProvider,
    CandidateArtwork, OfficialArtworkSource, validate_candidate_artwork, validate_candidate_id,
    validate_query,
};
use crate::artwork::steam_store::{
    OfficialArtworkClient, SteamStoreClient, SteamStoreMatch, official_artwork,
};
use crate::catalog::CatalogState;
use crate::catalog::ensure_loaded;
use crate::catalog::matcher::{SteamCandidate, strict_key};
use crate::discovery::manual::validate_title;
use crate::steam::live::errors::LiveError;
use crate::steam::live::models::LiveArtworkResult;
use crate::steam::live::service as live_service;
use crate::storage::artwork_preferences::{
    ARTWORK_PREFERENCES_FILE_NAME, load_artwork_preferences, save_artwork_preferences,
};
use crate::storage::artwork_selections::{
    ARTWORK_SELECTIONS_FILE_NAME, load_candidate_artwork, remove_candidate_artwork,
    save_candidate_artwork as save_selections, upsert_candidate_artwork,
};
use crate::storage::steam_pics::STEAM_PICS_CACHE_FILE_NAME;

use super::catalog::confirmed_match;
use super::discovery::DiscoveryState;
use super::discovery::library::candidate_exists;

const KEY_MIN_LENGTH: usize = 16;
const KEY_MAX_LENGTH: usize = 256;
const MATCH_CACHE_TTL: Duration = Duration::from_secs(300);
const MATCH_CACHE_LIMIT: usize = 128;
type MatchCache = HashMap<String, (Instant, Vec<SteamCandidate>)>;

/// One snapshot of the in-process credential cache.
///
/// `key`, `storage` and `loaded` describe one state of the world and must
/// always be written together under the `ArtworkState::credentials` lock:
///
/// - `loaded == false` means the lazy load has not run yet.
/// - When `key` is `None`, `storage` is `CredentialStorage::Session`.
/// - When `key` is `Some`, `storage` says where that key is persisted.
#[derive(Default)]
struct CredentialCache {
    key: Option<String>,
    storage: CredentialStorage,
    loaded: bool,
}

#[derive(Default)]
pub struct ArtworkState {
    credentials: RwLock<CredentialCache>,
    /// Serialises the one-time lazy load with key writers. Kept separate from
    /// `credentials` so no file or keyring I/O happens while holding the cache
    /// lock.
    credentials_init: Mutex<()>,
    selections_lock: Mutex<()>,
    /// Long-lived HTTP clients so commands reuse one connection pool instead of
    /// rebuilding a client per call. Construction is lazy because it can fail.
    grid_client: OnceLock<SteamGridDbClient>,
    store_client: OnceLock<SteamStoreClient>,
    official_client: Mutex<Option<(PathBuf, Arc<OfficialArtworkClient>)>>,
    match_cache: Mutex<MatchCache>,
}

impl ArtworkState {
    fn grid_client(&self) -> Result<&SteamGridDbClient, String> {
        if let Some(client) = self.grid_client.get() {
            return Ok(client);
        }
        let client = SteamGridDbClient::production().map_err(|error| error.to_string())?;
        Ok(self.grid_client.get_or_init(|| client))
    }

    fn store_client(&self) -> Result<&SteamStoreClient, String> {
        if let Some(client) = self.store_client.get() {
            return Ok(client);
        }
        let client = SteamStoreClient::production().map_err(|error| error.to_string())?;
        Ok(self.store_client.get_or_init(|| client))
    }

    fn official_client(&self, cache_path: PathBuf) -> Result<Arc<OfficialArtworkClient>, String> {
        let mut cached = self
            .official_client
            .lock()
            .map_err(|_| "The artwork client lock is unavailable.".to_owned())?;
        if let Some((path, client)) = cached.as_ref()
            && path == &cache_path
        {
            return Ok(Arc::clone(client));
        }
        let client = Arc::new(
            OfficialArtworkClient::production(cache_path.clone())
                .map_err(|error| error.to_string())?,
        );
        *cached = Some((cache_path, Arc::clone(&client)));
        Ok(client)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkKeyStatus {
    pub configured: bool,
    /// Where a persistent key was found, or `session` when none is persisted.
    pub storage: &'static str,
}

impl ArtworkKeyStatus {
    fn new(configured: bool, storage: CredentialStorage) -> Self {
        Self {
            configured,
            storage: storage.as_str(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OfficialArtworkOutcome {
    Applied {
        artworks: Vec<CandidateArtwork>,
    },
    NeedsMatch {
        candidates: Vec<SteamCandidate>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
}

#[tauri::command]
pub fn get_artwork_preferences(app: AppHandle) -> Result<ArtworkPreferences, String> {
    load_artwork_preferences(&preferences_path(&app)?)
}

#[tauri::command]
pub fn set_official_artwork_source(
    app: AppHandle,
    source: OfficialArtworkSource,
) -> Result<ArtworkPreferences, String> {
    let preferences = ArtworkPreferences {
        official_source: source,
    };
    save_artwork_preferences(&preferences_path(&app)?, preferences)?;
    Ok(preferences)
}

#[tauri::command]
pub fn get_artwork_key_status(
    app: AppHandle,
    state: State<'_, ArtworkState>,
) -> Result<ArtworkKeyStatus, String> {
    ensure_credentials_loaded(&app, state.inner())?;
    status(state.inner())
}

#[tauri::command]
pub fn set_artwork_key(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    key: String,
) -> Result<ArtworkKeyStatus, String> {
    let key = validate_key(&key)?;
    let _guard = state
        .credentials_init
        .lock()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    let store = CredentialStore::new(credentials_path(&app)?);
    let storage = store.save(&key)?;

    let mut cache = state
        .credentials
        .write()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    cache.key = Some(key);
    cache.storage = storage;
    cache.loaded = true;
    Ok(ArtworkKeyStatus::new(true, storage))
}

#[tauri::command]
pub fn clear_artwork_key(
    app: AppHandle,
    state: State<'_, ArtworkState>,
) -> Result<ArtworkKeyStatus, String> {
    let _guard = state
        .credentials_init
        .lock()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    let storage = state
        .credentials
        .read()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?
        .storage;
    let store = CredentialStore::new(credentials_path(&app)?);
    store.clear(storage)?;

    let mut cache = state
        .credentials
        .write()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    cache.key = None;
    cache.storage = CredentialStorage::Session;
    cache.loaded = true;
    Ok(ArtworkKeyStatus::new(false, CredentialStorage::Session))
}

#[tauri::command]
pub async fn test_artwork_key(
    app: AppHandle,
    state: State<'_, ArtworkState>,
) -> Result<(), String> {
    let key = require_key(&app, state.inner())?;
    let client = state.inner().grid_client()?;
    client
        .search_games(&key, "Aster")
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn search_artwork_games(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    query: String,
) -> Result<Vec<ArtworkGame>, String> {
    let query = validate_query(&query)?;
    let key = require_key(&app, state.inner())?;
    let client = state.inner().grid_client()?;
    client
        .search_games(&key, query)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn list_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    game_id: u64,
    category: ArtworkCategory,
) -> Result<Vec<ArtworkAsset>, String> {
    let key = require_key(&app, state.inner())?;
    let client = state.inner().grid_client()?;
    client
        .list_artwork(&key, game_id, category)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Tauri injects four arguments; keep the existing flat IPC payload"
)]
pub async fn apply_official_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    discovery: State<'_, DiscoveryState>,
    catalog: State<'_, CatalogState>,
    candidate_id: String,
    title: String,
    review_match: Option<bool>,
    use_steam: Option<bool>,
) -> Result<OfficialArtworkOutcome, String> {
    validate_candidate_id(&candidate_id)?;
    let query = validate_title(&title)?;

    if !candidate_exists(&app, discovery.inner(), &candidate_id)? {
        return Err("The candidate is no longer in the library.".to_owned());
    }

    // Explicit recovery from the Steam chooser is independent of the batch preference.
    let source = if use_steam == Some(true) {
        OfficialArtworkSource::Steam
    } else {
        load_artwork_preferences(&preferences_path(&app)?)?.official_source
    };
    match source {
        OfficialArtworkSource::Steam => {
            if review_match == Some(true) {
                return Ok(
                    match review_steam_matches(&app, state.inner(), catalog.inner(), &query).await {
                        Ok(candidates) => OfficialArtworkOutcome::NeedsMatch {
                            candidates,
                            error: None,
                        },
                        Err(error) => OfficialArtworkOutcome::NeedsMatch {
                            candidates: Vec::new(),
                            error: Some(error),
                        },
                    },
                );
            }
            let matched = match confirmed_match(&app, &candidate_id) {
                Some(app_id) => SteamStoreMatch {
                    app_id: u64::from(app_id),
                    name: query.clone(),
                },
                None => {
                    match resolve_steam_match(&app, state.inner(), catalog.inner(), &query).await? {
                        ResolvedSteam::Match(value) => value,
                        ResolvedSteam::NeedsMatch(candidates) => {
                            return Ok(OfficialArtworkOutcome::NeedsMatch {
                                candidates,
                                error: None,
                            });
                        }
                    }
                }
            };

            let client = state
                .inner()
                .official_client(steam_pics_cache_path(&app)?)?;
            let assets = client
                .fetch_artwork_assets(matched.app_id)
                .await
                .map_err(|error| error.to_string())?;
            let artwork = official_artwork(&candidate_id, &matched, &assets);
            validate_candidate_artwork(&artwork)?;
            let artworks = persist_artwork(&app, state.inner(), artwork)?;
            Ok(OfficialArtworkOutcome::Applied { artworks })
        }
        OfficialArtworkSource::SteamGridDb => {
            let artwork =
                steamgriddb_official_artwork(&app, state.inner(), &candidate_id, &query).await?;
            let artworks = persist_artwork(&app, state.inner(), artwork)?;
            Ok(OfficialArtworkOutcome::Applied { artworks })
        }
    }
}

enum ResolvedSteam {
    Match(SteamStoreMatch),
    NeedsMatch(Vec<SteamCandidate>),
}

async fn review_steam_matches(
    app: &AppHandle,
    state: &ArtworkState,
    catalog: &CatalogState,
    query: &str,
) -> Result<Vec<SteamCandidate>, String> {
    // Keep case: the catalog distinguishes an exact title from a normalized match.
    if let Ok(cache) = state.match_cache.lock()
        && let Some((cached_at, candidates)) = cache.get(query)
        && cached_at.elapsed() < MATCH_CACHE_TTL
    {
        return Ok(candidates.clone());
    }

    let candidates = match resolve_steam_match(app, state, catalog, query).await? {
        ResolvedSteam::Match(value) => vec![SteamCandidate {
            app_id: u32::try_from(value.app_id).map_err(|_| "Invalid Steam App ID.")?,
            name: value.name,
            score: 1.0,
            reason: "Suggested match".to_owned(),
        }],
        ResolvedSteam::NeedsMatch(candidates) => candidates,
    };
    if let Ok(mut cache) = state.match_cache.lock() {
        cache.retain(|_, (added_at, _)| added_at.elapsed() < MATCH_CACHE_TTL);
        if cache.len() >= MATCH_CACHE_LIMIT
            && let Some(oldest) = cache
                .iter()
                .min_by_key(|(_, (added_at, _))| *added_at)
                .map(|(key, _)| key.clone())
        {
            cache.remove(&oldest);
        }
        cache.insert(query.to_owned(), (Instant::now(), candidates.clone()));
    }
    Ok(candidates)
}

async fn resolve_steam_match(
    app: &AppHandle,
    state: &ArtworkState,
    catalog: &CatalogState,
    query: &str,
) -> Result<ResolvedSteam, String> {
    let _ = ensure_loaded(app, catalog);
    if let Some(index) = catalog.index() {
        match index.resolve(query) {
            crate::catalog::matcher::SteamResolution::Matched { candidate, .. } => {
                return Ok(ResolvedSteam::Match(SteamStoreMatch {
                    app_id: u64::from(candidate.app_id),
                    name: candidate.name,
                }));
            }
            crate::catalog::matcher::SteamResolution::Ambiguous { candidates } => {
                return Ok(ResolvedSteam::NeedsMatch(candidates));
            }
            crate::catalog::matcher::SteamResolution::NotFound { candidates } => {
                match find_store_match(state, query).await {
                    Ok(value) => return Ok(ResolvedSteam::Match(value)),
                    Err(error) => {
                        if !candidates.is_empty() {
                            return Ok(ResolvedSteam::NeedsMatch(candidates));
                        }
                        return Err(error);
                    }
                }
            }
            crate::catalog::matcher::SteamResolution::CatalogUnavailable => {}
        }
    }
    find_store_match(state, query)
        .await
        .map(ResolvedSteam::Match)
}

async fn find_store_match(state: &ArtworkState, query: &str) -> Result<SteamStoreMatch, String> {
    let client = state.store_client()?;
    client
        .find_exact_match(query)
        .await
        .map_err(|error| error.to_string())
}

async fn steamgriddb_official_artwork(
    app: &AppHandle,
    state: &ArtworkState,
    candidate_id: &str,
    query: &str,
) -> Result<CandidateArtwork, String> {
    let key = require_key(app, state)?;
    let client = state.grid_client()?;
    let games = client
        .search_games(&key, query)
        .await
        .map_err(|error| error.to_string())?;
    let normalized = strict_key(query);
    let mut matches: Vec<ArtworkGame> = games
        .into_iter()
        .filter(|game| strict_key(&game.name) == normalized)
        .collect();
    matches.sort_by_key(|game| game.id);

    let game = match matches.len() {
        1 => matches.remove(0),
        0 => {
            return Err(
                "SteamGridDB has no exact match for this title. Use Choose artwork to search manually."
                    .to_owned(),
            );
        }
        _ => {
            return Err(
                "SteamGridDB returned multiple exact matches. Use Choose artwork to confirm one."
                    .to_owned(),
            );
        }
    };

    let mut choices = Vec::new();
    for category in ArtworkCategory::ALL {
        let assets = client
            .list_artwork(&key, game.id, category)
            .await
            .map_err(|error| error.to_string())?;
        if let Some(asset) = assets
            .into_iter()
            .find(|asset| asset.style.eq_ignore_ascii_case("official"))
        {
            choices.push(crate::artwork::model::ArtworkChoice { category, asset });
        }
    }

    if choices.is_empty() {
        return Err(
            "SteamGridDB has no official-style artwork for this title. Switch to Steam Store in Settings or use Choose artwork."
                .to_owned(),
        );
    }

    Ok(CandidateArtwork {
        candidate_id: candidate_id.to_owned(),
        provider: ArtworkProvider::SteamGridDb,
        game,
        choices,
    })
}

fn persist_artwork(
    app: &AppHandle,
    state: &ArtworkState,
    artwork: CandidateArtwork,
) -> Result<Vec<CandidateArtwork>, String> {
    let _guard = state
        .selections_lock
        .lock()
        .map_err(|_| "The artwork selection lock is unavailable.".to_owned())?;
    let path = artwork_path(app)?;
    let mut values = load_candidate_artwork(&path).map_err(|error| format!("{error}"))?;
    upsert_candidate_artwork(&mut values, artwork);
    save_selections(&path, &values).map_err(|error| format!("{error}"))?;
    Ok(values)
}

#[tauri::command]
pub fn list_candidate_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
) -> Result<Vec<CandidateArtwork>, String> {
    let _guard = state
        .selections_lock
        .lock()
        .map_err(|_| "The artwork selection lock is unavailable.".to_owned())?;
    load_artwork(&app)
}

#[tauri::command]
pub fn save_candidate_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    discovery: State<'_, DiscoveryState>,
    artwork: CandidateArtwork,
) -> Result<Vec<CandidateArtwork>, String> {
    let _guard = state
        .selections_lock
        .lock()
        .map_err(|_| "The artwork selection lock is unavailable.".to_owned())?;
    validate_candidate_artwork(&artwork)?;

    if !candidate_exists(&app, discovery.inner(), &artwork.candidate_id)? {
        return Err("The candidate is no longer in the library.".to_owned());
    }

    let path = artwork_path(&app)?;
    let mut values = load_candidate_artwork(&path).map_err(|error| format!("{error}"))?;
    upsert_candidate_artwork(&mut values, artwork);
    save_selections(&path, &values).map_err(|error| format!("{error}"))?;
    Ok(values)
}

#[tauri::command]
pub fn clear_candidate_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    candidate_id: String,
) -> Result<Vec<CandidateArtwork>, String> {
    let _guard = state
        .selections_lock
        .lock()
        .map_err(|_| "The artwork selection lock is unavailable.".to_owned())?;
    validate_candidate_id(&candidate_id)?;

    let path = artwork_path(&app)?;
    let mut values = load_candidate_artwork(&path).map_err(|error| format!("{error}"))?;
    if remove_candidate_artwork(&mut values, &candidate_id) {
        save_selections(&path, &values).map_err(|error| format!("{error}"))?;
    }
    Ok(values)
}

/// Apply the artwork saved for one candidate to its live non-Steam shortcut.
#[tauri::command]
pub async fn apply_live_artwork(
    app: AppHandle,
    state: State<'_, ArtworkState>,
    candidate_id: String,
    app_id: u32,
    confirm: bool,
) -> Result<LiveArtworkResult, LiveError> {
    if !confirm {
        return Err(LiveError::confirmation_required());
    }
    validate_candidate_id(&candidate_id).map_err(LiveError::invalid_request)?;

    let artwork = {
        let _guard = state.selections_lock.lock().map_err(|_| {
            LiveError::new(
                "steam_artwork_selection_unavailable",
                "The artwork selection lock is unavailable.",
                true,
            )
        })?;
        load_artwork(&app)
            .map_err(|message| {
                LiveError::new("steam_artwork_selection_unavailable", message, true)
            })?
            .into_iter()
            .find(|value| value.candidate_id == candidate_id)
    }
    .ok_or_else(|| {
        LiveError::new(
            "steam_artwork_missing",
            "No artwork is selected for this game.",
            false,
        )
    })?;

    let icon_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| {
            LiveError::new(
                "steam_artwork_icon_unavailable",
                format!("Could not resolve the app data directory: {error}"),
                true,
            )
        })?
        .join("shortcut-icons");
    let image_cache_dir = steam_artwork_image_cache_path(&app)?;
    let home = super::steam::live_home()?;

    let mut result = live_service::apply_artwork(
        &home,
        app_id,
        &artwork,
        &icon_dir,
        &image_cache_dir,
        confirm,
    )
    .await?;

    if should_refresh_stale_artwork(&result, artwork.provider) {
        match refresh_official_artwork(&app, state.inner(), &artwork).await {
            Ok(refreshed) => {
                let mut retry = live_service::apply_artwork(
                    &home,
                    app_id,
                    &refreshed,
                    &icon_dir,
                    &image_cache_dir,
                    confirm,
                )
                .await?;
                retry.warnings.insert(
                    0,
                    "Refreshed stale Steam artwork metadata and reapplied the artwork.".to_owned(),
                );
                return Ok(retry);
            }
            Err(error) => result.warnings.push(format!(
                "Steam artwork metadata could not be refreshed: {}",
                error.message
            )),
        }
    }

    Ok(result)
}

/// Steam Store image URLs go stale when the app's official assets change, so
/// a 404 triggers one metadata refresh and reapply. SteamGridDB URLs are not
/// refreshed from Steam metadata.
fn should_refresh_stale_artwork(result: &LiveArtworkResult, provider: ArtworkProvider) -> bool {
    result.stale_metadata && provider == ArtworkProvider::SteamStore
}

async fn refresh_official_artwork(
    app: &AppHandle,
    state: &ArtworkState,
    artwork: &CandidateArtwork,
) -> Result<CandidateArtwork, LiveError> {
    let app_id = u32::try_from(artwork.game.id)
        .map_err(|_| LiveError::invalid_request("Invalid App ID."))?;
    let client = state
        .official_client(steam_pics_cache_path(app).map_err(LiveError::invalid_request)?)
        .map_err(|error| LiveError::new("steam_artwork_metadata_unavailable", error, true))?;
    let _ = client.invalidate(u64::from(app_id));
    let assets = client
        .fetch_artwork_assets(u64::from(app_id))
        .await
        .map_err(|error| {
            LiveError::new(
                "steam_artwork_metadata_unavailable",
                error.to_string(),
                true,
            )
        })?;
    let refreshed = official_artwork(
        &artwork.candidate_id,
        &SteamStoreMatch {
            app_id: u64::from(app_id),
            name: artwork.game.name.clone(),
        },
        &assets,
    );
    validate_candidate_artwork(&refreshed).map_err(LiveError::invalid_request)?;
    persist_artwork(app, state, refreshed.clone()).map_err(LiveError::invalid_request)?;
    Ok(refreshed)
}

fn require_key(app: &AppHandle, state: &ArtworkState) -> Result<String, String> {
    ensure_credentials_loaded(app, state)?;
    state
        .credentials
        .read()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?
        .key
        .clone()
        .ok_or_else(|| "Add a SteamGridDB API key in Settings first.".to_owned())
}

fn ensure_credentials_loaded(app: &AppHandle, state: &ArtworkState) -> Result<(), String> {
    if state
        .credentials
        .read()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?
        .loaded
    {
        return Ok(());
    }

    let _guard = state
        .credentials_init
        .lock()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    if state
        .credentials
        .read()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?
        .loaded
    {
        return Ok(());
    }

    let store = CredentialStore::new(credentials_path(app)?);
    let loaded = store
        .load()
        .map_err(|error| format!("Could not load the saved SteamGridDB key: {error}"))?;

    let (key, storage) = match loaded {
        Some((value, source)) => {
            let value = validate_key(&value).map_err(|_| {
                "The saved SteamGridDB key is invalid. Replace or clear it in Settings.".to_owned()
            })?;
            (Some(value), source)
        }
        None => (None, CredentialStorage::Session),
    };

    let mut cache = state
        .credentials
        .write()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    cache.key = key;
    cache.storage = storage;
    cache.loaded = true;
    Ok(())
}

fn status(state: &ArtworkState) -> Result<ArtworkKeyStatus, String> {
    let cache = state
        .credentials
        .read()
        .map_err(|_| "The artwork credential lock is unavailable.".to_owned())?;
    let configured = cache.key.is_some();
    let storage = if configured {
        cache.storage
    } else {
        CredentialStorage::Session
    };
    Ok(ArtworkKeyStatus::new(configured, storage))
}

fn validate_key(value: &str) -> Result<String, String> {
    let key = value.trim();
    if !(KEY_MIN_LENGTH..=KEY_MAX_LENGTH).contains(&key.len()) {
        return Err(format!(
            "Enter the API key from your SteamGridDB profile ({KEY_MIN_LENGTH}-{KEY_MAX_LENGTH} characters)."
        ));
    }
    if !key.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err("The API key contains unsupported characters.".to_owned());
    }
    Ok(key.to_owned())
}

fn preferences_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(ARTWORK_PREFERENCES_FILE_NAME))
}

fn artwork_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(ARTWORK_SELECTIONS_FILE_NAME))
}

fn credentials_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(CREDENTIALS_FILE_NAME))
}

fn steam_pics_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_cache_dir()
        .map_err(|error| format!("Could not resolve the app cache directory: {error}"))?;
    Ok(directory.join(STEAM_PICS_CACHE_FILE_NAME))
}

pub(crate) fn load_saved_artwork(
    app: &AppHandle,
    state: &ArtworkState,
) -> Result<Vec<CandidateArtwork>, String> {
    let _guard = state
        .selections_lock
        .lock()
        .map_err(|_| "The artwork selection lock is unavailable.".to_owned())?;
    load_artwork(app)
}

pub(crate) fn artwork_image_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    steam_artwork_image_cache_path(app).map_err(|error| error.message)
}

fn steam_artwork_image_cache_path(app: &AppHandle) -> Result<PathBuf, LiveError> {
    app.path()
        .app_cache_dir()
        .map(|directory| directory.join("steam-artwork-images"))
        .map_err(|error| {
            LiveError::new(
                "steam_artwork_cache_unavailable",
                format!("Could not resolve the app cache directory: {error}"),
                true,
            )
        })
}

fn load_artwork(app: &AppHandle) -> Result<Vec<CandidateArtwork>, String> {
    let path = artwork_path(app)?;
    load_candidate_artwork(&path).map_err(|error| format!("{error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_graphic_keys_within_bounds_and_trims_whitespace() {
        let key = "  0123456789abcdef0123456789abcdef  ";
        assert_eq!(
            validate_key(key).expect("valid key"),
            "0123456789abcdef0123456789abcdef"
        );
    }

    #[test]
    fn rejects_short_or_control_character_keys() {
        assert!(validate_key("short").is_err());
        assert!(validate_key("0123456789abcdef\n0123456789abcdef").is_err());
        assert!(validate_key(&"a".repeat(KEY_MAX_LENGTH + 1)).is_err());
    }

    #[test]
    fn refreshes_only_stale_steam_store_artwork() {
        let mut result = LiveArtworkResult {
            app_id: 7,
            applied: Vec::new(),
            failed: Vec::new(),
            verified: false,
            stale_metadata: true,
            warnings: Vec::new(),
        };
        assert!(should_refresh_stale_artwork(
            &result,
            ArtworkProvider::SteamStore
        ));
        assert!(!should_refresh_stale_artwork(
            &result,
            ArtworkProvider::SteamGridDb
        ));

        result.stale_metadata = false;
        assert!(!should_refresh_stale_artwork(
            &result,
            ArtworkProvider::SteamStore
        ));
    }

    #[test]
    fn reuses_one_client_per_service_and_cache_path() {
        let state = ArtworkState::default();
        assert!(std::ptr::eq(
            state.grid_client().expect("grid client"),
            state.grid_client().expect("grid client")
        ));
        assert!(std::ptr::eq(
            state.store_client().expect("store client"),
            state.store_client().expect("store client")
        ));

        let directory = tempfile::TempDir::new().expect("temp directory");
        let path = directory.path().join("steam-pics.bin");
        let first = state.official_client(path.clone()).expect("official");
        let second = state.official_client(path).expect("official");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn credential_cache_publishes_key_and_storage_together() {
        use std::sync::Arc;

        let state = Arc::new(ArtworkState::default());
        {
            let mut cache = state.credentials.write().expect("write lock");
            cache.key = Some("a".repeat(KEY_MIN_LENGTH));
            cache.storage = CredentialStorage::Keyring;
            cache.loaded = true;
        }

        let writer = {
            let state = Arc::clone(&state);
            std::thread::spawn(move || {
                for index in 0..5_000 {
                    let (key, storage) = if index % 2 == 0 {
                        ("a".repeat(KEY_MIN_LENGTH), CredentialStorage::Keyring)
                    } else {
                        ("b".repeat(KEY_MIN_LENGTH), CredentialStorage::File)
                    };
                    let mut cache = state.credentials.write().expect("write lock");
                    cache.key = Some(key);
                    cache.storage = storage;
                }
            })
        };

        for _ in 0..5_000 {
            let cache = state.credentials.read().expect("read lock");
            assert!(cache.loaded);
            let key = cache.key.as_deref().expect("configured");
            let expected = if key.starts_with('a') {
                CredentialStorage::Keyring
            } else {
                CredentialStorage::File
            };
            assert_eq!(cache.storage, expected);
        }

        writer.join().expect("writer");
    }

    #[test]
    fn status_reports_storage_from_the_same_snapshot_as_configured() {
        let state = ArtworkState::default();
        {
            let mut cache = state.credentials.write().expect("write lock");
            cache.key = Some("a".repeat(KEY_MIN_LENGTH));
            cache.storage = CredentialStorage::File;
            cache.loaded = true;
        }

        let status = status(&state).expect("status");
        assert!(status.configured);
        assert_eq!(status.storage, "file");
    }
}
