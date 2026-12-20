//! Targeted edits for Steam's `CompatToolMapping` in the root `config.vdf`.
//!
//! Steam stores forced Proton choices in a text KeyValues file shared by the
//! installation. DeckLink only rewrites the one app entry it is asked to set;
//! comments, formatting and unrelated entries stay byte-for-byte intact.

use crate::steam::compatibility::validate_compatibility_tool;
use crate::steam::text_vdf::{
    TextVdfSpanObject, TextVdfSpanValue, parse_document, parse_document_spans,
};

const PATH: [&str; 5] = [
    "InstallConfigStore",
    "Software",
    "Valve",
    "Steam",
    "CompatToolMapping",
];

/// Reads the forced compatibility tool for a non-Steam shortcut, if any.
pub fn read_compat_tool(text: &str, app_id: u32) -> Result<Option<String>, String> {
    let root =
        parse_document(text).map_err(|error| format!("Steam config.vdf is corrupt: {error}"))?;
    let mut object = &root;
    for key in PATH {
        let Some(child) = object.get_object_ignore_ascii_case(key) else {
            return Ok(None);
        };
        object = child;
    }
    let Some(entry) = object.get_object_ignore_ascii_case(&app_id.to_string()) else {
        return Ok(None);
    };
    Ok(entry
        .get_string_ignore_ascii_case("name")
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned))
}

/// Sets or replaces one app's forced compatibility tool in `config.vdf`.
pub fn set_compat_tool(text: &str, app_id: u32, tool_name: &str) -> Result<String, String> {
    if app_id == 0 {
        return Err("A compatibility tool needs a non-Steam shortcut AppID.".to_owned());
    }
    let tool_name = validate_compatibility_tool(tool_name)?
        .ok_or_else(|| "Choose a compatibility tool to apply.".to_owned())?;

    let root = parse_document_spans(text)
        .map_err(|error| format!("Steam config.vdf is corrupt: {error}"))?;
    let mut current = &root;
    for key in &PATH[..4] {
        current = current
            .get_object_ignore_ascii_case(key)
            .ok_or_else(|| {
                format!(
                    "Steam config.vdf has no InstallConfigStore/Software/Valve/Steam section ({key} is missing)."
                )
            })?;
    }
    let steam = current;
    let Some(compat) = steam.get_object_ignore_ascii_case("CompatToolMapping") else {
        let updated = insert_lines_before_closing(
            text,
            steam.end,
            &[
                "\"CompatToolMapping\"".to_owned(),
                "{".to_owned(),
                "}".to_owned(),
            ],
        )?;
        return set_compat_tool(&updated, app_id, &tool_name);
    };

    let app_key = app_id.to_string();
    if let Some(entry) = compat.entries.iter().find(|entry| entry.key == app_key) {
        let TextVdfSpanValue::Object(app) = &entry.value else {
            return Err(format!(
                "The compatibility mapping for AppID {app_id} is not an object."
            ));
        };
        return set_app_tool(text, app_id, app, &tool_name);
    }

    let updated = insert_lines_before_closing(
        text,
        compat.end,
        &[
            format!("\"{app_id}\""),
            "{".to_owned(),
            format!("\t\"name\"\t\t{}", quote_vdf(&tool_name)),
            "\t\"config\"\t\t\"\"".to_owned(),
            "\t\"priority\"\t\t\"250\"".to_owned(),
            "}".to_owned(),
        ],
    )?;
    verify_updated(&updated, app_id, &tool_name)?;
    Ok(updated)
}

fn set_app_tool(
    text: &str,
    app_id: u32,
    app: &TextVdfSpanObject,
    tool_name: &str,
) -> Result<String, String> {
    if let Some(entry) = app.get_entry_ignore_ascii_case("name") {
        let TextVdfSpanValue::String { start, end, .. } = &entry.value else {
            return Err("The compatibility mapping's name field is not a string.".to_owned());
        };
        let mut updated = String::with_capacity(text.len() + tool_name.len());
        updated.push_str(&text[..*start]);
        updated.push_str(&quote_vdf(tool_name));
        updated.push_str(&text[*end..]);
        verify_updated(&updated, app_id, tool_name)?;
        return Ok(updated);
    }

    let updated = insert_lines_before_closing(
        text,
        app.end,
        &[format!("\"name\"\t\t{}", quote_vdf(tool_name))],
    )?;
    verify_updated(&updated, app_id, tool_name)?;
    Ok(updated)
}

fn verify_updated(text: &str, app_id: u32, tool_name: &str) -> Result<(), String> {
    parse_document(text).map_err(|error| format!("Updated config.vdf is invalid: {error}"))?;
    if read_compat_tool(text, app_id)?.as_deref() != Some(tool_name) {
        return Err("Steam config.vdf did not retain the compatibility tool.".to_owned());
    }
    Ok(())
}

