//! Versioned persistence for the latest local discovery snapshot.
//!
//! The cache keeps the last successful scan available immediately on the next
//! launch while a background scan refreshes it. It contains only local paths
//! and discovery metadata, never Steam-owned files.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::discovery::scanner::DiscoverySnapshot;

use super::atomic::write_atomic;

pub const LIBRARY_SNAPSHOT_VERSION: u32 = 1;
pub const LIBRARY_SNAPSHOT_FILE_NAME: &str = "library-snapshot.json";
const MAX_SNAPSHOT_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LibrarySnapshotDocument {
    version: u32,
    snapshot: DiscoverySnapshot,
}

#[derive(Debug)]
pub enum LibrarySnapshotError {
    Message(String),
}

impl std::fmt::Display for LibrarySnapshotError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for LibrarySnapshotError {}

pub fn load_library_snapshot(
    path: &Path,
) -> Result<Option<DiscoverySnapshot>, LibrarySnapshotError> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(LibrarySnapshotError::Message(format!(
                "Could not inspect the cached library at {}: {error}",
                path.display()
            )));
        }
    };
    if metadata.len() > MAX_SNAPSHOT_BYTES {
        return Err(LibrarySnapshotError::Message(format!(
            "The cached library at {} is unexpectedly large.",
            path.display()
        )));
    }

    let bytes = fs::read(path).map_err(|error| {
        LibrarySnapshotError::Message(format!(
            "Could not read the cached library at {}: {error}",
            path.display()
        ))
    })?;
    let document: LibrarySnapshotDocument = serde_json::from_slice(&bytes).map_err(|error| {
        LibrarySnapshotError::Message(format!(
            "Could not parse the cached library at {}: {error}",
            path.display()
        ))
    })?;
    if document.version != LIBRARY_SNAPSHOT_VERSION {
        return Err(LibrarySnapshotError::Message(format!(
            "The cached library at {} uses unsupported version {}.",
            path.display(),
            document.version
        )));
    }

    Ok(Some(document.snapshot))
}

pub fn save_library_snapshot(
    path: &Path,
    snapshot: &DiscoverySnapshot,
) -> Result<(), LibrarySnapshotError> {
    let document = LibrarySnapshotDocument {
        version: LIBRARY_SNAPSHOT_VERSION,
        snapshot: snapshot.clone(),
    };
    let json = serde_json::to_vec(&document).map_err(|error| {
        LibrarySnapshotError::Message(format!("Could not encode the cached library: {error}"))
    })?;
    if json.len() as u64 > MAX_SNAPSHOT_BYTES {
        return Err(LibrarySnapshotError::Message(
            "The library snapshot is too large to cache.".to_owned(),
        ));
    }

    write_atomic(path, &json).map_err(|error| {
        LibrarySnapshotError::Message(format!(
            "Could not save the cached library at {}: {error}",
            path.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::candidate::{CandidateStatus, Confidence, ScanCandidate};
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::Engine;
    use crate::discovery::model::ExecutableRole;
    use crate::discovery::scanner::ScanStats;
    use tempfile::TempDir;

    fn snapshot() -> DiscoverySnapshot {
        DiscoverySnapshot {
            scanned_at: "2026-12-09T12:00:00Z".to_owned(),
            root_ids: vec!["/games".to_owned()],
            candidates: vec![ScanCandidate {
                id: "/games/Aster/Aster.exe".to_owned(),
                root_id: "/games".to_owned(),
                installation_id: "aster".to_owned(),
                installation_root: "/games/Aster".to_owned(),
                title: "Aster".to_owned(),
                executable: "/games/Aster/Aster.exe".to_owned(),
                working_directory: "/games/Aster".to_owned(),
                relative_path: "Aster/Aster.exe".to_owned(),
                kind: ExecutableKind::WindowsPe,
                role: ExecutableRole::GameBinary,
                engine: Engine::Unknown,
                recommended: true,
                auxiliary: false,
                ignored: false,
                confidence: Confidence::High,
                root_confidence: Confidence::High,
                selection_confidence: Confidence::High,
                identity_confidence: Confidence::Unknown,
                launch_confidence: Confidence::High,
                evidence: Vec::new(),
                metadata: ExecutableMetadata::default(),
                reasons: vec!["Windows PE executable".to_owned()],
                status: CandidateStatus::Discovered,
                launch_options: String::new(),
                compatibility_tool: None,
                manual: false,
            }],
            installations: Vec::new(),
            warnings: Vec::new(),
            truncated: false,
            cancelled: false,
            stats: ScanStats {
                candidates_found: 1,
                ..ScanStats::default()
            },
        }
    }

    #[test]
    fn missing_cache_is_a_valid_empty_state() {
        let directory = TempDir::new().expect("temp directory");
        assert!(
            load_library_snapshot(&directory.path().join("library-snapshot.json"))
                .expect("load")
                .is_none()
        );
    }

    #[test]
    fn round_trips_the_latest_scan() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("library-snapshot.json");
        let value = snapshot();

        save_library_snapshot(&path, &value).expect("save");
        assert_eq!(load_library_snapshot(&path).expect("load"), Some(value));
    }

    #[test]
    fn rejects_corrupt_and_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("library-snapshot.json");

        fs::write(&path, b"not json").expect("corrupt document");
        assert!(load_library_snapshot(&path).is_err());

        fs::write(&path, br#"{"version": 99, "snapshot": {}}"#).expect("unsupported version");
        assert!(matches!(
            load_library_snapshot(&path),
            Err(LibrarySnapshotError::Message(message))
                if message.contains("unsupported version") || message.contains("Could not parse")
        ));
    }
}
