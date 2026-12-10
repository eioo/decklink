//! Local identity evidence for an installation.
//!
//! These reads are bounded and local. An App ID found here is a hint, not proof
//! of ownership and not a validated product identity until PICS confirms it.

use std::fs;
use std::path::{Path, PathBuf};

use super::metadata::ExecutableMetadata;
use super::model::{Confidence, Evidence, LocalIdentity};
use super::text::fold_title;
use crate::steam::files::read_bounded;
use crate::steam::text_vdf;

const MAX_STEAM_APPID_BYTES: u64 = 4096;
const MAX_MANIFEST_BYTES: u64 = 1_048_576;
const MAX_GOG_BYTES: u64 = 262_144;
const MAX_GAME_INI_BYTES: u64 = 65_536;
const MAX_DESKTOP_BYTES: u64 = 65_536;

pub fn inspect_installation(
    root_path: &Path,
    relative_root: &str,
    installation_title: &str,
    candidate_paths: &[String],
    metadata: &[&ExecutableMetadata],
) -> LocalIdentity {
    let mut identity = LocalIdentity::default();
    let root_name = relative_root
        .rsplit('/')
        .next()
        .unwrap_or(installation_title);

    if let Some(manifest) = find_appmanifest(root_path, root_name, installation_title) {
        identity.app_id = Some(manifest.app_id);
        identity.app_id_source = Some("appmanifest".to_owned());
        identity.manifest_name = manifest.name.clone();
        identity.title = manifest.name;
        identity.title_source = Some("appmanifest".to_owned());
        identity.confidence = Confidence::High;
        identity.evidence.push(Evidence::positive(
            "identity",
            "Steam appmanifest matches the installation directory; not proof of ownership",
            8,
        ));
    }

    if let Some((app_id, source)) = find_steam_appid(root_path) {
        if identity.app_id.is_none() {
            identity.app_id = Some(app_id);
            identity.app_id_source = Some(source.clone());
            identity.confidence = Confidence::Medium;
            identity.evidence.push(Evidence::positive(
                "identity",
                "Local App ID hint found; not proof of ownership",
                4,
            ));
        } else if identity.app_id != Some(app_id) {
            identity.evidence.push(Evidence::negative(
                "identity",
                "Local App ID hint disagrees with appmanifest",
                4,
            ));
        }
    }

    if let Some(gog) = find_gog_info(root_path, installation_title) {
        identity.gog_id = Some(gog.game_id);
        if identity.title.is_none() {
            identity.title = gog.name.clone();
            identity.title_source = Some("goggame-info".to_owned());
        }
        identity.confidence = identity.confidence.max(Confidence::Medium);
        identity.evidence.push(Evidence::positive(
            "identity",
            "GOG game info matches the installation",
            5,
        ));
    }

    if let Some(game_ini) = find_game_ini_title(root_path, installation_title) {
        if identity.title.is_none() {
            identity.title = Some(game_ini);
            identity.title_source = Some("Game.ini".to_owned());
            identity.confidence = identity.confidence.max(Confidence::Low);
        }
        identity
            .evidence
            .push(Evidence::positive("identity", "Game.ini title evidence", 2));
    }

    if let Some(desktop) = find_desktop_entry(root_path, candidate_paths) {
        identity.desktop_file = Some(desktop.path);
        if identity.app_id.is_none()
            && let Some(app_id) = desktop.app_id
        {
            identity.app_id = Some(app_id);
            identity.app_id_source = Some("desktop-entry".to_owned());
            identity.confidence = identity.confidence.max(Confidence::Medium);
        }
        if identity.title.is_none() {
            identity.title = desktop.name;
            identity.title_source = Some("desktop-entry".to_owned());
            identity.confidence = identity.confidence.max(Confidence::Medium);
        }
        identity.evidence.push(Evidence::positive(
            "identity",
            "Desktop entry references this installation",
            4,
        ));
    }

    if identity.title.is_none()
        && let Some(product_name) = metadata
            .iter()
            .filter_map(|metadata| metadata.product_name.as_deref())
            .find(|name| !name.trim().is_empty())
    {
        identity.title = Some(product_name.to_owned());
        identity.title_source = Some("pe-version".to_owned());
        identity.confidence = identity.confidence.max(Confidence::Low);
        identity.evidence.push(Evidence::positive(
            "identity",
            "PE version resource product name",
            2,
        ));
    }

    identity
}

#[derive(Debug)]
struct AppManifest {
    app_id: u64,
    name: Option<String>,
}

