//! Bounded header inspection for Windows PE and Linux ELF executables.
//!
//! Discovery never executes a file. Only a short prefix is read, and a file is
//! accepted only when its header is structurally plausible.

use std::fs;
use std::fs::Metadata;
use std::io::{self, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};

const MAX_HEADER_BYTES: usize = 65_536;
const PE_HEADER_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExecutableKind {
    WindowsPe,
    LinuxElf,
    AppImage,
    Script,
}

impl ExecutableKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::WindowsPe => "Windows executable",
            Self::LinuxElf => "Linux executable",
            Self::AppImage => "Linux AppImage",
            Self::Script => "Linux script",
        }
    }
}

/// Returns the executable kind when the file name, permissions and header all
/// agree. Shared libraries and non-executable data files are ignored.
pub fn detect_executable(
    path: &Path,
    file_name: &str,
    metadata: &Metadata,
) -> io::Result<Option<ExecutableKind>> {
    let lower = file_name.to_ascii_lowercase();

    if lower.ends_with(".exe") {
        return Ok(inspect_pe(path)?.then_some(ExecutableKind::WindowsPe));
    }

    if lower.ends_with(".so") || lower.contains(".so.") || !is_executable(metadata) {
        return Ok(None);
    }

    if !inspect_elf(path)? {
        return Ok(None);
    }
    let lower_name = file_name.to_ascii_lowercase();
    if lower_name.ends_with(".appimage") || inspect_appimage(path)? {
        return Ok(Some(ExecutableKind::AppImage));
    }
    Ok(Some(ExecutableKind::LinuxElf))
}

fn inspect_pe(path: &Path) -> io::Result<bool> {
    let bytes = read_prefix(path, PE_HEADER_BYTES)?;
    if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
        return Ok(false);
    }

    let offset = u32::from_le_bytes(
        bytes[0x3c..0x40]
            .try_into()
            .expect("a four-byte PE header offset"),
    ) as usize;
    let Some(signature) = offset.checked_add(4).and_then(|end| {
        if end <= bytes.len() {
            Some(&bytes[offset..end])
        } else {
            None
        }
    }) else {
        return Ok(false);
    };

    Ok(signature == b"PE\0\0")
}

fn inspect_elf(path: &Path) -> io::Result<bool> {
    let bytes = read_prefix(path, 64)?;
    if bytes.len() < 18 || &bytes[0..4] != b"\x7fELF" {
        return Ok(false);
    }

    let class = bytes[4];
    let data = bytes[5];
    if !matches!(class, 1 | 2) || !matches!(data, 1 | 2) {
        return Ok(false);
    }

    let object_type = match data {
        1 => u16::from_le_bytes([bytes[16], bytes[17]]),
        2 => u16::from_be_bytes([bytes[16], bytes[17]]),
        _ => return Ok(false),
    };

    // ET_EXEC and ET_DYN (position-independent executables). ET_REL objects
    // and shared libraries without an executable bit are rejected elsewhere.
    Ok(matches!(object_type, 2 | 3))
}

/// Optional manual launcher support. The scanner does not auto-discover shell
/// scripts; a user may select an executable script with a shebang explicitly.
pub fn detect_script_launcher(
    path: &Path,
    file_name: &str,
    metadata: &Metadata,
) -> io::Result<Option<ExecutableKind>> {
    let lower = file_name.to_ascii_lowercase();
    if !lower.ends_with(".sh") || !is_executable(metadata) {
        return Ok(None);
    }
    let bytes = read_prefix(path, 128)?;
    Ok(bytes.starts_with(b"#!").then_some(ExecutableKind::Script))
}

fn inspect_appimage(path: &Path) -> io::Result<bool> {
    let bytes = read_prefix(path, 16)?;
    Ok(bytes.len() >= 11 && &bytes[8..11] == b"AI\x02")
}

fn read_prefix(path: &Path, max_bytes: usize) -> io::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    let mut bytes = Vec::with_capacity(max_bytes.min(MAX_HEADER_BYTES));
    file.take(max_bytes.min(MAX_HEADER_BYTES) as u64)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(unix)]
