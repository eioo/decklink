//! Disposable cache of Steam PICS artwork metadata.
//!
//! This is product metadata, never artwork bytes, credentials or Steam-owned
//! files. A corrupt or unsupported cache is treated as a miss.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::artwork::steam_store::SteamArtworkAssets;

use super::atomic::write_atomic;

pub const STEAM_PICS_CACHE_VERSION: u32 = 2;
pub const STEAM_PICS_CACHE_FILE_NAME: &str = "steam-pics-artwork.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedSteamArtwork {
    pub cached_at: u64,
    pub assets: SteamArtworkAssets,
}

impl CachedSteamArtwork {
    pub fn new(assets: SteamArtworkAssets) -> Self {
        Self {
            cached_at: now(),
            assets,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SteamPicsCacheDocument {
    version: u32,
    #[serde(default)]
    apps: BTreeMap<u32, CachedSteamArtwork>,
}

pub fn load_steam_pics_cache(path: &Path) -> Result<BTreeMap<u32, CachedSteamArtwork>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(format!("Could not read the Steam artwork cache: {error}")),
    };
    let document: SteamPicsCacheDocument = serde_json::from_slice(&bytes)
        .map_err(|_| "The Steam artwork cache is malformed.".to_owned())?;
    if document.version != STEAM_PICS_CACHE_VERSION {
        return Err("The Steam artwork cache uses an unsupported version.".to_owned());
    }
    Ok(document
        .apps
        .into_iter()
        .filter(|(app_id, entry)| *app_id > 0 && entry.assets.is_valid())
        .collect())
}

pub fn save_steam_pics_cache(
    path: &Path,
    apps: &BTreeMap<u32, CachedSteamArtwork>,
) -> Result<(), String> {
    let document = SteamPicsCacheDocument {
        version: STEAM_PICS_CACHE_VERSION,
        apps: apps.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&document)
        .map_err(|_| "Could not encode the Steam artwork cache.".to_owned())?;
    write_atomic(path, &bytes)
        .map_err(|error| format!("Could not save the Steam artwork cache: {error}"))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn assets() -> SteamArtworkAssets {
        SteamArtworkAssets {
            portrait: Some(
                "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_600x900_2x.jpg".to_owned(),
            ),
            landscape: Some(
                "d94a07a1f6798bd0dfda188926617b9156889f25/library_header_2x.jpg".to_owned(),
            ),
            hero: Some("f70f90b96b8078c8041fdd1b34750ad273c4c2da/library_hero_2x.jpg".to_owned()),
            logo: Some("4e00f8495264281a3d326af1feab9941cc18224b/logo_2x.png".to_owned()),
            icon: Some("38a4a25b031840886ae0066ffe9a1fca39c743c2.jpg".to_owned()),
            icon_ico: None,
        }
    }

    #[test]
    fn a_missing_document_is_an_empty_cache() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_PICS_CACHE_FILE_NAME);
        assert!(load_steam_pics_cache(&path).expect("load").is_empty());
    }

    #[test]
    fn round_trips_and_drops_invalid_entries() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_PICS_CACHE_FILE_NAME);
        let mut apps = BTreeMap::new();
        apps.insert(913740, CachedSteamArtwork::new(assets()));
        apps.insert(
            42,
            CachedSteamArtwork::new(SteamArtworkAssets {
                icon: Some("../icon.jpg".to_owned()),
                ..Default::default()
            }),
        );

        save_steam_pics_cache(&path, &apps).expect("save");
        let loaded = load_steam_pics_cache(&path).expect("load");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[&913740].assets, assets());
    }

    #[test]
    fn rejects_malformed_and_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_PICS_CACHE_FILE_NAME);

        fs::write(&path, b"not json").expect("malformed cache");
        assert!(load_steam_pics_cache(&path).is_err());

        fs::write(&path, br#"{"version": 99, "apps": {}}"#).expect("unsupported cache");
        assert!(load_steam_pics_cache(&path).is_err());
    }
}
