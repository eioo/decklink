//! Shared atomic file replacement for versioned local settings.
//!
//! A temporary file is written and synced in the destination directory before
//! renaming, so a crash cannot leave a partially written document at `path`.

use std::fs;
use std::io;
use std::path::Path;

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("settings.json");
    let temporary = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));

    let result = fs::write(&temporary, bytes).and_then(|()| {
        let file = fs::File::open(&temporary)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    });

    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn replaces_a_file_and_leaves_no_temporary_document() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("settings.json");

        write_atomic(&path, b"first").expect("first write");
        write_atomic(&path, b"second").expect("second write");

        assert_eq!(fs::read(&path).expect("read"), b"second");
        let files: Vec<_> = fs::read_dir(directory.path())
            .expect("read directory")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(files, vec![std::ffi::OsString::from("settings.json")]);
    }
}
