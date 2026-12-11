//! Account labels from Steam's text `loginusers.vdf`.
//!
//! The userdata folder name is the low 32 bits of the SteamID64. We only use
//! the mapping to add a human-readable label; accounts remain identified by the
//! folder ID string, as required by the wire contract.

use super::text_vdf::{TextVdfError, parse_document};

/// SteamID64 base for individual accounts.
const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginUser {
    pub account_id: String,
    pub label: String,
}

/// Parses account labels. Invalid or anonymous IDs are skipped.
pub fn parse_login_users(text: &str) -> Result<Vec<LoginUser>, TextVdfError> {
    let root = parse_document(text)?;
    let Some(users) = root.get_object_ignore_ascii_case("users") else {
        return Ok(Vec::new());
    };

    let mut result = Vec::new();

    for (steam_id, value) in users.entries() {
        let Some(fields) = value.as_object() else {
            continue;
        };
        let Ok(steam_id) = steam_id.parse::<u64>() else {
            continue;
        };
        let Some(account_id) = steam_id.checked_sub(STEAM_ID64_BASE) else {
            continue;
        };
        if account_id == 0 || account_id > u64::from(u32::MAX) {
            continue;
        }

        let persona_name = fields
            .get_string_ignore_ascii_case("PersonaName")
            .unwrap_or_default()
            .trim();
        let account_name = fields
            .get_string_ignore_ascii_case("AccountName")
            .unwrap_or_default()
            .trim();
        let label = if !persona_name.is_empty() {
            persona_name.to_owned()
        } else if !account_name.is_empty() {
            account_name.to_owned()
        } else {
            format!("Account {account_id}")
        };

        result.push(LoginUser {
            account_id: account_id.to_string(),
            label,
        });
    }

    result.sort_by_key(|user| user.account_id.parse::<u32>().unwrap_or(u32::MAX));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../tests/fixtures/steam/loginusers.vdf");

    #[test]
    fn maps_steam_ids_to_userdata_account_ids() {
        let users = parse_login_users(FIXTURE).expect("fixture should parse");

        assert_eq!(users.len(), 2);
        assert_eq!(
            users[0],
            LoginUser {
                account_id: "1".to_owned(),
                label: "Fixture Player".to_owned()
            }
        );
        assert_eq!(
            users[1],
            LoginUser {
                account_id: "2".to_owned(),
                label: "Second Player".to_owned()
            }
        );
    }

    #[test]
    fn falls_back_to_account_name_and_skips_invalid_ids() {
        let users = parse_login_users(
            r#"
            "users"
            {
                "76561197960265729"
                {
                    "AccountName" "fallback_user"
                    "PersonaName" ""
                }
                "76561197960265728"
                {
                    "PersonaName" "Anonymous"
                }
                "not-a-steam-id"
                {
                    "PersonaName" "Invalid"
                }
            }
            "#,
        )
        .expect("document should parse");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].account_id, "1");
        assert_eq!(users[0].label, "fallback_user");
    }

    #[test]
    fn returns_empty_without_a_users_root() {
        let users = parse_login_users("\"other\" \"value\"").expect("document should parse");

        assert!(users.is_empty());
    }
}
