//! Bounded executable metadata evidence.
//!
//! Reads only a prefix (and a small tail for Godot PCK detection). Never maps or
//! executes the whole binary. Malformed metadata is ignored rather than failing
//! discovery.

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::executable::ExecutableKind;

const MAX_PE_METADATA_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ELF_METADATA_BYTES: u64 = 1024 * 1024;
const MAX_TAIL_BYTES: u64 = 4096;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutableMetadata {
    pub product_name: Option<String>,
    pub file_description: Option<String>,
    pub company_name: Option<String>,
    pub original_filename: Option<String>,
    pub internal_name: Option<String>,
    pub file_version: Option<String>,
    pub product_version: Option<String>,
    pub interpreter: Option<String>,
    pub appimage: bool,
    pub embedded_pck: bool,
    pub bytes_read: u64,
}

impl ExecutableMetadata {
    /// Product identity strings suitable for name matching, strongest first.
    pub fn identity_names(&self) -> Vec<&str> {
        [
            &self.product_name,
            &self.file_description,
            &self.original_filename,
        ]
        .into_iter()
        .filter_map(|value| value.as_deref())
        .filter(|value| !value.trim().is_empty())
        .collect()
    }

    pub fn description_lower(&self) -> String {
        [
            &self.file_description,
            &self.product_name,
            &self.internal_name,
        ]
        .into_iter()
        .filter_map(|value| value.as_deref())
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
    }
}

pub fn inspect_metadata(path: &Path, file_name: &str, kind: ExecutableKind) -> ExecutableMetadata {
    match kind {
        ExecutableKind::WindowsPe => inspect_pe(path).unwrap_or_default(),
        ExecutableKind::LinuxElf | ExecutableKind::AppImage => {
            inspect_elf(path, file_name, kind).unwrap_or_default()
        }
        ExecutableKind::Script => ExecutableMetadata::default(),
    }
}

fn inspect_pe(path: &Path) -> io::Result<ExecutableMetadata> {
    let bytes = read_prefix(path, MAX_PE_METADATA_BYTES)?;
    let mut metadata = ExecutableMetadata {
        bytes_read: bytes.len() as u64,
        ..ExecutableMetadata::default()
    };

    let Ok(pe) = goblin::pe::PE::parse(&bytes) else {
        return Ok(metadata);
    };
    let Some(resource_data) = pe.resource_data else {
        return Ok(metadata);
    };
    let Some(version) = resource_data.version_info else {
        return Ok(metadata);
    };

    metadata.product_name = non_empty(version.string_info.product_name());
    metadata.file_description = non_empty(version.string_info.file_description());
    metadata.company_name = non_empty(version.string_info.company_name());
    metadata.original_filename = non_empty(version.string_info.original_filename());
    metadata.internal_name = non_empty(version.string_info.internal_name());
    metadata.file_version = non_empty(version.string_info.file_version());
    metadata.product_version = non_empty(version.string_info.product_version());
    Ok(metadata)
}

fn inspect_elf(
    path: &Path,
    file_name: &str,
    kind: ExecutableKind,
) -> io::Result<ExecutableMetadata> {
    let bytes = read_prefix(path, MAX_ELF_METADATA_BYTES)?;
    let mut metadata = ExecutableMetadata {
        bytes_read: bytes.len() as u64,
        appimage: kind == ExecutableKind::AppImage
            || file_name.to_ascii_lowercase().ends_with(".appimage")
            || is_appimage_magic(&bytes),
        ..ExecutableMetadata::default()
    };

    if let Ok(elf) = goblin::elf::Elf::parse(&bytes) {
        metadata.interpreter = elf.interpreter.map(str::to_owned);
    }

    let tail = read_tail(path, MAX_TAIL_BYTES)?;
    metadata.bytes_read = metadata.bytes_read.saturating_add(tail.len() as u64);
    metadata.embedded_pck = tail.windows(4).any(|window| window == b"GDPC");
    Ok(metadata)
}

