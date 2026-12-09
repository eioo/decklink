//! Executable role, engine and title evidence.
//!
//! These are heuristics over names and paths. They never execute a file and
//! never delete a candidate.

use std::path::Path;

use super::model::{Engine, Evidence, ExecutableRole};

const RUNTIME_NAMES: &[&str] = &[
    "java",
    "javaw",
    "javacpl",
    "keytool",
    "javaws",
    "jp2launcher",
    "jjs",
    "pack200",
    "unpack200",
    "python",
    "pythonw",
    "zsync",
    "zsyncmake",
    "unrealcefsubprocess",
    "sysbootup",
    "coopdx_updater",
];

const CRASH_NAMES: &[&str] = &[
    "unitycrashhandler32",
    "unitycrashhandler64",
    "crashpad_handler",
    "crashreportclient",
];

const UNINSTALL_NAMES: &[&str] = &["unins000", "uninstall"];

const INSTALLER_TOKENS: &[&str] = &[
    "setup",
    "installer",
    "redist",
    "vcredist",
    "vc_redist",
    "dxsetup",
    "dxwebsetup",
    "prereq",
    "physx",
    "uplayinstaller",
    "gameexplorerinstaller",
];

const MODDING_NAMES: &[&str] = &["cpp2il", "monomod"];

const EDITOR_NAMES: &[&str] = &[
    "octodadeditor",
    "hd_maker",
    "h3maped",
    "h3hota_maped",
    "h3hota_cmped",
    "h3hota_tmpled",
    "h3ccmped",
    "music map creator",
    "music map player",
];

const UPDATER_NAMES: &[&str] = &["hd3_update", "updater", "update"];

const ALTERNATIVE_EDITION_NAMES: &[&str] = &["h3hota", "h3hota hd", "hd_launcher", "hota_launcher"];

/// Classifies an executable using only its relative path and installation root.
pub fn classify_role(
    relative_path: &str,
    installation_root: &str,
) -> (ExecutableRole, Vec<Evidence>) {
    let path = Path::new(relative_path);
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(relative_path);
    let stem = path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(file_name);
    let stem_lower = stem.to_ascii_lowercase();
    let path_lower = relative_path.to_ascii_lowercase();
    let root_lower = installation_root.to_ascii_lowercase();
    let mut evidence = Vec::new();

    if CRASH_NAMES.iter().any(|name| stem_lower == *name) {
        evidence.push(Evidence::negative(
            "name",
            "Executable is a known crash reporter",
            8,
        ));
        return (ExecutableRole::CrashReporter, evidence);
    }

    if UNINSTALL_NAMES.iter().any(|name| stem_lower == *name) {
        evidence.push(Evidence::negative(
            "name",
            "Executable is a known uninstaller",
            8,
        ));
        return (ExecutableRole::Uninstaller, evidence);
    }

    if is_runtime_path(&path_lower, &stem_lower) {
        evidence.push(Evidence::negative(
            "layout",
            "Executable is inside a bundled language/runtime directory",
            8,
        ));
        return (ExecutableRole::Runtime, evidence);
    }

    if MODDING_NAMES.iter().any(|name| stem_lower == *name) {
        evidence.push(Evidence::negative(
            "name",
            "Executable is a known modding/runtime tool",
            7,
        ));
        return (ExecutableRole::ModdingTool, evidence);
    }

    if EDITOR_NAMES.iter().any(|name| stem_lower == *name) {
        evidence.push(Evidence::negative(
            "name",
            "Executable is a known editor or game utility",
            6,
        ));
        return (ExecutableRole::Editor, evidence);
    }

    if UPDATER_NAMES.iter().any(|name| stem_lower == *name) || stem_lower.ends_with("_update") {
        evidence.push(Evidence::negative("name", "Executable is an updater", 7));
        return (ExecutableRole::Updater, evidence);
    }

    if INSTALLER_TOKENS
        .iter()
        .any(|token| path_lower.contains(token))
    {
        evidence.push(Evidence::negative(
            "path",
            "Path contains installer, prerequisite or redistributable evidence",
            8,
        ));
        return (ExecutableRole::Installer, evidence);
    }

    if path_lower.contains(".setup-temp") {
        evidence.push(Evidence::negative(
            "layout",
            "Executable is inside a setup temporary directory",
            6,
        ));
        return (ExecutableRole::Installer, evidence);
    }

    if path_lower.contains("steamclient_loader") || stem_lower == "handler" {
        evidence.push(Evidence::negative(
            "name",
            "Executable is an ambiguous loader or runtime helper; review manually",
            2,
        ));
        return (ExecutableRole::Unknown, evidence);
    }

    if is_alternative_edition(&stem_lower, &path_lower, &root_lower) {
        evidence.push(Evidence::positive(
            "name",
            "Executable appears to be a playable edition or expansion",
            4,
        ));
        return (ExecutableRole::AlternativeEdition, evidence);
    }

    if stem_lower.contains("launcher") || stem_lower.contains("bootstrap") {
        evidence.push(Evidence::positive(
            "name",
            "Executable name suggests a launcher",
            3,
        ));
        return (ExecutableRole::GameLauncher, evidence);
    }

    if stem_lower.ends_with("server") {
        evidence.push(Evidence::negative(
            "name",
            "Executable name suggests a dedicated server",
            6,
        ));
        return (ExecutableRole::DedicatedServer, evidence);
    }

    evidence.push(Evidence::positive(
        "kind",
        "Executable is a plausible game binary",
        2,
    ));
    (ExecutableRole::GameBinary, evidence)
}

