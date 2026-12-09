//! Read-only view over `shortcuts.vdf`.
//!
//! The full parsed field tree is retained in [`Shortcut::fields`] so unknown
//! fields survive into future planning code. This module does not serialise or
//! write anything.

use std::fmt;

use super::app_id::calculate_app_id;
use super::binary_vdf::{VdfError, VdfObject, VdfValue, parse_document};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub order: String,
    pub app_id: Option<u32>,
    pub app_name: String,
    /// The executable exactly as stored, usually including surrounding quotes.
    pub executable: String,
    pub start_dir: String,
    pub icon: String,
    pub launch_options: String,
    pub tags: Vec<String>,
    /// Every parsed field, including unknown ones, in file order.
    pub fields: VdfObject,
}

impl Shortcut {
    /// The stored executable without Steam's outer quotes.
    pub fn executable_path(&self) -> &str {
        self.executable
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .unwrap_or(&self.executable)
    }

    /// Recomputes the AppID from the stored executable and display name.
    pub fn recalculated_app_id(&self) -> u32 {
        calculate_app_id(&self.executable, &self.app_name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutError {
    Vdf(VdfError),
    UnexpectedRoot { found: String },
    InvalidEntry { key: String },
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vdf(error) => write!(formatter, "{error}"),
            Self::UnexpectedRoot { found } => {
                write!(formatter, "expected a shortcuts root, found {found:?}")
            }
            Self::InvalidEntry { key } => {
                write!(formatter, "shortcut entry {key:?} is not an object")
            }
        }
    }
}

impl std::error::Error for ShortcutError {}

impl From<VdfError> for ShortcutError {
    fn from(error: VdfError) -> Self {
        Self::Vdf(error)
    }
}

/// Parses the shortcuts listed in a `shortcuts.vdf` document.
pub fn read_shortcuts(bytes: &[u8]) -> Result<Vec<Shortcut>, ShortcutError> {
    let document = parse_document(bytes)?;
    if !document.root_key.eq_ignore_ascii_case("shortcuts") {
        return Err(ShortcutError::UnexpectedRoot {
            found: document.root_key,
        });
    }

    document
        .root
        .entries()
        .iter()
        .map(|(order, value)| {
            let VdfValue::Object(fields) = value else {
                return Err(ShortcutError::InvalidEntry { key: order.clone() });
            };

            Ok(Shortcut {
                order: order.clone(),
                app_id: field(fields, &["appid", "app_id"])
                    .and_then(VdfValue::as_integer)
                    .map(|value| value as u32),
                app_name: text(fields, "AppName"),
                executable: text(fields, "Exe"),
                start_dir: text(fields, "StartDir"),
                icon: text(fields, "icon"),
                launch_options: text(fields, "LaunchOptions"),
                tags: tags(fields),
                fields: fields.clone(),
            })
        })
        .collect()
}

fn field<'a>(fields: &'a VdfObject, names: &[&str]) -> Option<&'a VdfValue> {
    names
        .iter()
        .find_map(|name| fields.get_ignore_ascii_case(name))
}

fn text(fields: &VdfObject, name: &str) -> String {
    fields
        .get_ignore_ascii_case(name)
        .and_then(VdfValue::as_string)
        .unwrap_or_default()
        .to_owned()
}

fn tags(fields: &VdfObject) -> Vec<String> {
    fields
        .get_object_ignore_ascii_case("tags")
        .map(|tags| {
            tags.entries()
                .iter()
                .filter_map(|(_, value)| value.as_string().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/steam/shortcuts.vdf");

    #[test]
    fn reads_sanitised_shortcut_metadata() {
        let shortcuts = read_shortcuts(FIXTURE).expect("fixture should parse");

        assert_eq!(shortcuts.len(), 3);

        let first = &shortcuts[0];
        assert_eq!(first.order, "0");
        assert_eq!(first.app_name, "Synthetic Linux Game");
        assert_eq!(
            first.executable,
            "\"/home/deck/Games/Synthetic Linux Game/game\""
        );
        assert_eq!(
            first.executable_path(),
            "/home/deck/Games/Synthetic Linux Game/game"
        );
        assert_eq!(first.tags, ["Installed", "Ready TO Play"]);
        assert_eq!(
            first.app_id,
            Some(calculate_app_id(&first.executable, &first.app_name))
        );
        assert_eq!(first.app_id, Some(first.recalculated_app_id()));
        assert_eq!(
            first.fields.get_string("DeckLinkFixtureUnknown"),
            Some("preserve me")
        );
    }

    #[test]
    fn reads_unicode_and_unquoted_start_directories() {
        let shortcuts = read_shortcuts(FIXTURE).expect("fixture should parse");
        let unicode = &shortcuts[2];

        assert_eq!(unicode.app_name, "Synthetic Ünïcode Game");
        assert_eq!(
            unicode.executable_path(),
            "/home/deck/Games/Ünïcode Game/Spiel.exe"
        );
        assert_eq!(unicode.start_dir, "/home/deck/Games/Ünïcode Game");
        assert!(unicode.app_id.is_some());
    }

    #[test]
    fn rejects_a_non_shortcuts_root() {
        let bytes = b"\x00loginusers\x00\x08";

        assert_eq!(
            read_shortcuts(bytes),
            Err(ShortcutError::UnexpectedRoot {
                found: "loginusers".to_owned()
            })
        );
    }

    #[test]
    fn rejects_an_entry_that_is_not_an_object() {
        let bytes = b"\x00shortcuts\x00\x01entry\x00value\x00\x08";

        assert_eq!(
            read_shortcuts(bytes),
            Err(ShortcutError::InvalidEntry {
                key: "entry".to_owned()
            })
        );
    }
}
