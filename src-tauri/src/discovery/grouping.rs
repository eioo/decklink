//! Installation-root detection from relative executable paths.
//!
//! Phase 1 keeps this deliberately conservative: it groups executables under a
//! physical installation instead of a single working directory, handles Steam
//! `steamapps/common/<game>` layouts, and descends into collection directories
//! that contain several independent games.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const HELPER_DIRECTORIES: &[&str] = &[
    "redist",
    "_commonredist",
    "engine",
    "support",
    "installer",
    "installers",
    "jre",
    "lib",
    "monobleedingedge",
    "__pycache__",
    "depotcache",
    "steam_settings",
    "soundtrack",
    "mods",
];

/// Returns the relative installation root for one executable.
pub fn installation_root_for(relative_path: &str, all_paths: &[String]) -> String {
    if let Some(root) = steamapps_common_root(relative_path) {
        return root;
    }

    let components: Vec<&str> = relative_path.split('/').collect();
    if components.len() <= 1 {
        return relative_path.to_owned();
    }

    choose_root(&components, 0, all_paths)
}

fn choose_root(components: &[&str], index: usize, all_paths: &[String]) -> String {
    let current = components[..=index].join("/");
    if has_direct_candidate(&current, all_paths) || index + 1 >= components.len() {
        return current;
    }

    let mut next_directories = BTreeSet::new();
    let prefix = format!("{current}/");
    for path in all_paths {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };
        let Some(next) = rest.split('/').next() else {
            continue;
        };
        if next.is_empty() || is_helper_directory(next) {
            continue;
        }
        next_directories.insert(next.to_owned());
    }

    match next_directories.len() {
        0 => current,
        1 => current,
        _ => choose_root(components, index + 1, all_paths),
    }
}

fn has_direct_candidate(directory: &str, all_paths: &[String]) -> bool {
    all_paths.iter().any(|path| {
        Path::new(path)
            .parent()
            .and_then(|parent| parent.to_str())
            .is_some_and(|parent| parent == directory)
    })
}

fn steamapps_common_root(relative_path: &str) -> Option<String> {
    let components: Vec<&str> = relative_path.split('/').collect();
    let steamapps = components
        .iter()
        .position(|component| *component == "steamapps")?;
    if components.get(steamapps + 1) != Some(&"common") {
        return None;
    }
    components.get(steamapps + 2)?;
    Some(components[..=steamapps + 2].join("/"))
}

fn is_helper_directory(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with('.') || HELPER_DIRECTORIES.contains(&lower.as_str())
}

/// Stable local identity for an installation root.
pub fn installation_id(relative_root: &str) -> String {
    slugify(relative_root)
}

/// Display title from the last path component, with version/build decoration
/// removed by the caller's title rules.
pub fn root_title(relative_root: &str, title_transform: fn(&str) -> String) -> String {
    relative_root
        .rsplit('/')
        .next()
        .map(title_transform)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| relative_root.to_owned())
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_owned()
}

/// Groups relative paths by installation root. Useful for tests and for the
/// scanner's second pass.
pub fn group_paths(all_paths: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in all_paths {
        let root = installation_root_for(path, all_paths);
        groups.entry(root).or_default().push(path.clone());
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn resolves_steamapps_common_wrappers_to_the_game_directory() {
        let all = paths(&[
            "Beacon.Yard.2.Paradise/steamapps/common/Beacon Yard 2/Beacon Yard 2.exe",
            "Beacon.Yard.2.Paradise/steamapps/common/Beacon Yard 2/UnityCrashHandler64.exe",
        ]);
        assert_eq!(
            installation_root_for(&all[0], &all),
            "Beacon.Yard.2.Paradise/steamapps/common/Beacon Yard 2"
        );
    }

    #[test]
    fn splits_collection_directories_with_multiple_games() {
        let all = paths(&[
            "#Samples/Glass Harbor/Glass Harbor.exe",
            "#Samples/Frost Harbor 2/FROST HARBOR2/FH2.exe",
            "#Samples/Rust Signal/rust_signal_en.exe",
        ]);
        assert_eq!(
            installation_root_for(&all[0], &all),
            "#Samples/Glass Harbor"
        );
        assert_eq!(
            installation_root_for(&all[1], &all),
            "#Samples/Frost Harbor 2"
        );
        assert_eq!(installation_root_for(&all[2], &all), "#Samples/Rust Signal");
    }

    #[test]
    fn keeps_wrapper_and_helper_directories_with_the_installation() {
        let all = paths(&[
            "Rune/Redist/DXSETUP.exe",
            "Rune/Rune Factory/Game.exe",
            "Rune/Rune Factory/Game/Binaries/Win64/Game-Win64-Shipping.exe",
        ]);
        assert_eq!(installation_root_for(&all[0], &all), "Rune");
        assert_eq!(installation_root_for(&all[1], &all), "Rune");
        assert_eq!(installation_root_for(&all[2], &all), "Rune");
    }

    #[test]
    fn keeps_single_nested_platform_directories_with_the_installation() {
        let all = paths(&[
            "Cato/CATO Steam Win/CATO.exe",
            "Tears of the Kingdom/Recomp/totk",
            "Tears of the Kingdom/.setup-temp/check/hostcheck",
        ]);
        assert_eq!(installation_root_for(&all[0], &all), "Cato");
        assert_eq!(installation_root_for(&all[1], &all), "Tears of the Kingdom");
    }

    #[test]
    fn creates_stable_slugs() {
        assert_eq!(
            installation_id("#Samples/Frost Harbor 2"),
            "samples-frost-harbor-2"
        );
        assert_eq!(
            installation_id("A Building Full of Cats"),
            "a-building-full-of-cats"
        );
    }
}
