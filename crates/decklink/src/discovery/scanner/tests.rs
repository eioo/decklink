use super::*;
use crate::discovery::candidate::{CandidateStatus, Confidence};
use crate::discovery::executable::ExecutableKind;
use crate::storage::scan_roots::ScanRoot;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn write_pe(path: &Path) {
    let mut bytes = vec![0_u8; 256];
    bytes[0..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    fs::create_dir_all(path.parent().expect("parent")).expect("parent directory");
    fs::write(path, bytes).expect("PE fixture");
}

fn write_elf(path: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let mut bytes = vec![0_u8; 64];
    bytes[0..4].copy_from_slice(b"\x7fELF");
    bytes[4] = 2;
    bytes[5] = 1;
    bytes[16..18].copy_from_slice(&2_u16.to_le_bytes());
    fs::create_dir_all(path.parent().expect("parent")).expect("parent directory");
    fs::write(path, bytes).expect("ELF fixture");
    let mut permissions = fs::metadata(path).expect("metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("permissions");
}

fn root(path: &Path) -> ScanRoot {
    let canonical = fs::canonicalize(path).expect("canonical root");
    ScanRoot {
        id: canonical.to_str().expect("utf-8 root").to_owned(),
        path: path.to_str().expect("utf-8 root").to_owned(),
    }
}

#[test]
fn progress_is_reported_before_the_scan_finishes() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));

    let mut reports = 0;
    let mut last = ScanProgress::default();
    let snapshot = scan_roots(&[root(&games)], &AtomicBool::new(false), |progress| {
        reports += 1;
        last = progress.clone();
    });

    assert!(reports >= 2, "an immediate and final report are expected");
    assert!(last.directories_visited >= 1);
    assert_eq!(last.files_inspected, snapshot.stats.files_inspected);
}

#[test]
fn discovers_pe_and_elf_files_with_reasons_and_relative_paths() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));
    write_pe(&games.join("Aster/unins000.exe"));
    write_elf(&games.join("Lanternfall/Lanternfall"));
    write_pe(&games.join("Orbital Orchard/Game/orbitalorchard.exe"));
    fs::create_dir_all(games.join("docs")).expect("docs directory");
    fs::write(games.join("docs/readme.txt"), b"hello").expect("text fixture");
    fs::write(games.join("Lanternfall/libgame.so"), b"\x7fELF").expect("library fixture");

    let snapshot = scan_roots(&[root(&games)], &AtomicBool::new(false), |_| {});

    assert!(!snapshot.cancelled);
    assert!(!snapshot.truncated);
    assert_eq!(snapshot.candidates.len(), 4);
    assert_eq!(snapshot.stats.files_inspected, 6);

    let aster = snapshot
        .candidates
        .iter()
        .find(|candidate| {
            candidate.title == "Aster" && candidate.selection_confidence == Confidence::High
        })
        .expect("Aster candidate");
    assert_eq!(aster.kind, ExecutableKind::WindowsPe);
    assert_eq!(aster.relative_path, "Aster/Aster.exe");
    assert_eq!(aster.status, CandidateStatus::Discovered);
    assert!(
        aster
            .reasons
            .iter()
            .any(|reason| reason.contains("Folder and file names agree"))
    );

    let lanternfall = snapshot
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Lanternfall")
        .expect("Lanternfall candidate");
    assert_eq!(lanternfall.kind, ExecutableKind::LinuxElf);

    let helper = snapshot
        .candidates
        .iter()
        .find(|candidate| candidate.executable.ends_with("unins000.exe"))
        .expect("helper candidate");
    assert_eq!(helper.selection_confidence, Confidence::Low);

    assert!(snapshot.warnings.is_empty());
}

#[test]
fn detects_engine_layout_and_skips_known_caches() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));
    fs::write(games.join("Aster/UnityPlayer.dll"), b"unity").expect("Unity marker");
    write_pe(&games.join("Aster/__pycache__/helper.exe"));

    let snapshot = scan_roots(&[root(&games)], &AtomicBool::new(false), |_| {});

    assert_eq!(snapshot.candidates.len(), 1);
    assert_eq!(snapshot.installations.len(), 1);
    assert_eq!(
        snapshot.installations[0].engine,
        crate::discovery::model::Engine::Unity
    );
    assert!(snapshot.stats.directories_skipped >= 1);
    assert!(
        snapshot
            .candidates
            .iter()
            .all(|candidate| !candidate.relative_path.contains("__pycache__"))
    );
}

#[test]
fn reports_cancellation_with_partial_results() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));

    let cancel = AtomicBool::new(true);
    let snapshot = scan_roots(&[root(&games)], &cancel, |_| {});

    assert!(snapshot.cancelled);
    assert!(snapshot.candidates.is_empty());
}

#[test]
fn deduplicates_overlapping_roots_and_does_not_follow_symlinks() {
    use std::os::unix::fs::symlink;

    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));

    let loop_path = games.join("loop");
    symlink(&games, &loop_path).expect("symlink loop");

    let shared = root(&games);
    let snapshot = scan_roots(&[shared.clone(), shared], &AtomicBool::new(false), |_| {});

    assert_eq!(snapshot.candidates.len(), 1);
    assert!(!snapshot.truncated);
}

