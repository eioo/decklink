//! SteamGridDB credential cache, validation and key commands.
//!
//! The key is cached in process memory, never returned to the webview and never
//! attached to image requests. File and keyring I/O happen under
//! `credentials_init`, never under the `credentials` cache lock.

use crate::artwork::credentials::{CredentialStorage, CredentialStore};
use crate::services::context::{AppHandle, State};

use super::paths::credentials_path;
use super::{ArtworkKeyStatus, ArtworkState};

const KEY_MIN_LENGTH: usize = 16;
const KEY_MAX_LENGTH: usize = 256;

/// One snapshot of the in-process credential cache.
///
/// `key`, `storage` and `loaded` describe one state of the world and must
/// always be written together under the `ArtworkState::credentials` lock:
///
/// - `loaded == false` means the lazy load has not run yet.
/// - When `key` is `None`, `storage` is `CredentialStorage::Session`.
/// - When `key` is `Some`, `storage` says where that key is persisted.
#[derive(Default)]
pub(super) struct CredentialCache {
    key: Option<String>,
    storage: CredentialStorage,
    loaded: bool,
}

pub fn get_artwork_key_status(
    app: AppHandle,
    state: State<'_, ArtworkState>,
) -> Result<ArtworkKeyStatus, String> {
    ensure_credentials_loaded(&app, state.inner())?;
    status(state.inner())
}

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

pub(super) fn require_key(app: &AppHandle, state: &ArtworkState) -> Result<String, String> {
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

    #[test]
    fn unconfigured_cache_falls_back_to_session_storage() {
        let state = ArtworkState::default();
        {
            let mut cache = state.credentials.write().expect("write lock");
            cache.storage = CredentialStorage::File;
            cache.loaded = true;
        }

        let status = status(&state).expect("status");
        assert!(!status.configured);
        assert_eq!(status.storage, "session");
    }
}
