//! Validation for user-selected executables and editable candidate fields.

use std::fs;
use std::path::Path;

use super::candidate::build_draft;
use super::executable::{ExecutableKind, detect_executable, detect_script_launcher};
use super::metadata::inspect_metadata;

pub const MAX_TITLE_CHARACTERS: usize = 120;
pub const MAX_LAUNCH_OPTIONS_CHARACTERS: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualExecutable {
    /// Canonical executable path used as the stable candidate identity.
    pub id: String,
    pub title: String,
    /// Path as selected by the user, retained for display.
    pub executable: String,
    pub working_directory: String,
    pub kind: ExecutableKind,
}

/// Validates a manually selected file without executing it. A plausible
/// Windows PE, Linux ELF/AppImage or executable shebang script is accepted.
pub fn inspect_manual_executable(input: &Path) -> Result<ManualExecutable, String> {
    if !input.is_absolute() {
        return Err("Choose an absolute executable path.".to_owned());
    }

    let display = input
        .to_str()
        .ok_or_else(|| "The selected executable path is not valid UTF-8.".to_owned())?
        .to_owned();

    let canonical = fs::canonicalize(input).map_err(|error| {
        format!(
            "Could not open the selected executable {}: {error}",
            input.display()
        )
    })?;
    let metadata = fs::metadata(&canonical).map_err(|error| {
        format!(
            "Could not inspect the selected executable {}: {error}",
            input.display()
        )
    })?;
    if !metadata.is_file() {
        return Err(format!("{} is not a file.", input.display()));
    }

    let file_name = input
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "The selected executable name is not valid UTF-8.".to_owned())?;
    let kind = match detect_executable(input, file_name, &metadata)
        .map_err(|error| format!("Could not inspect {}: {error}", input.display()))?
    {
        Some(kind) => kind,
        None => detect_script_launcher(input, file_name, &metadata)
            .map_err(|error| format!("Could not inspect {}: {error}", input.display()))?
            .ok_or_else(|| {
                format!(
                    "{} is not a readable Windows PE, Linux ELF/AppImage or script launcher.",
                    input.display()
                )
            })?,
    };

    let working_directory = input
        .parent()
        .ok_or_else(|| "The selected executable has no parent folder.".to_owned())?;
    let candidate_root = working_directory.parent().unwrap_or(working_directory);
    let relative = input.strip_prefix(candidate_root).unwrap_or(input);
    let relative_text = relative
        .to_str()
        .ok_or_else(|| "The selected executable path is not valid UTF-8.".to_owned())?;
    let metadata = inspect_metadata(input, file_name, kind);
    let draft = build_draft(
        super::MANUAL_INSTALLATION_ID,
        candidate_root,
        input,
        &canonical,
        relative_text,
        kind,
        metadata,
    )
    .ok_or_else(|| "The selected executable path is unsupported.".to_owned())?;

    Ok(ManualExecutable {
        id: draft.id,
        title: draft.title,
        executable: display,
        working_directory: working_directory
            .to_str()
            .ok_or_else(|| "The working directory is not valid UTF-8.".to_owned())?
            .to_owned(),
        kind,
    })
}

pub fn validate_working_directory(input: &Path) -> Result<String, String> {
    if !input.is_absolute() {
        return Err("Choose an absolute working directory.".to_owned());
    }

    let display = input
        .to_str()
        .ok_or_else(|| "The working directory is not valid UTF-8.".to_owned())?;
    let canonical = fs::canonicalize(input).map_err(|error| {
        format!(
            "Could not open the working directory {}: {error}",
            input.display()
        )
    })?;
    let metadata = fs::metadata(&canonical).map_err(|error| {
        format!(
            "Could not inspect the working directory {}: {error}",
            input.display()
        )
    })?;
    if !metadata.is_dir() {
        return Err(format!("{} is not a folder.", input.display()));
    }

    Ok(display.to_owned())
}

pub fn validate_title(value: &str) -> Result<String, String> {
    let title = value.trim();
    if title.is_empty() {
        return Err("Enter a display name.".to_owned());
    }
    if title.chars().count() > MAX_TITLE_CHARACTERS {
        return Err(format!(
            "The display name must be at most {MAX_TITLE_CHARACTERS} characters."
        ));
    }
    if title.chars().any(char::is_control) {
        return Err("The display name must not contain control characters.".to_owned());
    }

    Ok(title.to_owned())
}

pub fn validate_launch_options(value: &str) -> Result<String, String> {
    let options = value.trim();
    if options.chars().count() > MAX_LAUNCH_OPTIONS_CHARACTERS {
        return Err(format!(
            "Launch arguments must be at most {MAX_LAUNCH_OPTIONS_CHARACTERS} characters."
        ));
    }
    if options
        .chars()
        .any(|character| character == '\0' || character == '\n' || character == '\r')
    {
        return Err("Launch arguments must be a single line without NUL bytes.".to_owned());
    }

    Ok(options.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_pe(path: &Path) {
        let mut bytes = vec![0_u8; 256];
        bytes[0..2].copy_from_slice(b"MZ");
        bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
        fs::create_dir_all(path.parent().expect("parent")).expect("parent directory");
        fs::write(path, bytes).expect("PE fixture");
    }

    #[test]
    fn accepts_a_manual_pe_with_a_suggested_title() {
        let directory = TempDir::new().expect("temp directory");
        let executable = directory.path().join("Aster/Aster.exe");
        write_pe(&executable);

        let manual = inspect_manual_executable(&executable).expect("manual executable");

        assert_eq!(manual.title, "Aster");
        assert_eq!(manual.kind, ExecutableKind::WindowsPe);
        assert_eq!(
            manual.id,
            fs::canonicalize(&executable)
                .expect("canonical")
                .to_str()
                .expect("utf-8")
        );
        assert_eq!(
            manual.working_directory,
            executable
                .parent()
                .expect("parent")
                .to_str()
                .expect("utf-8")
        );
    }

    #[test]
    fn rejects_missing_relative_and_non_executable_files() {
        let directory = TempDir::new().expect("temp directory");
        let text = directory.path().join("notes.txt");
        fs::write(&text, b"not executable").expect("text fixture");

        assert!(inspect_manual_executable(Path::new("relative.exe")).is_err());
        assert!(inspect_manual_executable(&directory.path().join("missing.exe")).is_err());
        assert!(inspect_manual_executable(directory.path()).is_err());
        assert!(inspect_manual_executable(&text).is_err());
    }

    #[test]
    fn validates_working_directory_and_editable_text() {
        let directory = TempDir::new().expect("temp directory");

        assert_eq!(
            validate_working_directory(directory.path()).expect("working directory"),
            directory.path().to_str().expect("utf-8")
        );
        assert!(validate_working_directory(&directory.path().join("missing")).is_err());

        assert_eq!(validate_title("  Aster  ").expect("title"), "Aster");
        assert!(validate_title("   ").is_err());
        assert!(validate_title(&"x".repeat(MAX_TITLE_CHARACTERS + 1)).is_err());

        assert_eq!(
            validate_launch_options("  -windowed  ").expect("options"),
            "-windowed"
        );
        assert!(validate_launch_options("one\ntwo").is_err());
    }
}
