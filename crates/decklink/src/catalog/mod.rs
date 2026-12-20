//! Verified Steam catalog, local cache and title resolution.
//!
//! The catalog is published by `.github/workflows/publish-catalog.yml` to
//! GitHub Pages. The app reads only the manifest and snapshot from that fixed
//! origin; the UI receives only resolved match metadata, never the full catalog.

pub mod cache;
pub mod download;
pub mod format;
pub mod matcher;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::services::context::AppHandle;
use serde::Serialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use download::{CatalogClient, CatalogError};
use matcher::{CatalogIndex, SteamResolution};

const REFRESH_INTERVAL_SECONDS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum CatalogPhase {
    #[default]
    Idle,
    Loading,
    Checking,
    Downloading,
    Preparing,
    Ready,
    Error,
}

impl CatalogPhase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Checking => "checking",
            Self::Downloading => "downloading",
            Self::Preparing => "preparing",
            Self::Ready => "ready",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogStatus {
    pub ready: bool,
    pub count: usize,
    pub hash: Option<String>,
    pub checked_at: Option<String>,
    pub refreshing: bool,
    pub phase: &'static str,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub last_error: Option<String>,
}

#[derive(Default)]
pub struct CatalogState {
    index: RwLock<Option<Arc<CatalogIndex>>>,
    hash: RwLock<Option<String>>,
    checked_at: RwLock<Option<String>>,
    last_check_epoch: AtomicU64,
    loaded: AtomicBool,
    refreshing: AtomicBool,
    phase: RwLock<CatalogPhase>,
    downloaded_bytes: AtomicU64,
    total_bytes: AtomicU64,
    last_error: RwLock<Option<String>>,
    load_lock: Mutex<()>,
}

impl CatalogState {
    pub fn status(&self) -> CatalogStatus {
        let index = self.index.read().ok().and_then(|value| value.clone());
        let phase = self
            .phase
            .read()
            .map(|value| *value)
            .unwrap_or(CatalogPhase::Idle);
        CatalogStatus {
            ready: index.is_some(),
            count: index.as_ref().map_or(0, |value| value.len()),
            hash: self.hash.read().ok().and_then(|value| value.clone()),
            checked_at: self.checked_at.read().ok().and_then(|value| value.clone()),
            refreshing: self.refreshing.load(Ordering::Acquire),
            phase: phase.as_str(),
            downloaded_bytes: self.downloaded_bytes.load(Ordering::Acquire),
            total_bytes: match self.total_bytes.load(Ordering::Acquire) {
                0 => None,
                value => Some(value),
            },
            last_error: self.last_error.read().ok().and_then(|value| value.clone()),
        }
    }

    pub fn index(&self) -> Option<Arc<CatalogIndex>> {
        self.index.read().ok().and_then(|value| value.clone())
    }

    pub fn is_fresh(&self) -> bool {
        let last = self.last_check_epoch.load(Ordering::Acquire);
        if last == 0 {
            return false;
        }
        let now = unix_now();
        now >= last && now.saturating_sub(last) < REFRESH_INTERVAL_SECONDS
    }

    fn set_phase(&self, phase: CatalogPhase) {
        if let Ok(mut value) = self.phase.write() {
            *value = phase;
        }
    }

    fn set_error(&self, error: Option<String>) {
        if let Ok(mut value) = self.last_error.write() {
            *value = error;
        }
    }

    fn set_progress(&self, downloaded: u64, total: Option<u64>) {
        self.downloaded_bytes.store(downloaded, Ordering::Release);
        self.total_bytes
            .store(total.unwrap_or(0), Ordering::Release);
    }

    fn install(&self, manifest: download::Manifest, index: CatalogIndex) {
        let index = Arc::new(index);
        if let Ok(mut value) = self.index.write() {
            *value = Some(index);
        }
        if let Ok(mut value) = self.hash.write() {
            *value = Some(manifest.delta_sha256.clone());
        }
        let now = unix_now();
        self.last_check_epoch.store(now, Ordering::Release);
        if let Ok(mut value) = self.checked_at.write() {
            *value = Some(now_iso());
        }
        self.downloaded_bytes
            .store(manifest.compressed_bytes, Ordering::Release);
        self.total_bytes
            .store(manifest.compressed_bytes, Ordering::Release);
        self.loaded.store(true, Ordering::Release);
        self.set_phase(CatalogPhase::Ready);
        self.set_error(None);
    }
}

