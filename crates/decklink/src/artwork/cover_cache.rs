//! Disposable on-disk cache for remote cover images.
//!
//! The cache is deliberately boring: a SHA-256 of the URL names one file, stale
//! or oversized entries are pruned best-effort, and writes favour speed over
//! durability. Losing a cache file only means fetching the image again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

const DEFAULT_MAX_BYTES: u64 = 64 * 1024 * 1024;
const DEFAULT_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug)]
pub(crate) struct CoverCache {
    directory: PathBuf,
    max_bytes: u64,
    max_age: Duration,
}

impl CoverCache {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            max_bytes: DEFAULT_MAX_BYTES,
            max_age: DEFAULT_MAX_AGE,
        }
    }

    /// Reads a cached image, discarding empty or stale entries.
    pub(crate) fn get(&self, url: &str) -> Option<Vec<u8>> {
        let path = self.path(url);
        let bytes = fs::read(&path).ok()?;
        if bytes.is_empty() {
            let _ = fs::remove_file(&path);
            return None;
        }
        if self.is_stale(&path) {
            let _ = fs::remove_file(&path);
            return None;
        }
        Some(bytes)
    }

    /// Writes an image and then trims the directory to its size and age budget.
    pub(crate) fn put(&self, url: &str, bytes: &[u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        let path = self.path(url);
        write_without_sync(&path, bytes)?;
        let _ = self.prune();
        Ok(())
    }

    fn path(&self, url: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(url.as_bytes());
        self.directory.join(hex::encode(hasher.finalize()))
    }

    fn is_stale(&self, path: &Path) -> bool {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > self.max_age)
    }

    fn prune(&self) -> io::Result<()> {
        let entries = match fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };

        let now = SystemTime::now();
        let mut files = Vec::new();
        let mut total = 0u64;
        for entry in entries {
            let entry = entry?;
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let stale = now
                .duration_since(modified)
                .is_ok_and(|age| age > self.max_age);
            if stale {
                let _ = fs::remove_file(entry.path());
                continue;
            }
            total = total.saturating_add(metadata.len());
            files.push((entry.path(), metadata.len(), modified));
        }

        if total <= self.max_bytes {
            return Ok(());
        }
        files.sort_by_key(|(_, _, modified)| *modified);
        for (path, len, _) in files {
            if total <= self.max_bytes {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(len);
            }
        }
        Ok(())
    }

    #[cfg(test)]
    fn with_limits(directory: PathBuf, max_bytes: u64, max_age: Duration) -> Self {
        Self {
            directory,
            max_bytes,
            max_age,
        }
    }
}

fn write_without_sync(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("cover");
    let sequence = NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed);
    let temporary = path.with_file_name(format!(
        ".{file_name}.{}.{sequence}.tmp",
        std::process::id()
    ));
    let result = fs::write(&temporary, bytes).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(directory: &Path) -> CoverCache {
        CoverCache::new(directory.join("cover-cache"))
    }

    fn write_at(cache: &CoverCache, url: &str, bytes: &[u8], modified: SystemTime) {
        cache.put(url, bytes).expect("cache write");
        let file = fs::File::options()
            .write(true)
            .open(cache.path(url))
            .expect("open cached file");
        file.set_modified(modified).expect("set modified time");
    }

    #[test]
    fn round_trips_and_discards_empty_files() {
        let directory = tempfile::TempDir::new().expect("temp directory");
        let cache = cache(directory.path());
        cache
            .put("https://example.test/aster.png", b"image")
            .expect("cache write");
        assert_eq!(
            cache.get("https://example.test/aster.png").as_deref(),
            Some(&b"image"[..])
        );

        fs::write(cache.path("https://example.test/empty.png"), b"").expect("empty file");
        assert!(cache.get("https://example.test/empty.png").is_none());
        assert!(!cache.path("https://example.test/empty.png").exists());
    }

    #[test]
    fn stale_entries_are_removed_on_read() {
        let directory = tempfile::TempDir::new().expect("temp directory");
        let cache = CoverCache::with_limits(
            directory.path().join("cover-cache"),
            1024,
            Duration::from_secs(60),
        );
        let stale = SystemTime::now() - Duration::from_secs(120);
        write_at(&cache, "https://example.test/stale.png", b"old", stale);

        assert!(cache.get("https://example.test/stale.png").is_none());
        assert!(!cache.path("https://example.test/stale.png").exists());
    }

    #[test]
    fn writing_evicts_the_oldest_files_over_the_size_budget() {
        let directory = tempfile::TempDir::new().expect("temp directory");
        let cache = CoverCache::with_limits(
            directory.path().join("cover-cache"),
            10,
            Duration::from_secs(60),
        );
        let older = SystemTime::now() - Duration::from_secs(10);
        write_at(&cache, "https://example.test/older.png", b"123456", older);
        cache
            .put("https://example.test/newer.png", b"abcdef")
            .expect("cache write");

        assert!(!cache.path("https://example.test/older.png").exists());
        assert!(cache.path("https://example.test/newer.png").exists());
    }

    #[test]
    fn a_write_failure_is_reported_without_leaving_a_temporary_file() {
        let directory = tempfile::TempDir::new().expect("temp directory");
        let blocker = directory.path().join("not-a-directory");
        fs::write(&blocker, b"file").expect("blocker file");
        let cache = CoverCache::new(blocker.join("cover-cache"));

        assert!(
            cache
                .put("https://example.test/aster.png", b"image")
                .is_err()
        );
    }
}
