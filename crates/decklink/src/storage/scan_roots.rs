//! Versioned persistence for user-approved scan roots.
//!
//! Only directories that pass [`validate_scan_root`] are stored. The document
//! lives in the application config directory, is written atomically, and never
//! contains discovered paths or Steam data.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::atomic::write_atomic;

pub const SCAN_ROOTS_VERSION: u32 = 1;
pub const SCAN_ROOTS_FILE_NAME: &str = "scan-roots.json";

const BLOCKED_ROOTS: &[&str] = &[
    "/", "/home", "/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/etc", "/var", "/boot",
    "/dev", "/proc", "/sys", "/opt", "/run", "/media", "/mnt", "/srv", "/root",
];

/// A directory the user explicitly approved for discovery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRoot {
    /// Canonical path. This is the stable identity used for comparisons.
    pub id: String,
    /// Path as chosen by the user, retained for display.
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScanRootDocument {
    version: u32,
    roots: Vec<ScanRoot>,
}

#[derive(Debug)]
pub enum ScanRootError {
    Io(io::Error),
    Message(String),
}

impl fmt::Display for ScanRootError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Message(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for ScanRootError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Message(_) => None,
        }
    }
}

impl From<io::Error> for ScanRootError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeResult {
    Added,
    AlreadyCovered,
}

/// Loads persisted roots. A missing document is an empty, valid state; a
/// malformed document is an error so it is never silently overwritten.
pub fn load_scan_roots(path: &Path) -> Result<Vec<ScanRoot>, ScanRootError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ScanRootError::Message(format!(
                "Could not read scan roots at {}: {error}",
                path.display()
            )));
        }
    };

    let document: ScanRootDocument = serde_json::from_slice(&bytes).map_err(|error| {
        ScanRootError::Message(format!(
            "Could not parse scan roots at {}: {error}",
            path.display()
        ))
    })?;

    if document.version != SCAN_ROOTS_VERSION {
        return Err(ScanRootError::Message(format!(
            "Scan roots at {} use unsupported version {}.",
            path.display(),
            document.version
        )));
    }

    let mut roots = document.roots;
    roots.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(roots)
}

/// Writes the approved roots atomically by renaming a temporary file in the
/// same directory.
pub fn save_scan_roots(path: &Path, roots: &[ScanRoot]) -> Result<(), ScanRootError> {
    let document = ScanRootDocument {
        version: SCAN_ROOTS_VERSION,
        roots: roots.to_vec(),
    };
    let json = serde_json::to_vec_pretty(&document)
        .map_err(|error| ScanRootError::Message(format!("Could not encode scan roots: {error}")))?;

    write_atomic(path, &json).map_err(|error| {
        ScanRootError::Message(format!(
            "Could not save scan roots at {}: {error}",
            path.display()
        ))
    })
}

/// Validates a user-selected folder and returns a canonical root. Rejects
/// relative paths, non-directories, non-UTF-8 paths, the user's home directory
/// and obvious system roots that must never be crawled.
pub fn validate_scan_root(input: &Path, home: Option<&Path>) -> Result<ScanRoot, ScanRootError> {
    if !input.is_absolute() {
        return Err(ScanRootError::Message(
            "Choose an absolute folder path.".to_owned(),
        ));
    }

    let display = input
        .to_str()
        .ok_or_else(|| ScanRootError::Message("The selected path is not valid UTF-8.".to_owned()))?
        .to_owned();

    let canonical = fs::canonicalize(input).map_err(|error| {
        ScanRootError::Message(format!(
            "Could not open the selected folder {}: {error}",
            input.display()
        ))
    })?;

    let metadata = fs::metadata(&canonical).map_err(|error| {
        ScanRootError::Message(format!(
            "Could not inspect the selected folder {}: {error}",
            canonical.display()
        ))
    })?;
    if !metadata.is_dir() {
        return Err(ScanRootError::Message(format!(
            "{} is not a folder.",
            input.display()
        )));
    }

    if is_blocked_root(&canonical, home) {
        return Err(ScanRootError::Message(format!(
            "{} is too broad to scan. Choose a games folder instead.",
            input.display()
        )));
    }

    let id = canonical
        .to_str()
        .ok_or_else(|| {
            ScanRootError::Message("The selected folder path is not valid UTF-8.".to_owned())
        })?
        .to_owned();

    Ok(ScanRoot { id, path: display })
}