fn is_runtime_path(path_lower: &str, stem_lower: &str) -> bool {
    if RUNTIME_NAMES.iter().any(|name| stem_lower == *name) {
        return true;
    }
    if path_lower.contains("/jre/bin/")
        || path_lower.contains("/lib/py3-windows-")
        || path_lower.contains("/lib/py3-linux-")
        || path_lower.contains("/monobleedingedge/")
        || path_lower.contains("/__pycache__/")
    {
        return true;
    }
    false
}

fn is_alternative_edition(stem_lower: &str, path_lower: &str, root_lower: &str) -> bool {
    if ALTERNATIVE_EDITION_NAMES.contains(&stem_lower) && !root_lower.contains(stem_lower) {
        return true;
    }
    // HD3 data is a separate playable edition under the Heroes 3 installation.
    path_lower.contains("/_hd3_data/") && stem_lower == "heroes3"
}

/// Detects engine evidence for one installation from all executable paths.
pub fn detect_engine(relative_paths: &[String]) -> Engine {
    let lower: Vec<String> = relative_paths
        .iter()
        .map(|path| path.to_ascii_lowercase())
        .collect();

    if lower.iter().any(|path| {
        path.contains("unitycrashhandler")
            || path.contains("/monobleedingedge/")
            || path.contains("_data/")
    }) {
        return Engine::Unity;
    }
    if lower.iter().any(|path| {
        path.contains("/binaries/win64/")
            || path.contains("/binaries/linux/")
            || path.contains("-win64-shipping")
            || path.contains("engine/extras/redist")
    }) {
        return Engine::Unreal;
    }
    if lower.iter().any(|path| {
        path.contains("/lib/py3-windows-")
            || path.contains("/lib/py3-linux-")
            || path.contains("/renpy/")
    }) {
        return Engine::RenPy;
    }
    if lower.iter().any(|path| path.contains("/jre/bin/")) {
        return Engine::Java;
    }
    if lower.iter().all(|path| !path.ends_with(".exe")) {
        return Engine::Native;
    }
    Engine::Unknown
}

