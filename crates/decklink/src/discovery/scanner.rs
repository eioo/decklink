//! Bounded, cancellable filesystem discovery.
//!
//! The walker never follows symlinks, never executes a discovered file, and
//! stops after configurable depth, entry and candidate limits. Partial results
//! are returned with warnings rather than discarded.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::storage::scan_roots::ScanRoot;

use super::candidate::{CandidateDraft, ScanCandidate, build_draft, finalize};
use super::executable::detect_executable;
use super::layout::LayoutIndex;
use super::metadata::inspect_metadata;
use super::model::Installation;

const MAX_WARNINGS: usize = 50;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy)]
pub struct ScanLimits {
    pub max_entries: u64,
    pub max_depth: usize,
    pub max_candidates: usize,
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self {
            max_entries: 100_000,
            max_depth: 12,
            max_candidates: 2_000,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub directories_visited: u64,
    pub entries_visited: u64,
    pub files_inspected: u64,
    pub candidates_found: u64,
    pub elapsed_ms: u64,
    #[serde(default)]
    pub directories_skipped: u64,
    #[serde(default)]
    pub metadata_bytes_read: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStats {
    pub directories_visited: u64,
    pub entries_visited: u64,
    pub files_inspected: u64,
    pub candidates_found: u64,
    pub elapsed_ms: u64,
    #[serde(default)]
    pub directories_skipped: u64,
    #[serde(default)]
    pub metadata_bytes_read: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoverySnapshot {
    pub scanned_at: String,
    pub root_ids: Vec<String>,
    pub candidates: Vec<ScanCandidate>,
    #[serde(default)]
    pub installations: Vec<Installation>,
    pub warnings: Vec<String>,
    pub truncated: bool,
    pub cancelled: bool,
    pub stats: ScanStats,
}

pub fn scan_roots<F>(roots: &[ScanRoot], cancel: &AtomicBool, report: F) -> DiscoverySnapshot
where
    F: FnMut(&ScanProgress),
{
    scan_roots_with_limits(roots, cancel, ScanLimits::default(), report)
}

pub fn scan_roots_with_limits<F>(
    roots: &[ScanRoot],
    cancel: &AtomicBool,
    limits: ScanLimits,
    mut report: F,
) -> DiscoverySnapshot
where
    F: FnMut(&ScanProgress),
{
    let started = Instant::now();
    let mut progress = ScanProgress::default();
    let mut last_report = started.checked_sub(PROGRESS_INTERVAL).unwrap_or(started);
    let mut warnings = WarningBuffer::default();
    let mut drafts: Vec<CandidateDraft> = Vec::new();
    let mut seen = HashSet::new();
    let mut cancelled = false;
    let mut depth_limited = false;
    let mut entry_limited = false;
    let mut candidate_limited = false;
    let mut directories_skipped = 0_u64;
    let mut metadata_bytes_read = 0_u64;
    let mut layout = LayoutIndex::default();

    'scan: for root in roots {
        let root_path = PathBuf::from(&root.id);
        if !root_path.is_dir() {
            warnings.push(format!("Scan root is no longer available: {}", root.path));
            continue;
        }

        let mut stack = vec![(root_path.clone(), 0_usize)];

        while let Some((directory, depth)) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break 'scan;
            }

            progress.directories_visited = progress.directories_visited.saturating_add(1);
            maybe_report(&mut progress, started, &mut last_report, &mut report);
            let relative_directory = directory.strip_prefix(&root_path).unwrap_or(&directory);
            let relative_directory_text = relative_directory.to_str().unwrap_or("");

            let iterator = match fs::read_dir(&directory) {
                Ok(iterator) => iterator,
                Err(error) => {
                    warnings.push(format!("Could not read {}: {error}", directory.display()));
                    continue;
                }
            };

            let mut entries = Vec::new();
            for item in iterator {
                if cancel.load(Ordering::Relaxed) {
                    cancelled = true;
                    break 'scan;
                }
                if progress.entries_visited >= limits.max_entries {
                    entry_limited = true;
                    break 'scan;
                }

                progress.entries_visited = progress.entries_visited.saturating_add(1);
                match item {
                    Ok(entry) => entries.push(entry),
                    Err(error) => warnings.push(format!(
                        "Could not read an entry in {}: {error}",
                        directory.display()
                    )),
                }
                maybe_report(&mut progress, started, &mut last_report, &mut report);
            }

            entries.sort_by_key(|entry| entry.file_name());

            for entry in &entries {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                match entry.file_type() {
                    Ok(file_type) if file_type.is_dir() => {
                        layout.record(relative_directory_text, &name, true);
                    }
                    Ok(file_type) if file_type.is_file() => {
                        layout.record(relative_directory_text, &name, false);
                    }
                    _ => {}
                }
            }

            let mut entry_context = EntryContext {
                directory: &directory,
                root,
                root_path: &root_path,
                seen: &mut seen,
            };

            for entry in entries {
                if cancel.load(Ordering::Relaxed) {
                    cancelled = true;
                    break 'scan;
                }

                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(error) => {
                        warnings.push(format!(
                            "Could not inspect {}: {error}",
                            entry.path().display()
                        ));
                        continue;
                    }
                };

                match consider_entry(&entry, file_type, &mut entry_context, &mut warnings) {
                    EntryDecision::Skip => {}
                    EntryDecision::IgnoredDirectory => {
                        directories_skipped = directories_skipped.saturating_add(1);
                        progress.directories_skipped = directories_skipped;
                    }
                    EntryDecision::Directory => {
                        if depth < limits.max_depth {
                            stack.push((entry.path(), depth + 1));
                        } else {
                            depth_limited = true;
                        }
                    }
                    EntryDecision::File {
                        metadata_bytes_read: bytes,
                    } => {
                        progress.files_inspected = progress.files_inspected.saturating_add(1);
                        metadata_bytes_read = metadata_bytes_read.saturating_add(bytes);
                    }
                    EntryDecision::Candidate {
                        draft,
                        metadata_bytes_read: bytes,
                    } => {
                        progress.files_inspected = progress.files_inspected.saturating_add(1);
                        metadata_bytes_read = metadata_bytes_read.saturating_add(bytes);
                        drafts.push(*draft);
                        progress.candidates_found = progress.candidates_found.saturating_add(1);
                        maybe_report(&mut progress, started, &mut last_report, &mut report);

                        if drafts.len() >= limits.max_candidates {
                            candidate_limited = true;
                            break 'scan;
                        }
                    }
                }
            }
        }
    }

    if entry_limited {
        warnings.push(format!(
            "Scan stopped after {} directory entries; some games may be missing.",
            limits.max_entries
        ));
    }
    if candidate_limited {
        warnings.push(format!(
            "Scan stopped after {} candidates; some games may be missing.",
            limits.max_candidates
        ));
    }
    if depth_limited {
        warnings.push(format!(
            "Folders deeper than {} levels were skipped.",
            limits.max_depth
        ));
    }

    progress.elapsed_ms = started.elapsed().as_millis() as u64;
    report(&progress);

    let finalized = finalize(drafts, &layout);
    DiscoverySnapshot {
        scanned_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
        root_ids: roots.iter().map(|root| root.id.clone()).collect(),
        candidates: finalized.candidates,
        installations: finalized.installations,
        warnings: warnings.finish(),
        truncated: entry_limited || candidate_limited || depth_limited,
        cancelled,
        stats: ScanStats {
            directories_visited: progress.directories_visited,
            entries_visited: progress.entries_visited,
            files_inspected: progress.files_inspected,
            candidates_found: progress.candidates_found,
            elapsed_ms: progress.elapsed_ms,
            directories_skipped,
            metadata_bytes_read,
        },
    }
}

