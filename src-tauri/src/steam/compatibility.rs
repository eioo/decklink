//! Read-only discovery of installed Steam Play compatibility tools.
//!
//! DeckLink saves the chosen tool with the game for a future import. It does
//! not modify Steam's compatibility mappings in this build.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use super::files::read_bounded;
use super::targets::detect_overview;
use super::text_vdf::parse_document;

const MAX_MANIFEST_BYTES: u64 = 512 * 1024;
const MAX_TOOL_ID_CHARACTERS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityTool {
    pub id: String,
    pub label: String,
}

/// Finds Proton builds in `steamapps/common` and custom tools in
/// `compatibilitytools.d` for every detected Steam installation.
pub fn detect_compatibility_tools(home: &Path) -> Vec<CompatibilityTool> {
    let overview = detect_overview(home);
    let mut tools = BTreeMap::new();

    for installation in overview.installations {
        let root = Path::new(&installation.path);
        read_common_tools(&root.join("steamapps").join("common"), &mut tools);
        read_custom_tools(&root.join("compatibilitytools.d"), &mut tools);
    }

    let mut tools: Vec<CompatibilityTool> = tools.into_values().collect();
    tools.sort_by(|left, right| {
        left.label
            .to_ascii_lowercase()
            .cmp(&right.label.to_ascii_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    tools
}

pub fn validate_compatibility_tool(value: &str) -> Result<Option<String>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > MAX_TOOL_ID_CHARACTERS {
        return Err("The selected compatibility tool identifier is too long.".to_owned());
    }
    if value
        .chars()
        .any(|character| character.is_control() || matches!(character, '"' | '\\'))
    {
        return Err("The selected compatibility tool identifier is unsupported.".to_owned());
    }
    Ok(Some(value.to_owned()))
}

fn read_common_tools(common: &Path, tools: &mut BTreeMap<String, CompatibilityTool>) {
    let Ok(entries) = fs::read_dir(common) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() || !path.join("toolmanifest.vdf").is_file() {
            continue;
        }
        let Some(directory_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(id) = proton_version_id(directory_name) else {
            continue;
        };
        insert_tool(tools, id, directory_name);
    }
}

fn read_custom_tools(directory: &Path, tools: &mut BTreeMap<String, CompatibilityTool>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest = path.join("toolmanifest.vdf");
        if !manifest.is_file() {
            continue;
        }
        let directory_label = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Custom compatibility tool");

        let manifest_name = read_bounded(&manifest, MAX_MANIFEST_BYTES)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| parse_document(&text).ok())
            .and_then(|document| {
                document
                    .get_object_ignore_ascii_case("manifest")
                    .and_then(|manifest| manifest.get_string_ignore_ascii_case("name"))
                    .or_else(|| document.get_string_ignore_ascii_case("name"))
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
            });

        if let Some(id) = manifest_name.or_else(|| Some(directory_label.to_owned())) {
            insert_tool(tools, id, directory_label);
        }
    }
}

fn insert_tool(tools: &mut BTreeMap<String, CompatibilityTool>, id: String, label: &str) {
    if id.chars().count() > MAX_TOOL_ID_CHARACTERS
        || id
            .chars()
            .any(|character| character.is_control() || matches!(character, '"' | '\\'))
    {
        return;
    }
    tools
        .entry(id.clone())
        .or_insert_with(|| CompatibilityTool {
            id,
            label: label.to_owned(),
        });
}

fn proton_version_id(directory_name: &str) -> Option<String> {
    let lower = directory_name.to_ascii_lowercase();
    if lower.contains("experimental") {
        return Some("proton_experimental".to_owned());
    }
    if lower.contains("hotfix") {
        return Some("proton_hotfix".to_owned());
    }

    let rest = lower.strip_prefix("proton ")?;
    let version = rest.split_whitespace().next()?;
    if !version
        .chars()
        .all(|character| character.is_ascii_digit() || character == '.')
    {
        return None;
    }

    let version = version.strip_suffix(".0").unwrap_or(version);
    let digits = version.replace('.', "");
    if digits.is_empty() {
        return None;
    }
    Some(format!("proton_{digits}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn steam_root(home: &Path) -> std::path::PathBuf {
        home.join(".local/share/Steam")
    }

    fn proton(root: &Path, name: &str) {
        let directory = root.join("steamapps/common").join(name);
        fs::create_dir_all(&directory).expect("proton directory");
        fs::write(directory.join("toolmanifest.vdf"), b"\"version\" \"2\"").expect("tool manifest");
    }

    #[test]
    fn maps_installed_proton_directories_to_steam_tool_ids() {
        let home = TempDir::new().expect("temp home");
        let root = steam_root(home.path());
        proton(&root, "Proton - Experimental");
        proton(&root, "Proton Hotfix");
        proton(&root, "Proton 9.0 (Beta)");
        proton(&root, "Proton 6.3");
        proton(&root, "Proton EasyAntiCheat Runtime");

        let tools = detect_compatibility_tools(home.path());

        assert!(tools.iter().any(|tool| tool.id == "proton_experimental"));
        assert!(tools.iter().any(|tool| tool.id == "proton_hotfix"));
        assert!(tools.iter().any(|tool| tool.id == "proton_9"));
        assert!(tools.iter().any(|tool| tool.id == "proton_63"));
        assert_eq!(tools.len(), 4);
    }

    #[test]
    fn includes_custom_tools_from_the_compatibility_directory() {
        let home = TempDir::new().expect("temp home");
        let root = steam_root(home.path());
        fs::create_dir_all(root.join("steamapps/common")).expect("common");
        let custom = root.join("compatibilitytools.d/GE-Proton9-20");
        fs::create_dir_all(&custom).expect("custom tool");
        fs::write(
            custom.join("toolmanifest.vdf"),
            b"\"manifest\" { \"name\" \"GE-Proton9\" }",
        )
        .expect("custom manifest");

        let tools = detect_compatibility_tools(home.path());

        assert_eq!(
            tools,
            vec![CompatibilityTool {
                id: "GE-Proton9".to_owned(),
                label: "GE-Proton9-20".to_owned(),
            }]
        );
    }

    #[test]
    fn validates_saved_tool_identifiers() {
        assert_eq!(
            validate_compatibility_tool(" proton_9 ").expect("valid"),
            Some("proton_9".to_owned())
        );
        assert_eq!(validate_compatibility_tool("  ").expect("empty"), None);
        assert!(validate_compatibility_tool("proton\"9").is_err());
    }
}
