//! Versioned persistence for installation-level user decisions.
//!
//! These records are independent of transient scores: confirmed roots,
//! preferred and alternative targets, ignored targets, local App IDs, SGDB
//! identity and titles.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::discovery::executable::ExecutableKind;

use super::atomic::write_atomic;

pub const INSTALLATION_OVERRIDES_VERSION: u32 = 1;
pub const INSTALLATION_OVERRIDES_FILE_NAME: &str = "installation-overrides.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetAnchor {
    pub id: String,
    pub executable: String,
    pub working_directory: String,
    pub kind: ExecutableKind,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationOverride {
    pub id: String,
    pub root_id: String,
    pub root: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub preferred_target: Option<TargetAnchor>,
    #[serde(default)]
    pub alternative_target_ids: Vec<String>,
    #[serde(default)]
    pub ignored_target_ids: Vec<String>,
    #[serde(default)]
    pub app_id: Option<u64>,
    #[serde(default)]
    pub sgdb_game_id: Option<u64>,
    #[serde(default)]
    pub sgdb_name: Option<String>,
    #[serde(default)]
    pub confirmed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstallationOverrideDocument {
    version: u32,
    installations: Vec<InstallationOverride>,
}

#[derive(Debug)]
pub enum InstallationOverrideError {
    Message(String),
}

impl std::fmt::Display for InstallationOverrideError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for InstallationOverrideError {}

pub fn load_installation_overrides(
    path: &Path,
) -> Result<Vec<InstallationOverride>, InstallationOverrideError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(InstallationOverrideError::Message(format!(
                "Could not read installation decisions at {}: {error}",
                path.display()
            )));
        }
    };
    let document: InstallationOverrideDocument =
        serde_json::from_slice(&bytes).map_err(|error| {
            InstallationOverrideError::Message(format!(
                "Could not parse installation decisions at {}: {error}",
                path.display()
            ))
        })?;
    if document.version != INSTALLATION_OVERRIDES_VERSION {
        return Err(InstallationOverrideError::Message(format!(
            "Installation decisions at {} use unsupported version {}.",
            path.display(),
            document.version
        )));
    }

    let mut installations = document.installations;
    installations.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(installations)
}

pub fn encode_installation_overrides(
    installations: &[InstallationOverride],
) -> Result<Vec<u8>, InstallationOverrideError> {
    let document = InstallationOverrideDocument {
        version: INSTALLATION_OVERRIDES_VERSION,
        installations: installations.to_vec(),
    };
    serde_json::to_vec_pretty(&document).map_err(|error| {
        InstallationOverrideError::Message(format!(
            "Could not encode installation decisions: {error}"
        ))
    })
}

pub fn save_installation_overrides(
    path: &Path,
    installations: &[InstallationOverride],
) -> Result<(), InstallationOverrideError> {
    let json = encode_installation_overrides(installations)?;
    write_atomic(path, &json).map_err(|error| {
        InstallationOverrideError::Message(format!(
            "Could not save installation decisions at {}: {error}",
            path.display()
        ))
    })
}

pub fn upsert_installation_override(
    installations: &mut Vec<InstallationOverride>,
    value: InstallationOverride,
) {
    if let Some(existing) = installations
        .iter_mut()
        .find(|installation| installation.id == value.id)
    {
        *existing = value;
    } else {
        installations.push(value);
    }
    installations.sort_by(|left, right| left.id.cmp(&right.id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn installation(id: &str) -> InstallationOverride {
        InstallationOverride {
            id: id.to_owned(),
            root_id: "/games".to_owned(),
            root: "Aster".to_owned(),
            title: Some("Aster".to_owned()),
            preferred_target: None,
            alternative_target_ids: Vec::new(),
            ignored_target_ids: Vec::new(),
            app_id: Some(1145360),
            sgdb_game_id: Some(1234),
            sgdb_name: Some("Aster".to_owned()),
            confirmed: true,
        }
    }

    #[test]
    fn missing_document_is_empty_and_round_trip_is_stable() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("installation-overrides.json");
        assert!(load_installation_overrides(&path).expect("load").is_empty());

        let mut values = vec![installation("b"), installation("a")];
        save_installation_overrides(&path, &values).expect("save");
        assert_eq!(
            load_installation_overrides(&path).expect("load"),
            vec![installation("a"), installation("b")]
        );

        upsert_installation_override(&mut values, installation("a"));
        assert_eq!(values.len(), 2);
    }

    #[test]
    fn rejects_corrupt_and_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("installation-overrides.json");

        fs::write(&path, b"not json").expect("corrupt document");
        assert!(load_installation_overrides(&path).is_err());

        fs::write(&path, br#"{"version": 99, "installations": []}"#).expect("unsupported");
        assert!(matches!(
            load_installation_overrides(&path),
            Err(InstallationOverrideError::Message(message))
                if message.contains("unsupported version")
        ));
    }
}
