//! Read-only Steam installation, account and shortcut inventory.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use serde::Serialize;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamOverview {
    pub installations: Vec<SteamInstallation>,
    pub warnings: Vec<String>,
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

        let canonical = match fs::canonicalize(&candidate) {
            Ok(path) => path,
            Err(error) => {
                warnings.push(format!(
                    "Could not resolve Steam location {}: {error}",
                    candidate.display()
                ));
                continue;
            }
        };

        if !seen.insert(canonical.clone()) {
            continue;
        }

        let flavor = if is_flatpak_path(&canonical) {
            SteamFlavor::Flatpak
        } else {
            hinted_flavor
        };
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
        warnings,
    }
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
