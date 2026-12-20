//! Shared fixtures for the split offline-import test modules.

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::steam::targets::{SteamTargetSelection, detect_overview};

use super::model::OfflineShortcutDraft;

pub const FIXTURE: &[u8] = include_bytes!("../../../tests/fixtures/steam/shortcuts.vdf");
pub const CONFIG_FIXTURE: &[u8] = include_bytes!("../../../tests/fixtures/steam/config.vdf");

pub fn write_pe(path: &Path) {
    let mut bytes = vec![0_u8; 256];
    bytes[0..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    fs::write(path, bytes).expect("PE fixture");
}

pub fn setup() -> (
    TempDir,
    TempDir,
    SteamTargetSelection,
    PathBuf,
    OfflineShortcutDraft,
) {
    let home = TempDir::new().expect("home");
    let backups = TempDir::new().expect("backups");
    let root = home.path().join(".local/share/Steam");
    let config = root.join("userdata/1/config");
    fs::create_dir_all(&config).expect("config");
    fs::write(config.join("shortcuts.vdf"), FIXTURE).expect("shortcuts fixture");
    let steam_config = root.join("config");
    fs::create_dir_all(&steam_config).expect("steam config");
    fs::write(steam_config.join("config.vdf"), CONFIG_FIXTURE).expect("config fixture");

    let games = home.path().join("games/Offline Game");
    fs::create_dir_all(&games).expect("game directory");
    let executable = games.join("Offline Game.exe");
    write_pe(&executable);

    let overview = detect_overview(home.path());
    let selection = SteamTargetSelection {
        installation_id: overview.installations[0].id.clone(),
        account_id: "1".to_owned(),
        label: "Fixture Player".to_owned(),
    };
    let draft = OfflineShortcutDraft {
        name: "Offline Game".to_owned(),
        executable: executable.to_string_lossy().into_owned(),
        start_dir: games.to_string_lossy().into_owned(),
        launch_options: "-windowed".to_owned(),
        compatibility_tool: String::new(),
        candidate_id: String::new(),
        update_existing: false,
    };
    (home, backups, selection, games, draft)
}
