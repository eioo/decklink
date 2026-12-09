//! PICS product identity and launch-option evidence.
//!
//! Launch options are retained as evidence. Their arguments are never applied
//! automatically to a shortcut.

use steamwire::kv::KeyValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamProductInfo {
    pub app_id: u64,
    pub name: Option<String>,
    pub app_type: Option<String>,
    pub launch_options: Vec<SteamLaunchOption>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamLaunchOption {
    pub key: String,
    pub executable: Option<String>,
    pub arguments: Option<String>,
    pub description: Option<String>,
    pub option_type: Option<String>,
    pub config: Option<String>,
}

impl SteamLaunchOption {
    pub fn is_default(&self) -> bool {
        self.key == "0"
            || self
                .option_type
                .as_deref()
                .is_some_and(|value| value.eq_ignore_ascii_case("default"))
    }

    /// Matches a PICS launch executable to one local candidate. Only safe
    /// relative paths are considered. Returns the candidate index.
    pub fn match_candidate(
        &self,
        installation_root: &str,
        candidate_relative_paths: &[String],
    ) -> Option<usize> {
        let executable = normalize_launch_path(self.executable.as_deref()?)?;
        let root = installation_root.trim_matches('/');
        let prefix = format!("{root}/");
        let mut basename_matches = Vec::new();

        for (index, candidate) in candidate_relative_paths.iter().enumerate() {
            let candidate = candidate.trim_start_matches('/');
            let relative = candidate.strip_prefix(&prefix).unwrap_or(candidate);
            let relative = normalize_launch_path(relative)?;
            if relative.eq_ignore_ascii_case(&executable) {
                return Some(index);
            }
            if relative
                .rsplit('/')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case(&executable))
            {
                basename_matches.push(index);
            }
        }

        // A basename fallback is only safe when it identifies one candidate.
        (basename_matches.len() == 1).then(|| basename_matches[0])
    }
}

/// Rejects absolute paths, parent traversal, empty components and control
/// characters. Converts Windows separators to `/`.
pub fn normalize_launch_path(value: &str) -> Option<String> {
    let value = value.trim().trim_matches('"').trim();
    if value.is_empty() || value.chars().any(char::is_control) {
        return None;
    }
    let value = value.replace('\\', "/");
    if value.starts_with('/')
        || value
            .split('/')
            .next()
            .is_some_and(|component| component.len() == 2 && component.ends_with(':'))
    {
        return None;
    }
    let mut components = Vec::new();
    for component in value.split('/') {
        if component.is_empty() || component == "." {
            continue;
        }
        if component == ".." {
            return None;
        }
        components.push(component);
    }
    (!components.is_empty()).then(|| components.join("/"))
}

pub fn parse_pics_product(app_id: u32, key_values: &KeyValue) -> SteamProductInfo {
    let common = key_values.get("common");
    let name = common
        .and_then(|common| common.get("name"))
        .and_then(clean_value);
    let app_type = common
        .and_then(|common| common.get("type"))
        .and_then(clean_value);
    let launch_options = key_values
        .get("config")
        .and_then(|config| config.get("launch"))
        .map(parse_launch_options)
        .unwrap_or_default();

    SteamProductInfo {
        app_id: u64::from(app_id),
        name,
        app_type,
        launch_options,
    }
}

fn parse_launch_options(launch: &KeyValue) -> Vec<SteamLaunchOption> {
    launch
        .children()
        .iter()
        .map(|option| SteamLaunchOption {
            key: option.name.clone(),
            executable: option.get("executable").and_then(clean_value),
            arguments: option.get("arguments").and_then(clean_value),
            description: option.get("description").and_then(clean_value),
            option_type: option.get("type").and_then(clean_value),
            config: option.get("config").and_then(clean_value),
        })
        .filter(|option| option.executable.is_some())
        .collect()
}

fn clean_value(value: &KeyValue) -> Option<String> {
    let value = value.to_value_string()?.trim().to_owned();
    if value.is_empty() || value.chars().count() > 1024 || value.chars().any(char::is_control) {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product() -> SteamProductInfo {
        let key_values = KeyValue::parse_text(
            r#"
"root" {
  "common" {
    "name" "Aster"
    "type" "Game"
  }
  "config" {
    "launch" {
      "0" {
        "executable" "Aster.exe"
        "arguments" "-windowed"
        "description" "Play Aster"
        "type" "default"
      }
      "1" {
        "executable" "bin\\Aster64.exe"
        "description" "64-bit"
      }
    }
  }
}
"#,
        )
        .expect("PICS text");
        parse_pics_product(1145360, &key_values)
    }

    #[test]
    fn parses_product_identity_and_all_launch_options() {
        let product = product();
        assert_eq!(product.name.as_deref(), Some("Aster"));
        assert_eq!(product.app_type.as_deref(), Some("Game"));
        assert_eq!(product.launch_options.len(), 2);
        assert!(product.launch_options[0].is_default());
        assert_eq!(
            product.launch_options[1].executable.as_deref(),
            Some("bin\\Aster64.exe")
        );
    }

    #[test]
    fn matches_relative_paths_and_rejects_traversal() {
        let product = product();
        let candidates = vec![
            "Aster/Aster.exe".to_owned(),
            "Aster/bin/Aster64.exe".to_owned(),
        ];
        assert_eq!(
            product.launch_options[0].match_candidate("Aster", &candidates),
            Some(0)
        );
        assert_eq!(
            product.launch_options[1].match_candidate("Aster", &candidates),
            Some(1)
        );
        assert_eq!(normalize_launch_path("../evil.exe"), None);
        assert_eq!(normalize_launch_path("C:\\evil.exe"), None);
        assert_eq!(normalize_launch_path("/usr/bin/evil"), None);
    }

    #[test]
    fn basename_fallback_requires_one_candidate() {
        let option = SteamLaunchOption {
            key: "0".to_owned(),
            executable: Some("Game.exe".to_owned()),
            arguments: None,
            description: None,
            option_type: None,
            config: None,
        };
        let unique = vec!["Game/bin/Game.exe".to_owned()];
        assert_eq!(option.match_candidate("Game", &unique), Some(0));

        let duplicate = vec!["Game/a/Game.exe".to_owned(), "Game/b/Game.exe".to_owned()];
        assert_eq!(option.match_candidate("Game", &duplicate), None);
    }
}