fn quote_vdf(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

fn newline_for(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// Inserts lines immediately before an object's closing brace using the
/// existing brace indentation and line ending style.
fn insert_lines_before_closing(
    text: &str,
    object_end: usize,
    lines: &[String],
) -> Result<String, String> {
    let brace = object_end
        .checked_sub(1)
        .filter(|index| text.as_bytes().get(*index) == Some(&b'}'))
        .ok_or_else(|| "Steam config.vdf has an unexpected object boundary.".to_owned())?;
    let newline = newline_for(text);
    let line_start = text[..brace].rfind('\n').map_or(0, |index| index + 1);
    let prefix = &text[line_start..brace];
    let (insert_at, inline) = if prefix
        .chars()
        .all(|character| character == ' ' || character == '\t')
    {
        (line_start, false)
    } else {
        (brace, true)
    };
    let base_indent = if inline { "" } else { prefix };
    let child_indent = format!("{base_indent}\t");
    let mut block = String::new();
    if inline {
        block.push_str(newline);
    }
    for line in lines {
        block.push_str(&child_indent);
        block.push_str(line);
        block.push_str(newline);
    }
    let mut result = String::with_capacity(text.len() + block.len());
    result.push_str(&text[..insert_at]);
    result.push_str(&block);
    result.push_str(&text[insert_at..]);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#""InstallConfigStore"
{
	"Software"
	{
		"Valve"
		{
			"Steam"
			{
				// Keep this comment and the surrounding layout.
				"CompatToolMapping"
				{
					"0"
					{
						"name"		"proton_9"
						"config"		""
						"priority"		"250"
					}
				}
				"Unknown"		"keep me"
			}
		}
	}
}
"#;

    #[test]
    fn updates_an_existing_mapping_without_touching_other_config() {
        let text = CONFIG.replace("\"0\"\n\t\t\t\t\t{", "\"42\"\n\t\t\t\t\t{");
        let updated = set_compat_tool(&text, 42, "proton_hotfix").expect("update");
        assert_eq!(
            read_compat_tool(&updated, 42).expect("read"),
            Some("proton_hotfix".to_owned())
        );
        assert!(updated.contains("// Keep this comment and the surrounding layout."));
        assert!(updated.contains("\"Unknown\"\t\t\"keep me\""));
        assert!(updated.contains("\"priority\"\t\t\"250\""));
    }

    #[test]
    fn adds_a_new_app_mapping_to_the_existing_table() {
        let updated = set_compat_tool(CONFIG, 3_012_004_200, "proton_hotfix").expect("update");
        assert_eq!(
            read_compat_tool(&updated, 3_012_004_200).expect("read"),
            Some("proton_hotfix".to_owned())
        );
        assert_eq!(
            read_compat_tool(&updated, 0).expect("existing"),
            Some("proton_9".to_owned())
        );
        assert!(updated.contains("\"name\"\t\t\"proton_hotfix\""));
        assert!(updated.contains("\"config\"\t\t\"\""));
        assert!(updated.contains("\"priority\"\t\t\"250\""));
        parse_document(&updated).expect("still valid");
    }

    #[test]
    fn creates_the_compat_mapping_table_when_missing() {
        let text = r#""InstallConfigStore"
{
	"Software"
	{
		"Valve"
		{
			"Steam"
			{
				"Other"		"1"
			}
		}
	}
}
"#;
        let updated = set_compat_tool(text, 42, "proton_experimental").expect("update");
        assert_eq!(
            read_compat_tool(&updated, 42).expect("read"),
            Some("proton_experimental".to_owned())
        );
        assert!(updated.contains("\"Other\"\t\t\"1\""));
        parse_document(&updated).expect("valid");
    }

    #[test]
    fn adds_a_name_field_when_the_app_entry_lacks_one() {
        let text = r#""InstallConfigStore"
{
	"Software"
	{
		"Valve"
		{
			"Steam"
			{
				"CompatToolMapping"
				{
					"42"
					{
						"config"		""
					}
				}
			}
		}
	}
}
"#;
        let updated = set_compat_tool(text, 42, "proton_hotfix").expect("update");
        assert_eq!(
            read_compat_tool(&updated, 42).expect("read"),
            Some("proton_hotfix".to_owned())
        );
        assert!(updated.contains("\"config\"\t\t\"\""));
    }

    #[test]
    fn rejects_missing_steam_section_and_invalid_tools() {
        assert!(set_compat_tool("\"Other\" \"1\"", 42, "proton_9").is_err());
        assert!(set_compat_tool(CONFIG, 42, "bad\"tool").is_err());
        assert!(set_compat_tool(CONFIG, 0, "  ").is_err());
    }
}