fn find_appmanifest(
    root_path: &Path,
    root_name: &str,
    installation_title: &str,
) -> Option<AppManifest> {
    let mut current = Some(root_path);
    for _ in 0..8 {
        let directory = current?;
        let steamapps = directory.join("steamapps");
        if steamapps.is_dir()
            && let Some(manifest) =
                read_matching_manifest(&steamapps, root_name, installation_title)
        {
            return Some(manifest);
        }
        current = directory.parent();
    }
    None
}

fn read_matching_manifest(
    steamapps: &Path,
    root_name: &str,
    installation_title: &str,
) -> Option<AppManifest> {
    let entries = fs::read_dir(steamapps).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
            continue;
        }
        let Ok(bytes) = read_bounded(&entry.path(), MAX_MANIFEST_BYTES) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        let Ok(document) = text_vdf::parse_document(&text) else {
            continue;
        };
        let Some(app_state) = document.get_object_ignore_ascii_case("AppState") else {
            continue;
        };
        let Some(app_id) = app_state
            .get_string_ignore_ascii_case("appid")
            .and_then(|value| value.trim().parse::<u64>().ok())
        else {
            continue;
        };
        let installdir = app_state.get_string_ignore_ascii_case("installdir");
        let manifest_name = app_state
            .get_string_ignore_ascii_case("name")
            .map(str::to_owned);
        let directory_matches = installdir.is_some_and(|value| {
            value.eq_ignore_ascii_case(root_name) || value.eq_ignore_ascii_case(installation_title)
        });
        let name_matches = manifest_name.as_deref().is_some_and(|value| {
            // Deliberately the plain fold: this compares the manifest name
            // verbatim against an installation title that is already cleaned.
            // Using the decoration-stripping fold here would be a behavior
            // change (see Q14 additional findings).
            fold_title(value) == fold_title(installation_title)
                || fold_title(value) == fold_title(root_name)
        });
        if directory_matches || name_matches {
            return Some(AppManifest {
                app_id,
                name: manifest_name,
            });
        }
    }
    None
}

fn find_steam_appid(root_path: &Path) -> Option<(u64, String)> {
    let mut current = Some(root_path);
    for _ in 0..4 {
        let directory = current?;
        let path = directory.join("steam_appid.txt");
        if path.is_file()
            && let Ok(bytes) = read_bounded(&path, MAX_STEAM_APPID_BYTES)
            && let Ok(text) = String::from_utf8(bytes)
            && let Some(app_id) = text
                .lines()
                .next()
                .map(str::trim)
                .and_then(|value| value.parse::<u64>().ok())
        {
            return Some((app_id, "steam_appid.txt".to_owned()));
        }
        current = directory.parent();
    }
    None
}

#[derive(Debug)]
struct GogInfo {
    game_id: String,
    name: Option<String>,
}

fn find_gog_info(root_path: &Path, installation_title: &str) -> Option<GogInfo> {
    let entries = fs::read_dir(root_path).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !lower.starts_with("goggame-") || !lower.ends_with(".info") {
            continue;
        }
        let Ok(bytes) = read_bounded(&entry.path(), MAX_GOG_BYTES) else {
            continue;
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        let game_id = value
            .get("gameId")
            .and_then(json_string)
            .or_else(|| value.get("rootGameId").and_then(json_string))?;
        let name = value.get("name").and_then(json_string);
        let matches = name.as_deref().is_none_or(|name| {
            fold_title(name) == fold_title(installation_title)
                || fold_title(name).contains(&fold_title(installation_title))
        });
        if matches {
            return Some(GogInfo { game_id, name });
        }
    }
    None
}

fn json_string(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_u64().map(|value| value.to_string()))
}

fn find_game_ini_title(root_path: &Path, installation_title: &str) -> Option<String> {
    let path = root_path.join("Game.ini");
    if !path.is_file() {
        return None;
    }
    let bytes = read_bounded(&path, MAX_GAME_INI_BYTES).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let mut title = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        if matches!(
            key.as_str(),
            "title" | "name" | "gamename" | "game_name" | "productname"
        ) {
            let value = value.trim().trim_matches('"').trim();
            if !value.is_empty() {
                title = Some(value.to_owned());
            }
        }
    }
    title.filter(|value| {
        fold_title(value) == fold_title(installation_title)
            || fold_title(installation_title).contains(&fold_title(value))
    })
}

#[derive(Debug)]
struct DesktopEntry {
    path: String,
    name: Option<String>,
    app_id: Option<u64>,
}

