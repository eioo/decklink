//! Read-only Steam installation, account and shortcut inventory.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::files::read_bounded;
use super::login_users::parse_login_users;
use super::shortcuts::read_shortcuts;

const MAX_LOGIN_USERS_BYTES: u64 = 1_048_576;
const MAX_SHORTCUTS_BYTES: u64 = 16_777_216;

const CANDIDATE_ROOTS: [(&str, SteamFlavor); 5] = [
    (".steam/steam", SteamFlavor::Native),
    (".local/share/Steam", SteamFlavor::Native),
    (".steam/root", SteamFlavor::Native),
    (
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        SteamFlavor::Flatpak,
    ),
    (
        ".var/app/com.valvesoftware.Steam/.steam/steam",
        SteamFlavor::Flatpak,
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SteamFlavor {
    Native,
    Flatpak,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAccount {
    pub id: String,
    pub label: String,
    pub shortcut_count: Option<usize>,
    pub read_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamInstallation {
    /// Stable identifier for this detected installation. Currently the
    /// canonical root path; future commands re-check it against detection.
    pub id: String,
    pub path: String,
    pub flavor: SteamFlavor,
    pub accounts: Vec<SteamAccount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamTargetSelection {
    pub installation_id: String,
    pub account_id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamOverview {
    pub installations: Vec<SteamInstallation>,
    pub selected: Option<SteamTargetSelection>,
    pub warnings: Vec<String>,
}

/// One existing non-Steam shortcut read from the selected account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamShortcut {
    pub app_id: u32,
    pub app_name: String,
    pub executable: String,
    pub start_dir: String,
    pub launch_options: String,
}

/// Detects common native and Flatpak Steam roots under `home`. Every account is
/// read independently so one corrupt shortcut file does not hide the rest.
pub fn detect_overview(home: &Path) -> SteamOverview {
    let mut warnings = Vec::new();
    let mut installations = Vec::new();
    let mut seen = HashSet::new();

    for (relative, hinted_flavor) in CANDIDATE_ROOTS {
        let candidate = home.join(relative);
        if !candidate.is_dir() {
            continue;
        }

        let resolved = match canonical_installation(&candidate, hinted_flavor) {
            Ok(resolved) => resolved,
            Err(error) => {
                warnings.push(format!(
                    "Could not resolve Steam location {}: {error}",
                    candidate.display()
                ));
                continue;
            }
        };
        let (canonical, flavor) = resolved;
        if !seen.insert(canonical.clone()) {
            continue;
        }
        let (accounts, mut account_warnings) = read_accounts(&canonical);
        warnings.append(&mut account_warnings);

        installations.push(SteamInstallation {
            id: canonical.to_string_lossy().into_owned(),
            path: canonical.to_string_lossy().into_owned(),
            flavor,
            accounts,
        });
    }

    installations.sort_by(|left, right| left.path.cmp(&right.path));
    if installations.is_empty() {
        warnings.push("No Steam installation found in the usual locations.".to_owned());
    }

    SteamOverview {
        installations,
        selected: None,
        warnings,
    }
}

impl SteamOverview {
    pub fn with_selected(mut self, selected: Option<SteamTargetSelection>) -> Self {
        self.selected = selected;
        self
    }
}

/// Detected installation roots under `home`, canonicalised and deduplicated the
/// same way as [`detect_overview`], but without reading login labels or any
/// account's shortcut file. For callers that only need the directory layout.
pub(crate) fn installation_roots(home: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    for (relative, hinted_flavor) in CANDIDATE_ROOTS {
        let candidate = home.join(relative);
        if !candidate.is_dir() {
            continue;
        }
        let Ok((canonical, _)) = canonical_installation(&candidate, hinted_flavor) else {
            continue;
        };
        if seen.insert(canonical.clone()) {
            roots.push(canonical);
        }
    }

    roots.sort();
    roots
}

fn canonical_installation(
    candidate: &Path,
    hinted_flavor: SteamFlavor,
) -> std::io::Result<(PathBuf, SteamFlavor)> {
    let canonical = fs::canonicalize(candidate)?;
    let flavor = if is_flatpak_path(&canonical) {
        SteamFlavor::Flatpak
    } else {
        hinted_flavor
    };
    Ok((canonical, flavor))
}

/// Resolves the selected account's shortcut path by re-checking that both
/// identifiers still exist in the detected Steam directory layout. Unlike
/// [`detect_overview`] it does not read login labels or parse any account's
/// shortcuts, so a library read never walks the whole Steam tree.
fn resolve_installation_root(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<PathBuf, String> {
    installation_roots(home)
        .into_iter()
        .find(|path| path.to_string_lossy() == selection.installation_id)
        .ok_or_else(|| "The selected Steam installation is no longer available.".to_owned())
}

fn resolve_target_path(home: &Path, selection: &SteamTargetSelection) -> Result<PathBuf, String> {
    let installation = resolve_installation_root(home, selection)?;
    let account = account_directory(&installation, &selection.account_id)
        .ok_or_else(|| "The selected Steam account is no longer available.".to_owned())?;

    Ok(account.join("config").join("shortcuts.vdf"))
}

/// Resolves the selected installation's root `config/config.vdf`, where Steam
/// stores forced compatibility mappings shared across its accounts.
pub fn config_path_for_target(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<PathBuf, String> {
    let installation = resolve_installation_root(home, selection)?;
    let config = installation.join("config");
    if !config.is_dir() {
        return Err(format!(
            "The selected Steam installation's config directory is missing: {}",
            config.display()
        ));
    }
    Ok(config.join("config.vdf"))
}

/// Mirrors the account discovery rules in [`read_accounts`] for one id: a
/// `userdata` directory entry, a real directory, and a non-zero numeric id.
fn account_directory(installation: &Path, account_id: &str) -> Option<PathBuf> {
    let account_number = account_id.parse::<u32>().ok()?;
    if account_number == 0 {
        return None;
    }

    let entries = fs::read_dir(installation.join("userdata")).ok()?;
    for entry in entries.flatten() {
        if entry.file_name().to_str() != Some(account_id) {
            continue;
        }
        return entry
            .file_type()
            .ok()
            .filter(|file_type| file_type.is_dir())
            .map(|_| entry.path());
    }

    None
}

/// Reads the selected account's `shortcuts.vdf` after re-checking that both
/// identifiers still exist in the detected Steam layout. The path is never
/// accepted directly from the webview.
pub fn shortcuts_path_for_target(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<PathBuf, String> {
    let path = resolve_target_path(home, selection)?;
    let (_, read_error) = read_shortcut_count(&path);
    if let Some(error) = read_error {
        return Err(error);
    }

    Ok(path)
}

pub fn read_shortcuts_for_target(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<Vec<SteamShortcut>, String> {
    let path = resolve_target_path(home, selection)?;
    let bytes = match read_bounded(&path, MAX_SHORTCUTS_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "Could not read shortcuts for the selected Steam account: {error}"
            ));
        }
    };
    let shortcuts = read_shortcuts(&bytes)
        .map_err(|error| format!("Could not parse the selected account's shortcuts: {error}"))?;

    Ok(shortcuts
        .into_iter()
        .map(|shortcut| {
            let executable = shortcut.executable_path().to_owned();
            SteamShortcut {
                app_id: shortcut
                    .app_id
                    .unwrap_or_else(|| shortcut.recalculated_app_id()),
                app_name: shortcut.app_name,
                executable,
                start_dir: shortcut.start_dir,
                launch_options: shortcut.launch_options,
            }
        })
        .collect())
}

fn is_flatpak_path(path: &Path) -> bool {
    path.to_string_lossy()
        .contains(".var/app/com.valvesoftware.Steam")
}

fn read_accounts(root: &Path) -> (Vec<SteamAccount>, Vec<String>) {
    let mut warnings = Vec::new();
    let labels = read_login_user_labels(root, &mut warnings);
    let userdata = root.join("userdata");

    let entries = match fs::read_dir(&userdata) {
        Ok(entries) => entries,
        Err(error) => {
            warnings.push(format!(
                "Could not read Steam userdata at {}: {error}",
                userdata.display()
            ));
            return (Vec::new(), warnings);
        }
    };

    let mut accounts = Vec::new();

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                warnings.push(format!(
                    "Could not read an entry in {}: {error}",
                    userdata.display()
                ));
                continue;
            }
        };

        let is_directory = match entry.file_type() {
            Ok(file_type) => file_type.is_dir(),
            Err(error) => {
                warnings.push(format!(
                    "Could not inspect {}: {error}",
                    entry.path().display()
                ));
                continue;
            }
        };
        if !is_directory {
            continue;
        }

        let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Ok(account_number) = id.parse::<u32>() else {
            continue;
        };
        if account_number == 0 {
            continue;
        }

        let shortcuts_path = entry.path().join("config").join("shortcuts.vdf");
        let (shortcut_count, read_error) = read_shortcut_count(&shortcuts_path);
        let label = labels
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("Account {id}"));

        accounts.push(SteamAccount {
            id,
            label,
            shortcut_count,
            read_error,
        });
    }

    accounts.sort_by_key(|account| account.id.parse::<u32>().unwrap_or(u32::MAX));
    if accounts.is_empty() {
        warnings.push(format!(
            "No Steam accounts found in {}.",
            userdata.display()
        ));
    }

    (accounts, warnings)
}

fn read_login_user_labels(root: &Path, warnings: &mut Vec<String>) -> BTreeMap<String, String> {
    let path = root.join("config").join("loginusers.vdf");
    let bytes = match read_bounded(&path, MAX_LOGIN_USERS_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return BTreeMap::new();
        }
        Err(error) => {
            warnings.push(format!(
                "Could not read Steam account labels at {}: {error}",
                path.display()
            ));
            return BTreeMap::new();
        }
    };

    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            warnings.push(format!(
                "Steam account labels at {} are not valid UTF-8.",
                path.display()
            ));
            return BTreeMap::new();
        }
    };

    match parse_login_users(&text) {
        Ok(users) => users
            .into_iter()
            .map(|user| (user.account_id, user.label))
            .collect(),
        Err(error) => {
            warnings.push(format!(
                "Could not parse Steam account labels at {}: {error}",
                path.display()
            ));
            BTreeMap::new()
        }
    }
}

