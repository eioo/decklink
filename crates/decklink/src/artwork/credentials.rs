//! Persistent storage for the optional SteamGridDB API key.
//!
//! The system credential store is preferred. When it is unavailable, the key
//! is kept in an owner-only file under the app config directory. The key is
//! never logged, returned to the webview or written into the artwork-selection
//! document.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const CREDENTIALS_FILE_NAME: &str = "artwork-credentials.json";
pub const CREDENTIALS_VERSION: u32 = 1;

const KEYRING_SERVICE: &str = "com.eioo.decklink";
const KEYRING_USERNAME: &str = "steamgriddb-api-key";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CredentialStorage {
    Keyring,
    File,
    #[default]
    Session,
}

impl CredentialStorage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Keyring => "keyring",
            Self::File => "file",
            Self::Session => "session",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CredentialDocument {
    version: u32,
    steam_grid_db_api_key: String,
}

pub struct CredentialStore {
    path: PathBuf,
    use_keyring: bool,
}

impl CredentialStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            use_keyring: true,
        }
    }

    #[cfg(test)]
    fn file_only(path: PathBuf) -> Self {
        Self {
            path,
            use_keyring: false,
        }
    }

    pub fn load(&self) -> Result<Option<(String, CredentialStorage)>, String> {
        if self.use_keyring
            && let Ok(Some(key)) = load_keyring()
        {
            let _ = remove_file(&self.path);
            return Ok(Some((key, CredentialStorage::Keyring)));
        }

        match load_file(&self.path)? {
            Some(key) => Ok(Some((key, CredentialStorage::File))),
            None => Ok(None),
        }
    }

    pub fn save(&self, key: &str) -> Result<CredentialStorage, String> {
        // Remove any stale fallback file before using the keyring so a key is
        // not left behind in plaintext after migrating to secure storage.
        if self.use_keyring && remove_file(&self.path).is_ok() && save_keyring(key).is_ok() {
            return Ok(CredentialStorage::Keyring);
        }

        save_file(&self.path, key)?;
        Ok(CredentialStorage::File)
    }

    pub fn clear(&self, storage: CredentialStorage) -> Result<(), String> {
        match storage {
            CredentialStorage::Keyring => {
                // The key is in the keyring, so a failed keyring delete must be
                // reported or the key would reappear on the next launch.
                if self.use_keyring {
                    clear_keyring()?;
                }
                remove_file(&self.path)
            }
            CredentialStorage::File | CredentialStorage::Session => {
                // The file is authoritative. A keyring that was unavailable
                // when the key was saved must not strand the fallback file.
                remove_file(&self.path)?;
                if self.use_keyring {
                    let _ = clear_keyring();
                }
                Ok(())
            }
        }
    }
}

fn load_keyring() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USERNAME)
        .map_err(|_| "The system keyring is unavailable.".to_owned())?;
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("The system keyring could not be read.".to_owned()),
    }
}

fn save_keyring(key: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USERNAME)
        .map_err(|_| "The system keyring is unavailable.".to_owned())?;
    entry
        .set_password(key)
        .map_err(|_| "The system keyring could not be written.".to_owned())
}

fn clear_keyring() -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USERNAME)
        .map_err(|_| "The system keyring is unavailable.".to_owned())?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("The system keyring could not be cleared.".to_owned()),
    }
}

fn load_file(path: &Path) -> Result<Option<String>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "Could not read the saved SteamGridDB key at {}: {error}",
                path.display()
            ));
        }
    };

    let _ = set_owner_only_permissions(path);

    let document: CredentialDocument = serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "Could not parse the saved SteamGridDB key at {}: {error}",
            path.display()
        )
    })?;
    if document.version != CREDENTIALS_VERSION {
        return Err(format!(
            "The saved SteamGridDB key at {} uses unsupported version {}.",
            path.display(),
            document.version
        ));
    }
    if document.steam_grid_db_api_key.trim().is_empty() {
        return Err(format!(
            "The saved SteamGridDB key at {} is empty.",
            path.display()
        ));
    }

    Ok(Some(document.steam_grid_db_api_key))
}

fn save_file(path: &Path, key: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "Could not create the credential directory {}: {error}",
                parent.display()
            )
        })?;
    }

    let document = CredentialDocument {
        version: CREDENTIALS_VERSION,
        steam_grid_db_api_key: key.to_owned(),
    };
    let json = serde_json::to_vec_pretty(&document)
        .map_err(|error| format!("Could not encode the SteamGridDB key: {error}"))?;

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(CREDENTIALS_FILE_NAME);
    let temporary = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));

    let result = write_secret_file(&temporary, &json)
        .and_then(|()| fs::rename(&temporary, path))
        .and_then(|()| set_owner_only_permissions(path));

    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(format!(
            "Could not save the SteamGridDB key at {}: {error}",
            path.display()
        ));
    }

    Ok(())
}

fn write_secret_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn set_owner_only_permissions(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn remove_file(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "Could not remove the saved SteamGridDB key at {}: {error}",
            path.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const KEY: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn file_fallback_round_trips_and_clears() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(CREDENTIALS_FILE_NAME);
        let store = CredentialStore::file_only(path.clone());

        assert_eq!(store.load().expect("empty load"), None);
        assert_eq!(store.save(KEY).expect("save"), CredentialStorage::File);

        let (key, storage) = store.load().expect("load").expect("saved key");
        assert_eq!(key, KEY);
        assert_eq!(storage, CredentialStorage::File);

        store.clear(CredentialStorage::File).expect("clear");
        assert_eq!(store.load().expect("empty load"), None);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn file_fallback_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(CREDENTIALS_FILE_NAME);
        let store = CredentialStore::file_only(path.clone());

        store.save(KEY).expect("save");
        let mode = fs::metadata(&path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn rejects_corrupt_or_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(CREDENTIALS_FILE_NAME);

        fs::write(&path, b"not json").expect("corrupt document");
        assert!(load_file(&path).is_err());

        fs::write(
            &path,
            br#"{"version": 99, "steamGridDbApiKey": "0123456789abcdef"}"#,
        )
        .expect("unsupported version");
        assert!(load_file(&path).is_err());
    }
}
