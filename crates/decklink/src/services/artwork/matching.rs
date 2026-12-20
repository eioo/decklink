//! Steam catalog and SteamGridDB match resolution.
//!
//! The match cache is process-local and bounded by age and entry count. It
//! stores candidate lists only; no credentials are cached here.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::artwork::model::{ArtworkCategory, ArtworkGame, ArtworkProvider, CandidateArtwork};
use crate::artwork::steam_store::SteamStoreMatch;
use crate::catalog::CatalogState;
use crate::catalog::ensure_loaded;
use crate::catalog::matcher::{SteamCandidate, strict_key};
use crate::services::context::AppHandle;

use super::ArtworkState;
use super::credentials::require_key;

const MATCH_CACHE_TTL: Duration = Duration::from_secs(300);
const MATCH_CACHE_LIMIT: usize = 128;
pub(super) type MatchCache = HashMap<String, (Instant, Vec<SteamCandidate>)>;

pub(super) enum ResolvedSteam {
    Match(SteamStoreMatch),
    NeedsMatch(Vec<SteamCandidate>),
}

pub(super) async fn review_steam_matches(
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

pub(super) async fn resolve_steam_match(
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

pub(super) async fn steamgriddb_official_artwork(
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