/// Adds a root while keeping the approved list non-overlapping. A root already
/// covered by an existing entry is ignored; adding a parent replaces nested
/// children.
pub fn merge_scan_root(roots: &mut Vec<ScanRoot>, root: ScanRoot) -> MergeResult {
    let new_id = Path::new(&root.id);

    if roots
        .iter()
        .any(|existing| new_id.starts_with(Path::new(&existing.id)))
    {
        return MergeResult::AlreadyCovered;
    }

    roots.retain(|existing| !Path::new(&existing.id).starts_with(new_id));
    roots.push(root);
    roots.sort_by(|left, right| left.path.cmp(&right.path));
    MergeResult::Added
}

fn is_blocked_root(canonical: &Path, home: Option<&Path>) -> bool {
    if let Some(home) = home {
        let canonical_home = fs::canonicalize(home).unwrap_or_else(|_| PathBuf::from(home));
        if canonical == canonical_home {
            return true;
        }
    }

    let text = canonical.to_string_lossy();
    BLOCKED_ROOTS.iter().any(|blocked| text == *blocked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn root(id: &str, path: &str) -> ScanRoot {
        ScanRoot {
            id: id.to_owned(),
            path: path.to_owned(),
        }
    }

    #[test]
    fn a_missing_document_is_an_empty_valid_state() {
        let directory = TempDir::new().expect("temp directory");
        let roots = load_scan_roots(&directory.path().join("scan-roots.json")).expect("load");

        assert!(roots.is_empty());
    }

    #[test]
    fn saves_and_loads_a_versioned_document() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("scan-roots.json");
        let roots = vec![root("/games/b", "/games/b"), root("/games/a", "/games/a")];

        save_scan_roots(&path, &roots).expect("save");
        let loaded = load_scan_roots(&path).expect("load");

        assert_eq!(
            loaded,
            vec![root("/games/a", "/games/a"), root("/games/b", "/games/b"),]
        );
        let json = fs::read_to_string(&path).expect("read document");
        assert!(json.contains("\"version\": 1"));
    }

    #[test]
    fn rejects_a_corrupt_or_unsupported_document() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("scan-roots.json");

        fs::write(&path, b"not json").expect("write corrupt document");
        assert!(matches!(
            load_scan_roots(&path),
            Err(ScanRootError::Message(message)) if message.contains("Could not parse")
        ));

        fs::write(&path, br#"{"version": 99, "roots": []}"#).expect("write version");
        assert!(matches!(
            load_scan_roots(&path),
            Err(ScanRootError::Message(message)) if message.contains("unsupported version")
        ));
    }

    #[test]
    fn validates_an_approved_directory_and_rejects_broad_roots() {
        let home = TempDir::new().expect("temp home");
        let games = home.path().join("Games");
        fs::create_dir_all(&games).expect("games directory");

        let validated = validate_scan_root(&games, Some(home.path())).expect("valid root");
        assert_eq!(validated.path, games.to_str().expect("utf-8 path"));
        assert_eq!(
            validated.id,
            fs::canonicalize(&games)
                .expect("canonical")
                .to_str()
                .expect("utf-8")
        );

        assert!(validate_scan_root(home.path(), Some(home.path())).is_err());
        assert!(validate_scan_root(Path::new("/"), Some(home.path())).is_err());
        assert!(validate_scan_root(Path::new("relative"), Some(home.path())).is_err());
        assert!(validate_scan_root(&home.path().join("missing"), Some(home.path())).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn canonicalises_a_symlinked_root_identity() {
        use std::os::unix::fs::symlink;

        let home = TempDir::new().expect("temp home");
        let games = home.path().join("Games");
        let alias = home.path().join("GamesAlias");
        fs::create_dir_all(&games).expect("games directory");
        symlink(&games, &alias).expect("symlink");

        let validated = validate_scan_root(&alias, Some(home.path())).expect("valid root");

        assert_eq!(validated.path, alias.to_str().expect("utf-8 path"));
        assert_eq!(
            validated.id,
            fs::canonicalize(&games)
                .expect("canonical")
                .to_str()
                .expect("utf-8")
        );
    }

    #[test]
    fn merge_keeps_roots_non_overlapping() {
        let mut roots = vec![root("/games/a", "/games/a")];

        assert_eq!(
            merge_scan_root(&mut roots, root("/games/a", "/games/a")),
            MergeResult::AlreadyCovered
        );
        assert_eq!(
            merge_scan_root(&mut roots, root("/games/a/child", "/games/a/child")),
            MergeResult::AlreadyCovered
        );

        assert_eq!(
            merge_scan_root(&mut roots, root("/games", "/games")),
            MergeResult::Added
        );
        assert_eq!(roots, vec![root("/games", "/games")]);
    }
}