#[test]
fn applies_depth_entry_and_candidate_limits() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");

    write_pe(&games.join("top.exe"));
    write_pe(&games.join("nested/one.exe"));
    write_pe(&games.join("nested/two.exe"));

    let depth = scan_roots_with_limits(
        &[root(&games)],
        &AtomicBool::new(false),
        ScanLimits {
            max_entries: 100,
            max_depth: 0,
            max_candidates: 100,
        },
        |_| {},
    );
    assert_eq!(depth.candidates.len(), 1);
    assert!(depth.truncated);
    assert!(
        depth
            .warnings
            .iter()
            .any(|warning| warning.contains("deeper than 0 levels"))
    );

    let entries = scan_roots_with_limits(
        &[root(&games)],
        &AtomicBool::new(false),
        ScanLimits {
            max_entries: 1,
            max_depth: 12,
            max_candidates: 100,
        },
        |_| {},
    );
    assert!(entries.truncated);
    assert!(
        entries
            .warnings
            .iter()
            .any(|warning| warning.contains("directory entries"))
    );

    let candidates = scan_roots_with_limits(
        &[root(&games)],
        &AtomicBool::new(false),
        ScanLimits {
            max_entries: 100,
            max_depth: 12,
            max_candidates: 1,
        },
        |_| {},
    );
    assert_eq!(candidates.candidates.len(), 1);
    assert!(candidates.truncated);
    assert!(
        candidates
            .warnings
            .iter()
            .any(|warning| warning.contains("candidates"))
    );
}

fn decide(
    path: &Path,
    root: &ScanRoot,
    seen: &mut HashSet<PathBuf>,
) -> (EntryDecision, Vec<String>) {
    let directory = path.parent().expect("parent directory");
    let entry = fs::read_dir(directory)
        .expect("read directory")
        .filter_map(Result::ok)
        .find(|entry| entry.path() == path)
        .expect("entry");
    let file_type = entry.file_type().expect("file type");
    let mut warnings = WarningBuffer::default();
    let mut context = EntryContext {
        directory,
        root,
        root_path: Path::new(&root.id),
        seen,
    };
    let decision = consider_entry(&entry, file_type, &mut context, &mut warnings);
    (decision, warnings.finish())
}

#[test]
fn entry_decision_separates_files_directories_and_ignored_directories() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    fs::create_dir_all(games.join(".git")).expect("hidden directory");
    fs::create_dir_all(games.join("Aster")).expect("game directory");
    fs::write(games.join("Aster/readme.txt"), b"hello").expect("text fixture");
    let root = root(&games);
    let mut seen = HashSet::new();

    let (hidden, _) = decide(&games.join(".git"), &root, &mut seen);
    assert!(matches!(hidden, EntryDecision::IgnoredDirectory));

    let (game_directory, _) = decide(&games.join("Aster"), &root, &mut seen);
    assert!(matches!(game_directory, EntryDecision::Directory));

    let (text, warnings) = decide(&games.join("Aster/readme.txt"), &root, &mut seen);
    assert!(matches!(
        text,
        EntryDecision::File {
            metadata_bytes_read: 0
        }
    ));
    assert!(warnings.is_empty());
}

#[cfg(unix)]
#[test]
fn entry_decision_skips_symlinks() {
    use std::os::unix::fs::symlink;

    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));
    symlink(games.join("Aster/Aster.exe"), games.join("Aster/link.exe")).expect("symlink");
    let root = root(&games);
    let mut seen = HashSet::new();

    let (decision, _) = decide(&games.join("Aster/link.exe"), &root, &mut seen);
    assert!(matches!(decision, EntryDecision::Skip));
}

#[test]
fn entry_decision_accepts_a_valid_executable_once() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("Aster/Aster.exe"));
    let root = root(&games);
    let path = games.join("Aster/Aster.exe");
    let mut seen = HashSet::new();

    let (first, _) = decide(&path, &root, &mut seen);
    let EntryDecision::Candidate {
        draft,
        metadata_bytes_read,
    } = first
    else {
        panic!("expected a candidate, got {first:?}");
    };
    assert_eq!(draft.relative_path, "Aster/Aster.exe");
    assert_eq!(draft.kind, ExecutableKind::WindowsPe);
    assert_eq!(metadata_bytes_read, draft.metadata.bytes_read);

    let (duplicate, _) = decide(&path, &root, &mut seen);
    assert!(matches!(
        duplicate,
        EntryDecision::File {
            metadata_bytes_read: 0
        }
    ));
}

#[test]
fn candidate_limit_still_stops_the_walk_after_extraction() {
    let directory = TempDir::new().expect("temp directory");
    let games = directory.path().join("Games");
    write_pe(&games.join("one.exe"));
    write_pe(&games.join("two.exe"));

    let snapshot = scan_roots_with_limits(
        &[root(&games)],
        &AtomicBool::new(false),
        ScanLimits {
            max_entries: 100,
            max_depth: 12,
            max_candidates: 1,
        },
        |_| {},
    );

    assert_eq!(snapshot.candidates.len(), 1);
    assert!(snapshot.truncated);
    assert!(
        snapshot
            .warnings
            .iter()
            .any(|warning| warning.contains("candidates"))
    );
}

#[test]
fn reports_unavailable_roots() {
    let directory = TempDir::new().expect("temp directory");
    let missing = directory.path().join("Missing");
    let root = ScanRoot {
        id: missing.to_str().expect("utf-8 root").to_owned(),
        path: missing.to_str().expect("utf-8 root").to_owned(),
    };

    let snapshot = scan_roots(&[root], &AtomicBool::new(false), |_| {});

    assert!(snapshot.candidates.is_empty());
    assert!(
        snapshot
            .warnings
            .iter()
            .any(|warning| warning.contains("no longer available"))
    );
}