fn find_desktop_entry(root_path: &Path, candidate_paths: &[String]) -> Option<DesktopEntry> {
    let executable_names: Vec<String> = candidate_paths
        .iter()
        .filter_map(|path| path.rsplit('/').next())
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let mut directories = Vec::new();
    let mut current = Some(root_path);
    for _ in 0..3 {
        let Some(directory) = current else {
            break;
        };
        directories.push(directory.to_owned());
        current = directory.parent();
    }
    if let Some(data_home) = std::env::var_os("XDG_DATA_HOME") {
        directories.push(PathBuf::from(data_home).join("applications"));
    } else if let Some(home) = std::env::var_os("HOME") {
        directories.push(PathBuf::from(home).join(".local/share/applications"));
    }

    for directory in directories {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(bytes) = read_bounded(&path, MAX_DESKTOP_BYTES) else {
                continue;
            };
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let parsed = parse_desktop_entry(&text);
            let references_candidate = parsed.exec.as_deref().is_some_and(|exec| {
                let exec = exec.to_ascii_lowercase();
                executable_names.iter().any(|name| exec.contains(name))
            });
            if references_candidate {
                return Some(DesktopEntry {
                    path: path.to_string_lossy().into_owned(),
                    name: parsed.name,
                    app_id: parsed.app_id,
                });
            }
        }
    }
    None
}

#[derive(Debug, Default)]
struct ParsedDesktopEntry {
    name: Option<String>,
    exec: Option<String>,
    app_id: Option<u64>,
}

fn parse_desktop_entry(text: &str) -> ParsedDesktopEntry {
    let mut parsed = ParsedDesktopEntry::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Name" if !value.is_empty() => parsed.name = Some(value.to_owned()),
            "Exec" if !value.is_empty() => parsed.exec = Some(value.to_owned()),
            "X-Steam-AppID" => parsed.app_id = value.parse().ok(),
            _ => {}
        }
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn reads_appmanifest_and_steam_appid_without_claiming_ownership() {
        let directory = TempDir::new().expect("temp directory");
        let steamapps = directory.path().join("steamapps");
        let game = steamapps.join("common/Aster");
        fs::create_dir_all(&game).expect("game directory");
        fs::write(
            steamapps.join("appmanifest_1145360.acf"),
            r#"
"AppState"
{
    "appid" "1145360"
    "name" "Aster"
    "installdir" "Aster"
}
"#,
        )
        .expect("manifest");
        fs::write(game.join("steam_appid.txt"), b"1145360\n").expect("app id hint");

        let identity = inspect_installation(
            &game,
            "steamapps/common/Aster",
            "Aster",
            &["Aster.exe".to_owned()],
            &[],
        );

        assert_eq!(identity.app_id, Some(1145360));
        assert_eq!(identity.title.as_deref(), Some("Aster"));
        assert_eq!(identity.confidence, Confidence::High);
        assert!(
            identity
                .evidence
                .iter()
                .any(|evidence| { evidence.detail.contains("not proof of ownership") })
        );
    }

    #[test]
    fn reads_gog_info_game_ini_and_desktop_entries() {
        let directory = TempDir::new().expect("temp directory");
        let game = directory.path().join("Game");
        fs::create_dir_all(&game).expect("game directory");
        fs::write(
            game.join("goggame-123.info"),
            r#"{"gameId":"123","name":"Fixture Game"}"#,
        )
        .expect("gog info");
        fs::write(game.join("Game.ini"), b"Title=Fixture Game\n").expect("Game.ini");
        fs::write(
            game.join("fixture.desktop"),
            b"[Desktop Entry]\nName=Fixture Game\nExec=/games/Game/Game.exe\nX-Steam-AppID=42\n",
        )
        .expect("desktop entry");

        let identity = inspect_installation(
            &game,
            "Game",
            "Fixture Game",
            &["Game/Game.exe".to_owned()],
            &[],
        );

        assert_eq!(identity.gog_id.as_deref(), Some("123"));
        assert_eq!(identity.app_id, Some(42));
        assert!(identity.desktop_file.is_some());
        assert!(identity.confidence >= Confidence::Medium);
    }

    #[test]
    fn ignores_an_appmanifest_for_a_different_installation() {
        let directory = TempDir::new().expect("temp directory");
        let steamapps = directory.path().join("steamapps");
        let game = steamapps.join("common/Game");
        fs::create_dir_all(&game).expect("game directory");
        fs::write(
            steamapps.join("appmanifest_999.acf"),
            r#""AppState" { "appid" "999" "name" "Other Game" "installdir" "Other Game" }"#,
        )
        .expect("manifest");

        let identity = inspect_installation(&game, "steamapps/common/Game", "Game", &[], &[]);
        assert_eq!(identity.app_id, None);
    }
}