fn is_appimage_magic(bytes: &[u8]) -> bool {
    bytes.len() >= 11 && &bytes[8..11] == b"AI\x02"
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn read_prefix(path: &Path, max_bytes: u64) -> io::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    let mut bytes = Vec::with_capacity(max_bytes.min(64 * 1024) as usize);
    file.take(max_bytes).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn read_tail(path: &Path, max_bytes: u64) -> io::Result<Vec<u8>> {
    use std::io::{Seek, SeekFrom};

    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let start = length.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity((length - start) as usize);
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_minimal_elf(interpreter: &str) -> Vec<u8> {
        // A synthetic ELF64 little-endian executable with one PT_INTERP program
        // header and the interpreter string immediately after the header table.
        let mut bytes = vec![0_u8; 64 + 56 + interpreter.len() + 1];
        bytes[0..4].copy_from_slice(b"\x7fELF");
        bytes[4] = 2;
        bytes[5] = 1;
        bytes[6] = 1;
        bytes[16..18].copy_from_slice(&2_u16.to_le_bytes());
        bytes[18..20].copy_from_slice(&62_u16.to_le_bytes());
        bytes[20..24].copy_from_slice(&1_u32.to_le_bytes());
        bytes[32..40].copy_from_slice(&64_u64.to_le_bytes());
        bytes[52..54].copy_from_slice(&64_u16.to_le_bytes());
        bytes[54..56].copy_from_slice(&56_u16.to_le_bytes());
        bytes[56..58].copy_from_slice(&1_u16.to_le_bytes());
        let interp_offset = 64 + 56;
        bytes[64..68].copy_from_slice(&3_u32.to_le_bytes());
        bytes[72..80].copy_from_slice(&(interp_offset as u64).to_le_bytes());
        bytes[96..104].copy_from_slice(&(interpreter.len() as u64 + 1).to_le_bytes());
        bytes[interp_offset..interp_offset + interpreter.len()]
            .copy_from_slice(interpreter.as_bytes());
        bytes
    }

    #[test]
    fn reads_elf_interpreter_from_a_synthetic_fixture() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("game");
        fs::write(&path, write_minimal_elf("/lib64/ld-linux-x86-64.so.2"))
            .expect("write ELF fixture");

        let metadata = inspect_metadata(&path, "game", ExecutableKind::LinuxElf);
        assert_eq!(
            metadata.interpreter.as_deref(),
            Some("/lib64/ld-linux-x86-64.so.2")
        );
        assert!(metadata.bytes_read > 0);
    }

    #[test]
    fn detects_appimage_magic_and_pck_tail_without_executing() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("Game.AppImage");
        let mut bytes = write_minimal_elf("/lib64/ld-linux-x86-64.so.2");
        bytes[8..11].copy_from_slice(b"AI\x02");
        bytes.extend_from_slice(b"payloadGDPC");
        fs::write(&path, bytes).expect("write AppImage fixture");

        let metadata = inspect_metadata(&path, "Game.AppImage", ExecutableKind::AppImage);
        assert!(metadata.appimage);
        assert!(metadata.embedded_pck);
    }

    #[test]
    fn reads_version_resources_from_a_synthetic_pe_fixture() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/discovery/metadata/versioned.exe");
        let metadata = inspect_metadata(&path, "versioned.exe", ExecutableKind::WindowsPe);
        assert_eq!(
            metadata.product_name.as_deref(),
            Some("DeckLink Fixture Product")
        );
        assert_eq!(
            metadata.file_description.as_deref(),
            Some("DeckLink Discovery Fixture")
        );
        assert_eq!(metadata.original_filename.as_deref(), Some("fixture.exe"));
        assert_eq!(metadata.company_name.as_deref(), Some("DeckLink Fixture"));
    }

    #[test]
    fn malformed_pe_metadata_is_ignored() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("fake.exe");
        fs::write(&path, b"MZ not a real PE").expect("write malformed PE");

        let metadata = inspect_metadata(&path, "fake.exe", ExecutableKind::WindowsPe);
        assert_eq!(metadata.product_name, None);
        assert!(metadata.bytes_read > 0);
    }
}
