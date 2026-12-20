//! Persisted artwork choices for candidates.
//!
//! Every read-modify-write of the selection document runs under
//! `ArtworkState::selections_lock`.

use crate::artwork::model::{CandidateArtwork, validate_candidate_artwork, validate_candidate_id};
use crate::services::context::{AppHandle, State};
use crate::services::discovery::DiscoveryState;
use crate::services::discovery::library::candidate_exists;
use crate::storage::artwork_selections::{
    load_candidate_artwork, remove_candidate_artwork, save_candidate_artwork as save_selections,
    upsert_candidate_artwork,
};

use super::ArtworkState;
use super::paths::artwork_path;

pub(super) fn persist_artwork(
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

pub(super) fn load_artwork(app: &AppHandle) -> Result<Vec<CandidateArtwork>, String> {
    let path = artwork_path(app)?;
    load_candidate_artwork(&path).map_err(|error| format!("{error}"))
}
