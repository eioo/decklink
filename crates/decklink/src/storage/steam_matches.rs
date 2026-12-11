//! User-confirmed Steam App ID matches, keyed by stable local candidate ID.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::atomic::write_atomic;

pub const STEAM_MATCHES_VERSION: u32 = 1;
pub const STEAM_MATCHES_FILE_NAME: &str = "steam-matches.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SteamMatchDocument {
    version: u32,
    matches: BTreeMap<String, u32>,
}

pub fn load_steam_matches(path: &Path) -> Result<BTreeMap<String, u32>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeMap::new());
        }
        Err(error) => return Err(format!("Could not read saved Steam matches: {error}")),
    };
    let document: SteamMatchDocument = serde_json::from_slice(&bytes)
        .map_err(|_| "The saved Steam matches file is malformed.".to_owned())?;
    if document.version != STEAM_MATCHES_VERSION {
        return Err("The saved Steam matches file uses an unsupported version.".to_owned());
    }
    Ok(document
        .matches
        .into_iter()
        .filter(|(key, app_id)| !key.is_empty() && key.chars().count() <= 4096 && *app_id > 0)
        .collect())
}

pub fn save_steam_matches(path: &Path, matches: &BTreeMap<String, u32>) -> Result<(), String> {
    let document = SteamMatchDocument {
        version: STEAM_MATCHES_VERSION,
        matches: matches.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&document)
        .map_err(|_| "Could not encode Steam matches.".to_owned())?;
    write_atomic(path, &bytes).map_err(|error| format!("Could not save Steam matches: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn saves_and_loads_confirmed_matches() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_MATCHES_FILE_NAME);
        let mut matches = BTreeMap::new();
        matches.insert("candidate-aster".to_owned(), 1145360u32);

        save_steam_matches(&path, &matches).expect("save");
        assert_eq!(load_steam_matches(&path).expect("load"), matches);
    }

    #[test]
    fn a_missing_document_is_empty() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_MATCHES_FILE_NAME);
        assert!(load_steam_matches(&path).expect("load").is_empty());
    }
}
