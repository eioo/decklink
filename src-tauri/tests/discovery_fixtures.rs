use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path};
use std::sync::atomic::AtomicBool;

use decklink_lib::discovery::executable::ExecutableKind;
use decklink_lib::discovery::scanner::scan_roots;
use decklink_lib::storage::scan_roots::ScanRoot;
use tempfile::TempDir;

const EXECUTABLES: &str = include_str!("fixtures/discovery/synthetic/executables.tsv");
const INSTALLATIONS: &str = include_str!("fixtures/discovery/synthetic/installations.tsv");

#[test]
fn groups_synthetic_installations_and_ranks_launch_targets() {
    let temp = TempDir::new().expect("temporary game directory");
    let root = temp.path().canonicalize().expect("canonical root");
    let root_path = root.to_str().expect("UTF-8 root");
    let executables: Vec<_> = EXECUTABLES.lines().skip(1).map(columns::<4>).collect();
    let installations: BTreeMap<_, _> = INSTALLATIONS
        .lines()
        .skip(1)
        .map(columns::<2>)
        .map(|[installation, primary]| (installation, primary))
        .collect();

    for [path, kind, _, _] in &executables {
        let relative = Path::new(path);
        assert!(
            relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        );
        write_header(&root.join(relative), kind);
    }

    let snapshot = scan_roots(
        &[ScanRoot {
            id: root_path.into(),
            path: root_path.into(),
        }],
        &AtomicBool::new(false),
        |_| {},
    );
    assert!(!snapshot.truncated, "{:?}", snapshot.warnings);
    assert_eq!(
        snapshot.candidates.len(),
        executables.len(),
        "{:?}",
        snapshot.warnings
    );

    let by_path: BTreeMap<_, _> = snapshot
        .candidates
        .iter()
        .map(|candidate| (candidate.relative_path.as_str(), candidate))
        .collect();
    let mut groups = BTreeSet::new();
    for (installation, path) in &installations {
        let primary = by_path[path];
        assert!(primary.recommended, "{installation}: {path}");
        assert!(
            groups.insert(&primary.installation_id),
            "{installation} merged with another game"
        );
    }
    for [path, kind, installation, role] in executables {
        let candidate = by_path[path];
        assert_eq!(
            candidate.kind,
            if kind == "pe" {
                ExecutableKind::WindowsPe
            } else {
                ExecutableKind::LinuxElf
            }
        );
        assert_eq!(candidate.auxiliary, role == "auxiliary", "{path}");
        if role != "auxiliary" {
            let primary = by_path[installations[installation]];
            assert_eq!(candidate.installation_id, primary.installation_id, "{path}");
            assert_eq!(candidate.recommended, role == "primary", "{path}");
        }
    }
}

fn columns<const N: usize>(line: &str) -> [&str; N] {
    line.split('\t')
        .collect::<Vec<_>>()
        .try_into()
        .expect("fixture columns")
}

fn write_header(path: &Path, kind: &str) {
    let mut bytes = [0; 256];
    match kind {
        "pe" => {
            bytes[..2].copy_from_slice(b"MZ");
            bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
            bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
        }
        "elf" => {
            bytes[..4].copy_from_slice(b"\x7fELF");
            bytes[4..6].copy_from_slice(&[2, 1]);
            bytes[16..18].copy_from_slice(&2_u16.to_le_bytes());
        }
        _ => panic!("unknown fixture format: {kind}"),
    }
    fs::create_dir_all(path.parent().expect("parent")).expect("create fixture directory");
    fs::write(path, bytes).expect("write synthetic header");
    if kind == "elf" {
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("ELF executable bit");
    }
}
