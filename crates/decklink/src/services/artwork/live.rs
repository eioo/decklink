//! Apply saved artwork to the live Steam client.
//!
//! Steam Store image URLs go stale when an app's official assets change, so a
//! 404 triggers one metadata refresh and reapply. SteamGridDB URLs are not
//! refreshed from Steam metadata.

use std::path::PathBuf;

use crate::artwork::model::{
    ArtworkProvider, CandidateArtwork, validate_candidate_artwork, validate_candidate_id,
};
use crate::artwork::steam_store::{SteamStoreMatch, official_artwork};
use crate::services::context::{AppHandle, State};
use crate::steam::live::errors::LiveError;
use crate::steam::live::models::LiveArtworkResult;
use crate::steam::live::service as live_service;

use super::ArtworkState;
use super::paths::steam_pics_cache_path;
use super::selections::{load_artwork, persist_artwork};

/// Apply the artwork saved for one candidate to its live non-Steam shortcut.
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
    let home = crate::services::steam::live_home()?;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
