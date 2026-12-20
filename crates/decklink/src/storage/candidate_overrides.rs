//! Versioned persistence for candidate edits and manual selections.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::discovery::executable::ExecutableKind;

use super::atomic::write_atomic;

pub const CANDIDATE_OVERRIDES_VERSION: u32 = 1;
pub const CANDIDATE_OVERRIDES_FILE_NAME: &str = "candidate-overrides.json";

/// Persisted user edits for a discovered or manually selected executable.
///
/// `id` is the canonical anchor path chosen when the candidate first entered
/// the library. The effective executable may differ after editing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateOverride {
    pub id: String,
    pub title: String,
    pub executable: String,
    pub working_directory: String,
    pub launch_options: String,
    #[serde(default)]
    pub compatibility_tool: Option<String>,
    pub kind: ExecutableKind,
    pub manual: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateOverrideDocument {
    version: u32,
    candidates: Vec<CandidateOverride>,
}

#[derive(Debug)]
pub enum CandidateOverrideError {
    Message(String),
}

impl std::fmt::Display for CandidateOverrideError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for CandidateOverrideError {}

pub fn load_candidate_overrides(
    path: &Path,
) -> Result<Vec<CandidateOverride>, CandidateOverrideError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(CandidateOverrideError::Message(format!(
                "Could not read candidate edits at {}: {error}",
                path.display()
            )));
        }
    };

    let document: CandidateOverrideDocument = serde_json::from_slice(&bytes).map_err(|error| {
        CandidateOverrideError::Message(format!(
            "Could not parse candidate edits at {}: {error}",
            path.display()
        ))
    })?;

    if document.version != CANDIDATE_OVERRIDES_VERSION {
        return Err(CandidateOverrideError::Message(format!(
            "Candidate edits at {} use unsupported version {}.",
            path.display(),
            document.version
        )));
    }

    let mut candidates = document.candidates;
    candidates.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(candidates)
}

pub fn encode_candidate_overrides(
    candidates: &[CandidateOverride],
) -> Result<Vec<u8>, CandidateOverrideError> {
    let document = CandidateOverrideDocument {
        version: CANDIDATE_OVERRIDES_VERSION,
        candidates: candidates.to_vec(),
    };
    serde_json::to_vec_pretty(&document).map_err(|error| {
        CandidateOverrideError::Message(format!("Could not encode candidate edits: {error}"))
    })
}

pub fn save_candidate_overrides(
    path: &Path,
    candidates: &[CandidateOverride],
) -> Result<(), CandidateOverrideError> {
    let json = encode_candidate_overrides(candidates)?;
    write_atomic(path, &json).map_err(|error| {
        CandidateOverrideError::Message(format!(
            "Could not save candidate edits at {}: {error}",
            path.display()
        ))
    })
}

pub fn upsert_candidate_override(
    candidates: &mut Vec<CandidateOverride>,
    value: CandidateOverride,
) {
    if let Some(existing) = candidates
        .iter_mut()
        .find(|candidate| candidate.id == value.id)
    {
        *existing = value;
    } else {
        candidates.push(value);
    }
    candidates.sort_by(|left, right| left.id.cmp(&right.id));
}

pub fn remove_candidate_override(candidates: &mut Vec<CandidateOverride>, id: &str) -> bool {
    let original_len = candidates.len();
    candidates.retain(|candidate| candidate.id != id);
    candidates.len() != original_len
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn candidate(id: &str, title: &str) -> CandidateOverride {
        CandidateOverride {
            id: id.to_owned(),
            title: title.to_owned(),
            executable: id.to_owned(),
            working_directory: "/games".to_owned(),
            launch_options: String::new(),
            compatibility_tool: None,
            kind: ExecutableKind::LinuxElf,
            manual: false,
        }
    }

    #[test]
    fn a_missing_document_is_an_empty_valid_state() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("candidate-overrides.json");

        assert!(load_candidate_overrides(&path).expect("load").is_empty());
        assert!(!fs::metadata(&path).is_ok());
    }

    #[test]
    fn round_trips_and_upserts_candidate_edits() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("candidate-overrides.json");
        let mut candidates = vec![candidate("/games/b", "B"), candidate("/games/a", "A")];

        save_candidate_overrides(&path, &candidates).expect("save");
        assert_eq!(
            load_candidate_overrides(&path).expect("load"),
            vec![candidate("/games/a", "A"), candidate("/games/b", "B")]
        );

        upsert_candidate_override(&mut candidates, candidate("/games/a", "Edited"));
        assert_eq!(candidates.len(), 2);
        assert_eq!(
            candidates
                .iter()
                .find(|value| value.id == "/games/a")
                .expect("edited candidate")
                .title,
            "Edited"
        );

        assert!(remove_candidate_override(&mut candidates, "/games/a"));
        assert!(!remove_candidate_override(&mut candidates, "/games/a"));
    }

    #[test]
    fn rejects_corrupt_and_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("candidate-overrides.json");

        fs::write(&path, b"not json").expect("corrupt document");
        assert!(load_candidate_overrides(&path).is_err());

        fs::write(&path, br#"{"version": 99, "candidates": []}"#).expect("unsupported version");
        assert!(matches!(
            load_candidate_overrides(&path),
            Err(CandidateOverrideError::Message(message))
                if message.contains("unsupported version")
        ));
    }
}
