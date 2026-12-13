//! SteamGridDB credential, search and local artwork-selection commands.
//!
//! The command surface is split by responsibility: credentials, clients,
//! matching, selections, live Steam writes and local paths. The key is
//! persisted through the system keyring when available, with a disclosed
//! owner-only file fallback. It is cached in process memory, never returned to
//! the webview and never attached to image requests.

mod clients;
mod credentials;
mod live;
mod matching;
mod paths;
mod selections;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use crate::artwork::client::SteamGridDbClient;
use crate::artwork::credentials::CredentialStorage;
use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkGame, ArtworkPreferences, CandidateArtwork,
    OfficialArtworkSource, validate_candidate_artwork, validate_candidate_id, validate_query,
};
use crate::artwork::steam_store::{
    OfficialArtworkClient, SteamStoreClient, SteamStoreMatch, official_artwork,
};
use crate::catalog::CatalogState;
use crate::catalog::matcher::SteamCandidate;
use crate::discovery::manual::validate_title;
use crate::services::catalog::confirmed_match;
use crate::services::context::{AppHandle, State};
use crate::services::discovery::DiscoveryState;
use crate::services::discovery::library::candidate_exists;
use crate::storage::artwork_preferences::{load_artwork_preferences, save_artwork_preferences};
use serde::Serialize;

use self::credentials::{CredentialCache, require_key};
use self::matching::{
    MatchCache, ResolvedSteam, resolve_steam_match, review_steam_matches,
    steamgriddb_official_artwork,
};
use self::paths::{preferences_path, steam_pics_cache_path};
use self::selections::persist_artwork;

pub use self::credentials::{
    clear_artwork_key, get_artwork_key_status, set_artwork_key, test_artwork_key,
};
pub use self::live::apply_live_artwork;
pub(crate) use self::live::artwork_image_cache_path;
pub(crate) use self::selections::load_saved_artwork;
pub use self::selections::{
    clear_candidate_artwork, list_candidate_artwork, save_candidate_artwork,
};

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

pub fn get_artwork_preferences(app: AppHandle) -> Result<ArtworkPreferences, String> {
    load_artwork_preferences(&preferences_path(&app)?)
}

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
