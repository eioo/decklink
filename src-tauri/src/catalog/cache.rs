//! Verified, atomic catalog cache generations.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::steam::files::read_bounded;
use crate::storage::atomic::write_atomic;

use super::download::{CatalogError, Manifest, verify_snapshot};
use super::format::CatalogGame;

const CACHE_VERSION: u32 = 1;
const MANIFEST_FILE: &str = "manifest.json";
const SNAPSHOT_FILE: &str = "games.delta.txt.br";
const CURRENT_FILE: &str = "current.json";
const MAX_MANIFEST_BYTES: u64 = 32 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurrentPointer {
    version: u32,
    delta_sha256: String,
    checked_at: u64,
}

pub struct CachedCatalog {
    pub manifest: Manifest,
    pub games: Vec<CatalogGame>,
    pub checked_at: u64,
}

pub fn load_current(root: &Path) -> Result<Option<CachedCatalog>, CatalogError> {
    let pointer_path = root.join(CURRENT_FILE);
    let pointer_bytes = match fs::read(&pointer_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CatalogError::Io(error.to_string())),
    };
    let pointer: CurrentPointer = serde_json::from_slice(&pointer_bytes)
        .map_err(|_| CatalogError::Invalid("The cached catalog pointer is malformed."))?;
    if pointer.version != CACHE_VERSION || !is_sha256(&pointer.delta_sha256) {
        return Err(CatalogError::Invalid(
            "The cached catalog pointer uses an unsupported format.",
        ));
    }

    let generation = root.join(&pointer.delta_sha256);
    let manifest_bytes = read_bounded(&generation.join(MANIFEST_FILE), MAX_MANIFEST_BYTES)
        .map_err(|error| CatalogError::Io(error.to_string()))?;
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| CatalogError::Invalid("The cached catalog manifest is malformed."))?;
    if manifest.delta_sha256 != pointer.delta_sha256 {
        return Err(CatalogError::Invalid(
            "The cached catalog manifest does not match its pointer.",
        ));
    }
    let compressed = read_bounded(
        &generation.join(SNAPSHOT_FILE),
        manifest.compressed_bytes.saturating_add(1),
    )
    .map_err(|error| CatalogError::Io(error.to_string()))?;
    let games = verify_snapshot(&manifest, &compressed)?;

    Ok(Some(CachedCatalog {
        manifest,
        games,
        checked_at: pointer.checked_at,
    }))
}

pub fn store(
    root: &Path,
    manifest_bytes: &[u8],
    manifest: &Manifest,
    compressed: &[u8],
    checked_at: u64,
) -> Result<(), CatalogError> {
    manifest.validate()?;
    if manifest.compressed_sha256 != super::download::sha256_hex(compressed) {
        return Err(CatalogError::Invalid(
            "The downloaded catalog checksum changed before it was saved.",
        ));
    }

    let generation = root.join(&manifest.delta_sha256);
    write_atomic(&generation.join(MANIFEST_FILE), manifest_bytes)
        .map_err(|error| CatalogError::Io(error.to_string()))?;
    write_atomic(&generation.join(SNAPSHOT_FILE), compressed)
        .map_err(|error| CatalogError::Io(error.to_string()))?;

    let pointer = CurrentPointer {
        version: CACHE_VERSION,
        delta_sha256: manifest.delta_sha256.clone(),
        checked_at,
    };
    let bytes = serde_json::to_vec_pretty(&pointer)
        .map_err(|_| CatalogError::Invalid("The catalog pointer could not be encoded."))?;
    write_atomic(&root.join(CURRENT_FILE), &bytes)
        .map_err(|error| CatalogError::Io(error.to_string()))?;
    Ok(())
}

pub fn generation_path(root: &Path, delta_sha256: &str) -> PathBuf {
    root.join(delta_sha256)
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    use crate::catalog::download::sha256_hex;

    fn compressed(delta: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        {
            let mut writer = brotli::CompressorWriter::new(&mut output, 4096, 5, 22);
            writer.write_all(delta).expect("compress");
        }
        output
    }

    #[test]
    fn stores_and_reloads_a_verified_generation() {
        let root = TempDir::new().expect("temp cache");
        let delta = b"1:Game\n";
        let compressed = compressed(delta);
        let manifest = Manifest {
            schema_version: 1,
            format: "steam-appid-delta-text-v1".to_owned(),
            compression: "brotli".to_owned(),
            generated_at: "2026-12-09T03:23:00Z".to_owned(),
            count: 1,
            file: SNAPSHOT_FILE.to_owned(),
            compressed_bytes: compressed.len() as u64,
            delta_bytes: delta.len(),
            compressed_sha256: sha256_hex(&compressed),
            delta_sha256: sha256_hex(delta),
        };
        let manifest_bytes = serde_json::to_vec(&manifest).expect("manifest bytes");

        store(root.path(), &manifest_bytes, &manifest, &compressed, 123).expect("store");
        let loaded = load_current(root.path()).expect("load").expect("current");
        assert_eq!(loaded.games[0].name, "Game");
        assert_eq!(loaded.checked_at, 123);

        fs::remove_file(root.path().join(CURRENT_FILE)).expect("remove pointer");
        assert!(load_current(root.path()).expect("missing").is_none());
    }

    #[test]
    fn rejects_a_snapshot_that_does_not_match_the_pointer() {
        let root = TempDir::new().expect("temp cache");
        let pointer = CurrentPointer {
            version: 1,
            delta_sha256: "a".repeat(64),
            checked_at: 1,
        };
        fs::write(
            root.path().join(CURRENT_FILE),
            serde_json::to_vec(&pointer).expect("pointer"),
        )
        .expect("write pointer");

        assert!(load_current(root.path()).is_err());
    }
}
