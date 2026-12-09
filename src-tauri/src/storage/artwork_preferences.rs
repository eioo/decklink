//! Versioned non-secret artwork preferences.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::artwork::model::{ArtworkPreferences, OfficialArtworkSource};

use super::atomic::write_atomic;

pub const ARTWORK_PREFERENCES_VERSION: u32 = 1;
pub const ARTWORK_PREFERENCES_FILE_NAME: &str = "artwork-preferences.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtworkPreferencesDocument {
    version: u32,
    #[serde(default)]
    official_source: OfficialArtworkSource,
}

pub fn load_artwork_preferences(path: &Path) -> Result<ArtworkPreferences, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ArtworkPreferences::default());
        }
        Err(error) => return Err(format!("Could not read artwork preferences: {error}")),
    };
    let document: ArtworkPreferencesDocument = serde_json::from_slice(&bytes)
        .map_err(|_| "The artwork preferences file is malformed.".to_owned())?;
    if document.version != ARTWORK_PREFERENCES_VERSION {
        return Err("The artwork preferences file uses an unsupported version.".to_owned());
    }
    Ok(ArtworkPreferences {
        official_source: document.official_source,
    })
}

pub fn save_artwork_preferences(
    path: &Path,
    preferences: ArtworkPreferences,
) -> Result<(), String> {
    let document = ArtworkPreferencesDocument {
        version: ARTWORK_PREFERENCES_VERSION,
        official_source: preferences.official_source,
    };
    let bytes = serde_json::to_vec_pretty(&document)
        .map_err(|_| "Could not encode artwork preferences.".to_owned())?;
    write_atomic(path, &bytes)
        .map_err(|error| format!("Could not save artwork preferences: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn defaults_to_the_steam_store_when_missing() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(ARTWORK_PREFERENCES_FILE_NAME);
        assert_eq!(
            load_artwork_preferences(&path)
                .expect("load")
                .official_source,
            OfficialArtworkSource::Steam
        );
    }

    #[test]
    fn persists_a_steamgriddb_choice() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(ARTWORK_PREFERENCES_FILE_NAME);
        save_artwork_preferences(
            &path,
            ArtworkPreferences {
                official_source: OfficialArtworkSource::SteamGridDb,
            },
        )
        .expect("save");
        assert_eq!(
            load_artwork_preferences(&path)
                .expect("load")
                .official_source,
            OfficialArtworkSource::SteamGridDb
        );
    }
}
