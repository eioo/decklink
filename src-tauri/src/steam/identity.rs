//! One duplicate-identity policy for executables and display titles.
//!
//! Discovery matching, offline planning, live duplicate checks and the webview
//! preview all compare the same way:
//!
//! - surrounding whitespace is ignored;
//! - one matching pair of surrounding double quotes is removed from paths;
//! - Windows separators are normalised to `/`;
//! - comparison keys are Unicode lower-cased.
//!
//! No filesystem canonicalisation happens here. A key is a pure text fold, so
//! the same input produces the same key on every platform and in the webview.

/// Removes one matching pair of surrounding double quotes.
///
/// This is the storage-level form Steam uses for `Exe`; it deliberately does
/// not trim, so callers that display the path keep the exact value.
pub fn unquote_executable(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value)
}

/// The shared comparison key for an executable path.
pub fn executable_key(value: &str) -> String {
    unquote_executable(value.trim())
        .trim()
        .replace('\\', "/")
        .to_lowercase()
}

/// The shared comparison key for a display title.
pub fn title_key(value: &str) -> String {
    value.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    const FIXTURE: &str = include_str!("../../../src/test/fixtures/identity-keys.json");

    #[derive(Deserialize)]
    struct Case {
        input: String,
        expected: String,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Fixture {
        executables: Vec<Case>,
        titles: Vec<Case>,
        distinct_executables: Vec<String>,
        distinct_titles: Vec<String>,
    }

    fn fixture() -> Fixture {
        serde_json::from_str(FIXTURE).expect("identity fixture")
    }

    #[test]
    fn executable_keys_match_the_shared_fixture() {
        let fixture = fixture();
        assert!(!fixture.executables.is_empty());
        for case in fixture.executables {
            assert_eq!(executable_key(&case.input), case.expected, "{}", case.input);
        }
    }

    #[test]
    fn title_keys_match_the_shared_fixture() {
        let fixture = fixture();
        assert!(!fixture.titles.is_empty());
        for case in fixture.titles {
            assert_eq!(title_key(&case.input), case.expected, "{}", case.input);
        }
    }

    #[test]
    fn different_paths_and_titles_keep_different_keys() {
        let fixture = fixture();
        let executable_keys: Vec<String> = fixture
            .distinct_executables
            .iter()
            .map(|value| executable_key(value))
            .collect();
        let title_keys: Vec<String> = fixture
            .distinct_titles
            .iter()
            .map(|value| title_key(value))
            .collect();
        assert!(executable_keys[0] != executable_keys[1]);
        assert!(title_keys[0] != title_keys[1]);
    }

    #[test]
    fn strips_one_quote_pair_and_preserves_internal_punctuation() {
        assert_eq!(executable_key("\"\"/games/game\"\""), "\"/games/game\"");
        assert_eq!(title_key("  Game: Part 2!  "), "game: part 2!");
        assert_eq!(title_key("ÜNÏCODE QUEST"), "ünïcode quest");
    }
}
