//! Versioned persistence for the confirmed Steam installation and account.
//!
//! The document stores only identifiers and the detected label. Every command
//! re-validates the identifiers against the current Steam detection before it
//! reads shortcuts or reports a target.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::steam::targets::SteamTargetSelection;

use super::atomic::write_atomic;

pub const STEAM_TARGET_VERSION: u32 = 1;
pub const STEAM_TARGET_FILE_NAME: &str = "steam-target.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SteamTargetDocument {
    version: u32,
    target: Option<SteamTargetSelection>,
}

pub fn load_steam_target(path: &Path) -> Result<Option<SteamTargetSelection>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not read the selected Steam target: {error}")),
    };
    let document: SteamTargetDocument = serde_json::from_slice(&bytes)
        .map_err(|_| "The selected Steam target file is malformed.".to_owned())?;
    if document.version != STEAM_TARGET_VERSION {
        return Err("The selected Steam target file uses an unsupported version.".to_owned());
    }
    Ok(document.target)
}

pub fn save_steam_target(path: &Path, target: Option<&SteamTargetSelection>) -> Result<(), String> {
    let document = SteamTargetDocument {
        version: STEAM_TARGET_VERSION,
        target: target.cloned(),
    };
    let bytes = serde_json::to_vec_pretty(&document)
        .map_err(|_| "Could not encode the selected Steam target.".to_owned())?;
    write_atomic(path, &bytes)
        .map_err(|error| format!("Could not save the selected Steam target: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn selection() -> SteamTargetSelection {
        SteamTargetSelection {
            installation_id: "/home/deck/.local/share/Steam".to_owned(),
            account_id: "123".to_owned(),
            label: "Deck Player".to_owned(),
        }
    }

    #[test]
    fn defaults_to_no_selection_when_missing() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_TARGET_FILE_NAME);

        assert_eq!(load_steam_target(&path).expect("load"), None);
    }

    #[test]
    fn persists_and_reloads_a_selection() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_TARGET_FILE_NAME);

        save_steam_target(&path, Some(&selection())).expect("save");
        assert_eq!(load_steam_target(&path).expect("load"), Some(selection()));

        save_steam_target(&path, None).expect("clear");
        assert_eq!(load_steam_target(&path).expect("load"), None);
    }

    #[test]
    fn rejects_an_unsupported_version() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(STEAM_TARGET_FILE_NAME);
        fs::write(&path, br#"{"version":99,"target":null}"#).expect("fixture");

        assert!(
            load_steam_target(&path)
                .expect_err("unsupported version")
                .contains("unsupported version")
        );
    }
}