pub fn cache_root(app: &AppHandle) -> Result<PathBuf, CatalogError> {
    let directory = app
        .path()
        .app_cache_dir()
        .map_err(|error| CatalogError::Io(error.to_string()))?;
    Ok(directory.join("steam-catalog"))
}

pub fn ensure_loaded(app: &AppHandle, state: &CatalogState) -> Result<(), String> {
    if state.loaded.load(Ordering::Acquire) {
        return Ok(());
    }
    let _guard = state
        .load_lock
        .lock()
        .map_err(|_| "The catalog cache lock is unavailable.".to_owned())?;
    if state.loaded.load(Ordering::Acquire) {
        return Ok(());
    }

    state.set_error(None);
    state.set_phase(CatalogPhase::Loading);
    let root = cache_root(app).map_err(|error| error.to_string())?;
    match cache::load_current(&root) {
        Ok(Some(cached)) => {
            state.install(cached.manifest, cached.index);
            state
                .last_check_epoch
                .store(cached.checked_at, Ordering::Release);
            Ok(())
        }
        Ok(None) => {
            state.loaded.store(true, Ordering::Release);
            state.set_phase(CatalogPhase::Idle);
            Ok(())
        }
        Err(error) => {
            state.set_error(Some(error.to_string()));
            state.set_phase(CatalogPhase::Error);
            state.loaded.store(true, Ordering::Release);
            Err(error.to_string())
        }
    }
}

pub async fn refresh(app: AppHandle, state: &CatalogState, force: bool) -> CatalogStatus {
    if state.refreshing.swap(true, Ordering::AcqRel) {
        return state.status();
    }

    if !force {
        let _ = ensure_loaded(&app, state);
        if state.index().is_some() && state.is_fresh() {
            state.set_phase(CatalogPhase::Ready);
            state.refreshing.store(false, Ordering::Release);
            return state.status();
        }
    }

    state.set_error(None);
    state.set_progress(0, None);
    state.set_phase(CatalogPhase::Checking);

    let result = refresh_inner(&app, state).await;
    match result {
        Ok(()) => {
            state.set_phase(CatalogPhase::Ready);
            state.set_error(None);
        }
        Err(error) => {
            state.set_phase(CatalogPhase::Error);
            state.set_error(Some(error));
        }
    }
    state.refreshing.store(false, Ordering::Release);
    state.status()
}

async fn refresh_inner(app: &AppHandle, state: &CatalogState) -> Result<(), String> {
    let client = CatalogClient::production().map_err(|error| error.to_string())?;
    state.set_phase(CatalogPhase::Checking);
    let (manifest, manifest_bytes) = client
        .fetch_manifest()
        .await
        .map_err(|error| error.to_string())?;

    if let Some(current_hash) = state.hash.read().ok().and_then(|value| value.clone())
        && current_hash == manifest.delta_sha256
    {
        let now = unix_now();
        state.last_check_epoch.store(now, Ordering::Release);
        if let Ok(mut value) = state.checked_at.write() {
            *value = Some(now_iso());
        }
        return Ok(());
    }

    state.set_phase(CatalogPhase::Downloading);
    let compressed = client
        .fetch_snapshot(&manifest, |downloaded, total| {
            state.set_progress(downloaded, total);
        })
        .await
        .map_err(|error| error.to_string())?;

    state.set_phase(CatalogPhase::Preparing);
    let root = cache_root(app).map_err(|error| error.to_string())?;
    let checked_at = unix_now();
    let verified_manifest = manifest.clone();
    let index = tokio::task::spawn_blocking(move || {
        let games = download::verify_snapshot(&verified_manifest, &compressed)?;
        let index = CatalogIndex::new(games);
        cache::store(
            &root,
            &manifest_bytes,
            &verified_manifest,
            &compressed,
            &index,
            checked_at,
        )?;
        Ok::<_, CatalogError>(index)
    })
    .await
    .map_err(|error| format!("The catalog preparation task failed: {error}"))?
    .map_err(|error| error.to_string())?;

    state.install(manifest, index);
    Ok(())
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

pub fn now_iso() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "unknown".to_owned())
}

pub fn resolution_for(index: Arc<CatalogIndex>, title: &str) -> SteamResolution {
    index.resolve(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_defaults_to_an_unavailable_catalog() {
        let status = CatalogState::default().status();
        assert!(!status.ready);
        assert_eq!(status.count, 0);
        assert_eq!(status.phase, "idle");
        assert_eq!(status.total_bytes, None);
    }

    #[test]
    fn formats_a_utc_timestamp() {
        let value = now_iso();
        assert!(value.contains('T'));
        assert!(value.ends_with('Z') || value.contains('+'));
    }
}
