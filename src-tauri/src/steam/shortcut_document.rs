//! Construction and inspection of offline `shortcuts.vdf` documents.
//!
//! Existing entries are never rebuilt from a struct. New entries use the field
//! order observed in Steam-generated fixtures, while unknown fields and
//! duplicate keys in the existing document are retained.

use super::app_id::calculate_app_id;
use super::binary_vdf::{VdfDocument, VdfObject, VdfValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewShortcut {
    pub name: String,
    pub executable: String,
    pub start_dir: String,
    pub launch_options: String,
    pub stored_executable: String,
    pub app_id: u32,
    pub icon: String,
}

impl NewShortcut {
    pub fn build(
        name: String,
        executable: String,
        start_dir: String,
        launch_options: String,
    ) -> Result<Self, String> {
        let stored_executable = quote_executable(&executable)?;
        let app_id = calculate_app_id(&stored_executable, &name);
        Ok(Self {
            name,
            executable,
            start_dir,
            launch_options,
            stored_executable,
            app_id,
            icon: String::new(),
        })
    }

    pub fn with_icon(mut self, icon: String) -> Self {
        self.icon = icon;
        self
    }

    pub fn object(&self) -> VdfObject {
        let mut object = VdfObject::default();
        object.push("appid", VdfValue::Integer(self.app_id as i32));
        object.push("AppName", VdfValue::String(self.name.clone()));
        object.push("Exe", VdfValue::String(self.stored_executable.clone()));
        object.push("StartDir", VdfValue::String(self.start_dir.clone()));
        object.push("icon", VdfValue::String(self.icon.clone()));
        object.push("ShortcutPath", VdfValue::String(String::new()));
        object.push(
            "LaunchOptions",
            VdfValue::String(self.launch_options.clone()),
        );
        object.push("IsHidden", VdfValue::Integer(0));
        object.push("AllowDesktopConfig", VdfValue::Integer(1));
        object.push("AllowOverlay", VdfValue::Integer(1));
        object.push("openvr", VdfValue::Integer(0));
        object.push("Devkit", VdfValue::Integer(0));
        object.push("DevkitGameID", VdfValue::String(String::new()));
        object.push("DevkitOverrideAppID", VdfValue::Integer(0));
        object.push("LastPlayTime", VdfValue::Integer(0));
        let mut tags = VdfObject::default();
        tags.push("0", VdfValue::String("Installed".to_owned()));
        object.push("tags", VdfValue::Object(tags));
        object
    }
}

pub fn empty_document() -> VdfDocument {
    VdfDocument {
        root_key: "shortcuts".to_owned(),
        root: VdfObject::default(),
    }
}

/// Inserts a new shortcut using the next numeric order key and returns it.
pub fn insert_shortcut(document: &mut VdfDocument, shortcut: NewShortcut) -> String {
    let next_order = document
        .root
        .entries()
        .iter()
        .filter_map(|(key, _)| key.parse::<u64>().ok())
        .max()
        .map_or(0, |value| value.saturating_add(1))
        .to_string();
    document
        .root
        .push(next_order.clone(), VdfValue::Object(shortcut.object()));
    next_order
}

pub fn quote_executable(executable: &str) -> Result<String, String> {
    if executable.contains('"') {
        return Err("Executable paths containing a quote cannot be stored safely.".to_owned());
    }
    if executable.contains('\0') || executable.contains('\n') || executable.contains('\r') {
        return Err("Executable paths must not contain control characters.".to_owned());
    }
    Ok(format!("\"{executable}\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steam::binary_vdf::{parse_document, serialize_document};
    use crate::steam::shortcuts::read_shortcuts;

    fn shortcut(name: &str, executable: &str) -> NewShortcut {
        NewShortcut::build(
            name.to_owned(),
            executable.to_owned(),
            "/games/Test".to_owned(),
            "-windowed".to_owned(),
        )
        .expect("shortcut")
    }

    #[test]
    fn appends_with_the_next_order_and_expected_fields() {
        let mut document = empty_document();
        insert_shortcut(&mut document, shortcut("My Game", "/games/Test/game"));
        insert_shortcut(&mut document, shortcut("Other", "/games/Other/game"));

        let bytes = serialize_document(&document).expect("serialize");
        let shortcuts = read_shortcuts(&bytes).expect("parse");

        assert_eq!(shortcuts.len(), 2);
        assert_eq!(shortcuts[0].order, "0");
        assert_eq!(shortcuts[1].order, "1");
        assert_eq!(shortcuts[0].app_name, "My Game");
        assert_eq!(shortcuts[0].executable_path(), "/games/Test/game");
        assert_eq!(shortcuts[0].start_dir, "/games/Test");
        assert_eq!(shortcuts[0].launch_options, "-windowed");
        assert_eq!(shortcuts[0].tags, ["Installed"]);
        assert_eq!(
            shortcuts[0].app_id,
            Some(calculate_app_id("\"/games/Test/game\"", "My Game"))
        );
    }

    #[test]
    fn preserves_existing_fields_when_appending() {
        let fixture = include_bytes!("../../tests/fixtures/steam/shortcuts.vdf");
        let mut document = parse_document(fixture).expect("fixture");
        insert_shortcut(&mut document, shortcut("My Game", "/games/Test/game"));

        let bytes = serialize_document(&document).expect("serialize");
        let shortcuts = read_shortcuts(&bytes).expect("parse");

        assert_eq!(shortcuts.len(), 4);
        assert_eq!(shortcuts[0].app_name, "Synthetic Linux Game");
        assert_eq!(
            shortcuts[0].fields.get_string("DeckLinkFixtureUnknown"),
            Some("preserve me")
        );
        assert_eq!(shortcuts[3].app_name, "My Game");
    }

    #[test]
    fn rejects_quotes_and_control_characters() {
        assert!(quote_executable("/games/a\"b/game").is_err());
        assert!(quote_executable("/games/a\nb/game").is_err());
        assert_eq!(
            quote_executable("/games/My Game/game").expect("quote"),
            "\"/games/My Game/game\""
        );
    }
}
