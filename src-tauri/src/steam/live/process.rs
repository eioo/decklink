//! Conservative Steam process and debug-flag detection.
//!
//! Process checks only ever observe. Explicit, user-confirmed signalling lives
//! in `steam::lifecycle`; this module only exposes the verified Steam PIDs.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_PID_BYTES: u64 = 64;

const DEBUG_FLAG_ROOTS: [&str; 5] = [
    ".steam/steam",
    ".local/share/Steam",
    ".steam/root",
    ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ".var/app/com.valvesoftware.Steam/.steam/steam",
];

pub fn steam_is_running(home: &Path) -> bool {
    for path in pid_files(home) {
        if pid_file_is_alive(&path) {
            return true;
        }
    }

    process_table_has_steam()
}

/// Steam processes observed through pid files or the process table.
///
/// The lifecycle command only signals these PIDs after re-checking that each
/// process is still named `steam`.
pub(crate) fn running_steam_pids(home: &Path) -> Vec<u32> {
    let mut pids = Vec::new();
    for path in pid_files(home) {
        let Some(pid) = read_pid(&path) else {
            continue;
        };
        if process_is_steam(pid) {
            pids.push(pid);
        }
    }
    pids.extend(process_table_steam_pids());
    pids.sort_unstable();
    pids.dedup();
    pids
}

pub fn debugging_flag_present(home: &Path) -> bool {
    DEBUG_FLAG_ROOTS.iter().any(|relative| {
        home.join(relative)
            .join(".cef-enable-remote-debugging")
            .is_file()
    })
}

fn pid_files(home: &Path) -> Vec<PathBuf> {
    let mut paths = vec![
        home.join(".steam/steam.pid"),
        home.join(".local/share/Steam/steam.pid"),
        home.join(".steam/root/steam.pid"),
        home.join(".var/app/com.valvesoftware.Steam/.steam/steam.pid"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steam.pid"),
    ];

    paths.dedup();
    paths
}

fn pid_file_is_alive(path: &Path) -> bool {
    read_pid(path).is_some_and(|pid| Path::new("/proc").join(pid.to_string()).is_dir())
}

fn read_pid(path: &Path) -> Option<u32> {
    let file = File::open(path).ok()?;
    let mut text = String::new();
    file.take(MAX_PID_BYTES).read_to_string(&mut text).ok()?;
    text.trim().parse::<u32>().ok().filter(|pid| *pid > 0)
}

fn process_is_steam(pid: u32) -> bool {
    let Ok(bytes) = fs::read(Path::new("/proc").join(pid.to_string()).join("comm")) else {
        return false;
    };
    bytes.strip_suffix(b"\n").unwrap_or(&bytes) == b"steam"
}

fn process_table_has_steam() -> bool {
    !process_table_steam_pids().is_empty()
}

fn process_table_steam_pids() -> Vec<u32> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };

    let mut pids = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|value| value.parse::<u32>().ok()) else {
            continue;
        };
        if process_is_steam(pid) {
            pids.push(pid);
        }
    }
    pids
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use tempfile::NamedTempFile;

    use super::*;

    #[test]
    fn reads_a_live_pid_file() {
        let mut file = NamedTempFile::new().expect("temp pid file");
        write!(file, "{}", std::process::id()).expect("write pid");

        assert!(pid_file_is_alive(file.path()));
    }

    #[test]
    fn ignores_a_missing_or_invalid_pid_file() {
        assert!(!pid_file_is_alive(Path::new("/does/not/exist/steam.pid")));

        let mut file = NamedTempFile::new().expect("temp pid file");
        file.write_all(b"not-a-pid").expect("write fixture");
        assert!(!pid_file_is_alive(file.path()));
    }

    #[test]
    fn detects_the_debug_flag_in_a_known_root() {
        let home = tempfile::TempDir::new().expect("temp home");
        let root = home.path().join(".local/share/Steam");
        fs::create_dir_all(&root).expect("root");
        fs::write(root.join(".cef-enable-remote-debugging"), b"").expect("flag");

        assert!(debugging_flag_present(home.path()));
    }
}