fn is_executable(metadata: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;

    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_metadata: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_pe(length: usize, signature_offset: usize) -> Vec<u8> {
        let mut bytes = vec![0_u8; length.max(0x40)];
        bytes[0..2].copy_from_slice(b"MZ");
        bytes[0x3c..0x40].copy_from_slice(&(signature_offset as u32).to_le_bytes());
        if signature_offset + 4 <= bytes.len() {
            bytes[signature_offset..signature_offset + 4].copy_from_slice(b"PE\0\0");
        }
        bytes
    }

    fn write_elf(object_type: u16) -> Vec<u8> {
        let mut bytes = vec![0_u8; 64];
        bytes[0..4].copy_from_slice(b"\x7fELF");
        bytes[4] = 2;
        bytes[5] = 1;
        bytes[16..18].copy_from_slice(&object_type.to_le_bytes());
        bytes
    }

    #[cfg(unix)]
    fn set_executable(path: &Path) {
        use std::os::unix::fs::PermissionsExt;

        let mut permissions = fs::metadata(path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("permissions");
    }

    #[test]
    fn detects_a_plausible_pe_header() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("Game.exe");
        fs::write(&path, write_pe(256, 0x80)).expect("write PE fixture");
        let metadata = fs::metadata(&path).expect("metadata");

        assert_eq!(
            detect_executable(&path, "Game.EXE", &metadata).expect("inspect"),
            Some(ExecutableKind::WindowsPe)
        );
    }

    #[test]
    fn rejects_invalid_and_truncated_pe_files() {
        let directory = TempDir::new().expect("temp directory");
        let invalid = directory.path().join("fake.exe");
        fs::write(&invalid, b"MZ but no PE signature").expect("write invalid file");
        let metadata = fs::metadata(&invalid).expect("metadata");

        assert_eq!(
            detect_executable(&invalid, "fake.exe", &metadata).expect("inspect"),
            None
        );

        let truncated = directory.path().join("truncated.exe");
        fs::write(&truncated, write_pe(0x40, 0x1000)).expect("write truncated file");
        let metadata = fs::metadata(&truncated).expect("metadata");
        assert_eq!(
            detect_executable(&truncated, "truncated.exe", &metadata).expect("inspect"),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn accepts_only_shebang_scripts_as_manual_launchers() {
        let directory = TempDir::new().expect("temp directory");
        let script = directory.path().join("start.sh");
        fs::write(&script, b"#!/bin/sh\nexec ./game\n").expect("script fixture");
        set_executable(&script);
        let metadata = fs::metadata(&script).expect("metadata");
        assert_eq!(
            detect_script_launcher(&script, "start.sh", &metadata).expect("inspect"),
            Some(ExecutableKind::Script)
        );

        let text = directory.path().join("notes.sh");
        fs::write(&text, b"not a script").expect("text fixture");
        set_executable(&text);
        let metadata = fs::metadata(&text).expect("metadata");
        assert_eq!(
            detect_script_launcher(&text, "notes.sh", &metadata).expect("inspect"),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn detects_executable_elf_binaries_and_rejects_shared_objects() {
        let directory = TempDir::new().expect("temp directory");

        let elf = directory.path().join("game");
        fs::write(&elf, write_elf(2)).expect("write ELF fixture");
        set_executable(&elf);
        let metadata = fs::metadata(&elf).expect("metadata");
        assert_eq!(
            detect_executable(&elf, "game", &metadata).expect("inspect"),
            Some(ExecutableKind::LinuxElf)
        );

        let library = directory.path().join("libgame.so");
        fs::write(&library, write_elf(3)).expect("write library fixture");
        set_executable(&library);
        let metadata = fs::metadata(&library).expect("metadata");
        assert_eq!(
            detect_executable(&library, "libgame.so", &metadata).expect("inspect"),
            None
        );

        let object = directory.path().join("object");
        fs::write(&object, write_elf(1)).expect("write object fixture");
        set_executable(&object);
        let metadata = fs::metadata(&object).expect("metadata");
        assert_eq!(
            detect_executable(&object, "object", &metadata).expect("inspect"),
            None
        );

        let appimage = directory.path().join("Game.AppImage");
        let mut appimage_bytes = write_elf(2);
        appimage_bytes[8..11].copy_from_slice(b"AI\x02");
        fs::write(&appimage, appimage_bytes).expect("write AppImage fixture");
        set_executable(&appimage);
        let metadata = fs::metadata(&appimage).expect("metadata");
        assert_eq!(
            detect_executable(&appimage, "Game.AppImage", &metadata).expect("inspect"),
            Some(ExecutableKind::AppImage)
        );

        let not_executable = directory.path().join("data");
        fs::write(&not_executable, write_elf(2)).expect("write data fixture");
        let metadata = fs::metadata(&not_executable).expect("metadata");
        assert_eq!(
            detect_executable(&not_executable, "data", &metadata).expect("inspect"),
            None
        );
    }
}