/// Per-directory state needed to decide what one entry means. The walker keeps
/// ownership of traversal, cancellation, ordering and limit accounting.
struct EntryContext<'a> {
    directory: &'a Path,
    root: &'a ScanRoot,
    root_path: &'a Path,
    seen: &'a mut HashSet<PathBuf>,
}

/// Outcome of inspecting one directory entry. Regular files are reported even
/// when they are rejected, so the caller can keep the `files_inspected` stat and
/// the entry limit unchanged.
#[derive(Debug)]
enum EntryDecision {
    Skip,
    Directory,
    IgnoredDirectory,
    File {
        metadata_bytes_read: u64,
    },
    Candidate {
        draft: Box<CandidateDraft>,
        metadata_bytes_read: u64,
    },
}

fn consider_entry(
    entry: &fs::DirEntry,
    file_type: fs::FileType,
    context: &mut EntryContext<'_>,
    warnings: &mut WarningBuffer,
) -> EntryDecision {
    if file_type.is_symlink() {
        return EntryDecision::Skip;
    }

    if file_type.is_dir() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return EntryDecision::Skip;
        };
        if should_skip_directory(name) {
            return EntryDecision::IgnoredDirectory;
        }
        return EntryDecision::Directory;
    }

    if !file_type.is_file() {
        return EntryDecision::Skip;
    }

    let path = entry.path();
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        warnings.push(format!(
            "Skipped a file with a non-UTF-8 name in {}.",
            context.directory.display()
        ));
        return EntryDecision::File {
            metadata_bytes_read: 0,
        };
    };

    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            warnings.push(format!("Could not inspect {}: {error}", path.display()));
            return EntryDecision::File {
                metadata_bytes_read: 0,
            };
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return EntryDecision::File {
            metadata_bytes_read: 0,
        };
    }

    let kind = match detect_executable(&path, file_name, &metadata) {
        Ok(Some(kind)) => kind,
        Ok(None) => {
            return EntryDecision::File {
                metadata_bytes_read: 0,
            };
        }
        Err(error) => {
            warnings.push(format!("Could not inspect {}: {error}", path.display()));
            return EntryDecision::File {
                metadata_bytes_read: 0,
            };
        }
    };

    let canonical = match fs::canonicalize(&path) {
        Ok(canonical) => canonical,
        Err(error) => {
            warnings.push(format!(
                "Could not resolve the executable {}: {error}",
                path.display()
            ));
            return EntryDecision::File {
                metadata_bytes_read: 0,
            };
        }
    };

    if !context.seen.insert(canonical.clone()) {
        return EntryDecision::File {
            metadata_bytes_read: 0,
        };
    }

    let relative = path.strip_prefix(context.root_path).unwrap_or(&path);
    let Some(relative_text) = relative.to_str() else {
        warnings.push(format!(
            "Skipped a file with a non-UTF-8 path under {}.",
            context.root_path.display()
        ));
        return EntryDecision::File {
            metadata_bytes_read: 0,
        };
    };

    let executable_metadata = inspect_metadata(&path, file_name, kind);
    let metadata_bytes_read = executable_metadata.bytes_read;
    let Some(draft) = build_draft(
        &context.root.id,
        context.root_path,
        &path,
        &canonical,
        relative_text,
        kind,
        executable_metadata,
    ) else {
        warnings.push(format!(
            "Skipped an unsupported path under {}.",
            context.root_path.display()
        ));
        return EntryDecision::File {
            metadata_bytes_read,
        };
    };

    EntryDecision::Candidate {
        draft: Box::new(draft),
        metadata_bytes_read,
    }
}

fn should_skip_directory(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "__pycache__"
            | "depotcache"
            | ".git"
            | ".cache"
            | ".setup-temp"
            | "node_modules"
            | "steam_settings"
            | "target"
    ) || lower.starts_with(".ark-")
}

fn maybe_report<F>(
    progress: &mut ScanProgress,
    started: Instant,
    last_report: &mut Instant,
    report: &mut F,
) where
    F: FnMut(&ScanProgress),
{
    progress.elapsed_ms = started.elapsed().as_millis() as u64;
    if last_report.elapsed() >= PROGRESS_INTERVAL {
        report(progress);
        *last_report = Instant::now();
    }
}

#[derive(Debug, Default)]
struct WarningBuffer {
    items: Vec<String>,
    suppressed: u64,
}

impl WarningBuffer {
    fn push(&mut self, warning: String) {
        if self.items.len() < MAX_WARNINGS {
            self.items.push(warning);
        } else {
            self.suppressed = self.suppressed.saturating_add(1);
        }
    }

    fn finish(mut self) -> Vec<String> {
        if self.suppressed > 0 {
            self.items.push(format!(
                "{} additional warnings were omitted.",
                self.suppressed
            ));
        }
        self.items
    }
}

#[cfg(test)]
mod tests;