fn read_shortcut_count(path: &Path) -> (Option<usize>, Option<String>) {
    let bytes = match read_bounded(path, MAX_SHORTCUTS_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (Some(0), None);
        }
        Err(error) => {
            return (
                None,
                Some(format!(
                    "Could not read shortcuts file at {}: {error}",
                    path.display()
                )),
            );
        }
    };

    match read_shortcuts(&bytes) {
        Ok(shortcuts) => (Some(shortcuts.len()), None),
        Err(error) => (
            None,
            Some(format!(
                "Could not parse shortcuts file at {}: {error}",
                path.display()
            )),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    const SHORTCUTS_FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/steam/shortcuts.vdf");
    const LOGIN_USERS_FIXTURE: &str = include_str!("../../tests/fixtures/steam/loginusers.vdf");

    fn write_login_users(root: &Path, contents: &str) {
        let config = root.join("config");
        fs::create_dir_all(&config).expect("config directory");
        fs::write(config.join("loginusers.vdf"), contents).expect("login users");
    }

    fn write_shortcuts(root: &Path, account_id: &str, contents: &[u8]) {
        let config = root.join("userdata").join(account_id).join("config");
        fs::create_dir_all(&config).expect("userdata config directory");
        fs::write(config.join("shortcuts.vdf"), contents).expect("shortcuts file");
    }

    fn native_root(home: &Path) -> PathBuf {
        home.join(".local/share/Steam")
    }

    #[test]
    fn detects_native_steam_accounts_and_shortcut_counts() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_login_users(&root, LOGIN_USERS_FIXTURE);
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        fs::create_dir_all(root.join("userdata/0/config")).expect("anonymous account");
        fs::create_dir_all(root.join("userdata/not-an-account/config")).expect("invalid account");

        let overview = detect_overview(home.path());

        assert_eq!(overview.installations.len(), 1);
        let installation = &overview.installations[0];
        assert_eq!(installation.flavor, SteamFlavor::Native);
        assert_eq!(installation.accounts.len(), 1);

        let account = &installation.accounts[0];
        assert_eq!(account.id, "1");
        assert_eq!(account.label, "Fixture Player");
        assert_eq!(account.shortcut_count, Some(3));
        assert_eq!(account.read_error, None);
        assert!(overview.warnings.is_empty());

        let json = serde_json::to_value(&overview).expect("overview should serialize");
        assert_eq!(json["installations"][0]["flavor"], "native");
        assert_eq!(json["installations"][0]["accounts"][0]["shortcutCount"], 3);
        assert!(json["installations"][0]["accounts"][0]["readError"].is_null());
    }

    #[test]
    fn reads_shortcuts_for_the_selected_account() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        let overview = detect_overview(home.path());
        let selection = SteamTargetSelection {
            installation_id: overview.installations[0].id.clone(),
            account_id: "1".to_owned(),
            label: "Fixture Player".to_owned(),
        };

        let shortcuts =
            read_shortcuts_for_target(home.path(), &selection).expect("selected shortcuts");

        assert_eq!(shortcuts.len(), 3);
        assert_eq!(shortcuts[0].app_name, "Synthetic Linux Game");
        assert_eq!(
            shortcuts[0].executable,
            "/home/deck/Games/Synthetic Linux Game/game"
        );
        assert!(shortcuts[0].app_id > 0);
    }

    #[test]
    fn rejects_a_selected_account_that_is_not_detected() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        let overview = detect_overview(home.path());
        let selection = SteamTargetSelection {
            installation_id: overview.installations[0].id.clone(),
            account_id: "2".to_owned(),
            label: "Missing".to_owned(),
        };

        assert!(
            read_shortcuts_for_target(home.path(), &selection)
                .expect_err("missing account")
                .contains("no longer available")
        );
    }

    #[test]
    fn resolves_the_selected_account_without_parsing_other_accounts() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        write_shortcuts(&root, "2", b"not a shortcuts file");
        let installation_id = fs::canonicalize(&root)
            .expect("canonical root")
            .to_string_lossy()
            .into_owned();
        let selection = SteamTargetSelection {
            installation_id,
            account_id: "1".to_owned(),
            label: "Fixture Player".to_owned(),
        };

        let path = shortcuts_path_for_target(home.path(), &selection).expect("selected target");
        assert!(path.ends_with("userdata/1/config/shortcuts.vdf"));

        let shortcuts =
            read_shortcuts_for_target(home.path(), &selection).expect("selected shortcuts");
        assert_eq!(shortcuts.len(), 3);
        assert_eq!(shortcuts[0].app_name, "Synthetic Linux Game");
    }

    #[test]
    fn rejects_a_missing_installation_with_the_existing_error() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        let selection = SteamTargetSelection {
            installation_id: home.path().join("elsewhere").to_string_lossy().into_owned(),
            account_id: "1".to_owned(),
            label: "Missing".to_owned(),
        };

        assert_eq!(
            shortcuts_path_for_target(home.path(), &selection).expect_err("missing installation"),
            "The selected Steam installation is no longer available."
        );
    }

    #[test]
    fn rejects_a_missing_account_with_the_existing_error() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);
        let selection = SteamTargetSelection {
            installation_id: fs::canonicalize(&root)
                .expect("canonical root")
                .to_string_lossy()
                .into_owned(),
            account_id: "2".to_owned(),
            label: "Missing".to_owned(),
        };

        assert_eq!(
            shortcuts_path_for_target(home.path(), &selection).expect_err("missing account"),
            "The selected Steam account is no longer available."
        );
    }

    #[test]
    fn keeps_each_target_functions_error_copy() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", b"not a shortcuts file");
        let selection = SteamTargetSelection {
            installation_id: fs::canonicalize(&root)
                .expect("canonical root")
                .to_string_lossy()
                .into_owned(),
            account_id: "1".to_owned(),
            label: "Corrupt".to_owned(),
        };

        let path_error =
            shortcuts_path_for_target(home.path(), &selection).expect_err("unreadable target");
        assert!(path_error.contains("Could not parse shortcuts file at"));

        let read_error =
            read_shortcuts_for_target(home.path(), &selection).expect_err("unreadable shortcuts");
        assert!(
            read_error.contains("Could not parse the selected account's shortcuts:"),
            "{read_error}"
        );
    }

    #[test]
    fn reads_an_absent_selected_shortcuts_file_as_empty() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        fs::create_dir_all(root.join("userdata/1/config")).expect("account config");
        let selection = SteamTargetSelection {
            installation_id: fs::canonicalize(&root)
                .expect("canonical root")
                .to_string_lossy()
                .into_owned(),
            account_id: "1".to_owned(),
            label: "Empty".to_owned(),
        };

        assert!(
            shortcuts_path_for_target(home.path(), &selection).is_ok(),
            "an absent shortcuts file is a valid empty target"
        );
        assert!(
            read_shortcuts_for_target(home.path(), &selection)
                .expect("empty shortcuts")
                .is_empty()
        );
    }

    #[test]
    fn detects_flatpak_steam_and_missing_shortcut_files() {
        let home = TempDir::new().expect("temp home");
        let root = home
            .path()
            .join(".var/app/com.valvesoftware.Steam/.local/share/Steam");
        fs::create_dir_all(root.join("userdata/2/config")).expect("account config");

        let overview = detect_overview(home.path());

        assert_eq!(overview.installations.len(), 1);
        let installation = &overview.installations[0];
        assert_eq!(installation.flavor, SteamFlavor::Flatpak);
        assert_eq!(installation.accounts[0].label, "Account 2");
        assert_eq!(installation.accounts[0].shortcut_count, Some(0));
        assert_eq!(installation.accounts[0].read_error, None);
    }

    #[test]
    fn reports_corrupt_shortcuts_without_hiding_the_account() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_shortcuts(&root, "1", b"not a shortcuts file");

        let overview = detect_overview(home.path());
        let account = &overview.installations[0].accounts[0];

        assert_eq!(account.id, "1");
        assert_eq!(account.shortcut_count, None);
        assert!(
            account
                .read_error
                .as_deref()
                .is_some_and(|error| error.contains("Could not parse shortcuts file"))
        );
    }

    #[test]
    fn reports_malformed_login_users_and_keeps_account_ids() {
        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        write_login_users(&root, "\"users\" {");
        write_shortcuts(&root, "1", SHORTCUTS_FIXTURE);

        let overview = detect_overview(home.path());
        let account = &overview.installations[0].accounts[0];

        assert_eq!(account.label, "Account 1");
        assert_eq!(account.shortcut_count, Some(3));
        assert!(
            overview
                .warnings
                .iter()
                .any(|warning| warning.contains("Could not parse Steam account labels"))
        );
    }

    #[test]
    fn reports_no_installation_when_no_known_root_exists() {
        let home = TempDir::new().expect("temp home");
        let overview = detect_overview(home.path());

        assert!(overview.installations.is_empty());
        assert!(
            overview
                .warnings
                .iter()
                .any(|warning| warning.contains("No Steam installation found"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn deduplicates_symlinked_steam_roots() {
        use std::os::unix::fs::symlink;

        let home = TempDir::new().expect("temp home");
        let root = native_root(home.path());
        fs::create_dir_all(root.join("userdata/1/config")).expect("account config");
        fs::create_dir_all(home.path().join(".steam")).expect(".steam directory");
        symlink(&root, home.path().join(".steam/steam")).expect("steam symlink");

        let overview = detect_overview(home.path());

        assert_eq!(overview.installations.len(), 1);
        assert_eq!(overview.installations[0].accounts.len(), 1);
    }
}