/// Removes version/build/platform decoration for matching and display.
pub fn clean_title(value: &str) -> String {
    let tokens: Vec<&str> = value
        .split(|character: char| {
            character.is_whitespace()
                || matches!(character, '.' | '_' | '(' | ')' | '[' | ']' | '~')
        })
        .filter(|token| !token.is_empty())
        .collect();

    let mut kept = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let lower = token.to_ascii_lowercase();
        let previous = index
            .checked_sub(1)
            .and_then(|previous| tokens.get(previous))
            .map(|value| value.to_ascii_lowercase());
        let marker = lower.starts_with('v')
            && lower
                .chars()
                .nth(1)
                .is_some_and(|character| character.is_ascii_digit())
            || lower == "build"
            || matches!(
                lower.as_str(),
                "win64"
                    | "win32"
                    | "linux64"
                    | "linux32"
                    | "public"
                    | "csf"
                    | "repack"
                    | "portable"
            )
            || (lower.starts_with('b')
                && lower.chars().skip(1).filter(char::is_ascii_digit).count() >= 6);
        if marker {
            break;
        }
        kept.push(*token);
    }

    let joined = if kept.is_empty() {
        value.to_owned()
    } else {
        kept.join(" ")
    };
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Matching form: lower-case alphanumerics only.
pub fn normalize_match(value: &str) -> String {
    clean_title(value)
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// True when an executable stem plausibly names the installation.
pub fn stem_matches_installation(stem: &str, installation_title: &str, context: &str) -> bool {
    let stem = normalize_match(stem);
    if stem.is_empty() {
        return false;
    }
    let title = normalize_match(installation_title);
    let context = normalize_match(context);
    if stem == title || stem == context {
        return true;
    }
    stem.len() >= 5 && (title.contains(&stem) || context.contains(&stem))
}

/// True when a root-level executable names a descendant directory. This is
/// wrapper evidence, not proof: both targets remain available.
pub fn wrapper_directory_match(
    stem: &str,
    installation_root: &str,
    all_paths: &[String],
) -> Option<String> {
    let stem = normalize_match(stem);
    if stem.len() < 3 {
        return None;
    }
    let root_path = Path::new(installation_root);
    for path in all_paths {
        let Ok(relative) = Path::new(path).strip_prefix(root_path) else {
            continue;
        };
        let components: Vec<_> = relative.components().collect();
        // Only directories can provide wrapper evidence; the last component is
        // the executable file itself.
        for component in components.iter().take(components.len().saturating_sub(1)) {
            let Some(name) = component.as_os_str().to_str() else {
                continue;
            };
            let normalized = normalize_match(name);
            if normalized.len() < 3 {
                continue;
            }
            if normalized == stem || normalized.contains(&stem) || stem.contains(&normalized) {
                return Some(name.to_owned());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_versions_builds_and_distribution_suffixes() {
        assert_eq!(clean_title("BroForce v3148"), "BroForce");
        assert_eq!(
            clean_title("Quartz Relay.v5.0.1"),
            "Quartz Relay"
        );
        assert_eq!(
            clean_title("Zip-Zip.Grove.v1.0.25831(1)"),
            "Zip-Zip Grove"
        );
        assert_eq!(
            clean_title("Beacon.Yard.2.Paradise.v127a.Build.24203915-CSF"),
            "Beacon Yard 2 Paradise"
        );
        assert_eq!(
            clean_title("Beacon.Yard.Idle.Build.20253672.Win64.public"),
            "Beacon Yard Idle"
        );
        assert_eq!(clean_title("NARO B21547055~AG"), "NARO");
    }

    #[test]
    fn matches_abbreviated_and_noisy_names_without_destroying_titles() {
        assert!(stem_matches_installation(
            "Shelldiver",
            "Shelldiver",
            "Shelldiver v1.0.2"
        ));
        assert!(stem_matches_installation(
            "Broforce",
            "Broforce",
            "BroForce v3148"
        ));
        assert!(!stem_matches_installation(
            "GGT",
            "Zip-Zip Grove",
            "Zip-Zip Grove"
        ));
        assert!(stem_matches_installation(
            "Planet",
            "A Planet Full of Cats",
            ""
        ));
    }

    #[test]
    fn classifies_helpers_contextually() {
        let (role, _) = classify_role(
            "A Webbing Journey/UnityCrashHandler64.exe",
            "A Webbing Journey",
        );
        assert_eq!(role, ExecutableRole::CrashReporter);

        let (role, _) = classify_role("Lennas Inception/jre/bin/java.exe", "Lennas Inception");
        assert_eq!(role, ExecutableRole::Runtime);

        let (role, _) = classify_role(
            "Schedule I/MelonLoader/Dependencies/Cpp2IL/Cpp2IL.exe",
            "Schedule I",
        );
        assert_eq!(role, ExecutableRole::ModdingTool);

        let (role, _) = classify_role("Quartz Relay/Launcher.exe", "Quartz Relay");
        assert_eq!(role, ExecutableRole::GameLauncher);

        let (role, _) = classify_role("Mina the Hollower/handler.exe", "Mina the Hollower");
        assert_eq!(role, ExecutableRole::Unknown);
    }

    #[test]
    fn detects_engine_from_installation_executables() {
        assert_eq!(
            detect_engine(&["Game/UnityCrashHandler64.exe".to_owned()]),
            Engine::Unity
        );
        assert_eq!(
            detect_engine(&["Game/Binaries/Win64/Game-Win64-Shipping.exe".to_owned()]),
            Engine::Unreal
        );
        assert_eq!(
            detect_engine(&["Game/lib/py3-linux-x86_64/python".to_owned()]),
            Engine::RenPy
        );
        assert_eq!(detect_engine(&["Game/Game".to_owned()]), Engine::Native);
    }

    #[test]
    fn finds_wrapper_directory_evidence() {
        assert_eq!(
            wrapper_directory_match(
                "There are no Orcs",
                "NARO",
                &[
                    "NARO/There are no Orcs.exe".to_owned(),
                    "NARO/There are no Orcs/There are no Orcs/There are no Orcs.exe".to_owned(),
                ],
            ),
            Some("There are no Orcs".to_owned())
        );
        assert_eq!(
            wrapper_directory_match(
                "BoB",
                "Bang-On",
                &[
                    "Bang-On/BoB.exe".to_owned(),
                    "Bang-On/BoB/Binaries/Win64/BoB-Win64-Shipping.exe".to_owned(),
                ],
            ),
            Some("BoB".to_owned())
        );
    }
}
