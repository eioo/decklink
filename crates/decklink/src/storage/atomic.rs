//! Shared atomic file replacement for versioned local settings.
//!
//! A temporary file is written and synced in the destination directory before
//! renaming, so a crash cannot leave a partially written document at `path`.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMPORARY_SEQUENCE: AtomicU64 = AtomicU64::new(1);

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("settings.json");
    // The process id separates concurrent processes, the counter separates
    // concurrent calls in this process. Without both, two in-flight writes to
    // the same document share one temporary file and can publish stale bytes.
    let sequence = NEXT_TEMPORARY_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = path.with_file_name(format!(
        ".{file_name}.{}.{sequence}.tmp",
        std::process::id()
    ));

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

/// Writes two related documents, restoring the first if the second fails.
///
/// This is a rollback boundary, not a crash journal. Each individual write is
/// still atomic; callers that need crash recovery should add a journal above it.
pub fn write_pair_atomic(
    first: &Path,
    first_bytes: &[u8],
    second: &Path,
    second_bytes: &[u8],
) -> io::Result<()> {
    let previous_first = match fs::read(first) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    write_atomic(first, first_bytes)?;
    if let Err(error) = write_atomic(second, second_bytes) {
        let rollback = match &previous_first {
            Some(bytes) => write_atomic(first, bytes),
            None => match fs::remove_file(first) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            },
        };
        if rollback.is_err() {
            return Err(io::Error::new(
                error.kind(),
                format!("{error}; the first document could not be rolled back"),
            ));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use tempfile::TempDir;

    fn only_document_in(directory: &TempDir) -> Vec<std::ffi::OsString> {
        fs::read_dir(directory.path())
            .expect("read directory")
            .map(|entry| entry.expect("entry").file_name())
            .collect()
    }

    #[test]
    fn replaces_a_file_and_leaves_no_temporary_document() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("settings.json");

        write_atomic(&path, b"first").expect("first write");
        write_atomic(&path, b"second").expect("second write");

        assert_eq!(fs::read(&path).expect("read"), b"second");
        assert_eq!(
            only_document_in(&directory),
            vec![std::ffi::OsString::from("settings.json")]
        );
    }

    #[test]
    fn a_failed_second_write_restores_the_first_document() {
        let directory = TempDir::new().expect("temp directory");
        let first = directory.path().join("candidate-overrides.json");
        let second = directory.path().join("installation-overrides.json");
        fs::write(&first, b"old first").expect("old first");
        fs::create_dir(&second).expect("blocking directory");

        assert!(write_pair_atomic(&first, b"new first", &second, b"new second").is_err());
        assert_eq!(fs::read(&first).expect("restored first"), b"old first");
        assert!(second.is_dir());
    }

    #[test]
    fn a_failed_second_write_removes_a_new_first_document() {
        let directory = TempDir::new().expect("temp directory");
        let first = directory.path().join("candidate-overrides.json");
        let second = directory.path().join("installation-overrides.json");
        fs::create_dir(&second).expect("blocking directory");

        assert!(write_pair_atomic(&first, b"new first", &second, b"new second").is_err());
        assert!(!first.exists());
    }

    #[test]
    fn concurrent_writes_to_one_path_do_not_collide() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join("settings.json");
        let barrier = Arc::new(Barrier::new(2));

        let first = b"first document".to_vec();
        let second = b"second document".to_vec();

        let writers: Vec<_> = [first.clone(), second.clone()]
            .into_iter()
            .map(|document| {
                let path = path.clone();
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    for _ in 0..100 {
                        write_atomic(&path, &document).expect("concurrent write");
                    }
                })
            })
            .collect();

        for writer in writers {
            writer.join().expect("writer thread");
        }

        let durable = fs::read(&path).expect("read");
        assert!(
            durable == first || durable == second,
            "the durable document must be one complete write, not a blend"
        );
        assert_eq!(
            only_document_in(&directory),
            vec![std::ffi::OsString::from("settings.json")],
            "no temporary document may survive a successful write"
        );
    }
}
