//! Read per-shortcut compatibility settings from the live Steam client.
//!
//! `strCompatToolName` reports the internal tool identifier, not a display
//! label. Empty and Steam's "default" sentinels mean no tool is forced.

use std::collections::HashSet;
use std::time::Duration;

use serde::Deserialize;

use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::js;
use super::models::{LiveCompatibilityState, LiveCompatibilityTool};

const READ_TIMEOUT: Duration = Duration::from_secs(15);
const DEFAULT_TOKENS: [&str; 4] = ["default", "proton_default", "steam_default", ""];

pub fn read_script(app_id: u32) -> String {
    let body = r#"
return (async () => {
  const appId = __DECKLINK_APP_ID__;
  const overview = typeof appStore !== "undefined" && appStore
    ? appStore.GetAppOverviewByAppID(appId)
    : null;
  let isShortcut = false;
  try {
    isShortcut = !!(overview && typeof overview.BIsShortcut === "function" && overview.BIsShortcut());
  } catch (_) {
    isShortcut = false;
  }
  if (!isShortcut) {
    return { isShortcut: false, available: [] };
  }

  const hasDetails = (value) => !!value && (
    typeof value.strCompatToolName === "string"
    || typeof value.strCompatToolDisplayName === "string"
    || typeof value.strShortcutExe === "string"
  );
  let cachedDetails = null;
  try {
    cachedDetails = appDetailsStore.GetAppDetails(appId);
  } catch (_) {
    cachedDetails = null;
  }

  const details = hasDetails(cachedDetails)
    ? cachedDetails
    : await new Promise((resolve) => {
        let registration;
        let settled = false;
        const finish = (value) => {
          if (settled) return;
          settled = true;
          try { registration?.unregister(); } catch (_) {}
          resolve(value);
        };
        try {
          registration = SteamClient.Apps.RegisterForAppDetails(appId, (value) => {
            if (hasDetails(value)) finish(value);
          });
        } catch (_) {
          finish(null);
        }
        setTimeout(() => finish(null), 2500);
      });

  let available = [];
  let availableError = "";
  let managerSelected = "";
  let managerAvailable = false;
  try {
    const manager = await __decklinkReadCompatManager(appId);
    available = manager.tools;
    managerSelected = manager.selectedToolIdentifier || "";
    managerAvailable = true;
  } catch (error) {
    available = [];
    availableError = error?.message ? String(error.message) : String(error);
  }

  return {
    isShortcut: true,
    detailsName: details?.strCompatToolName ?? "",
    detailsDisplayName: details?.strCompatToolDisplayName ?? "",
    overviewName: overview?.compat_tool_name ?? overview?.strCompatToolName ?? "",
    overviewDisplayName: overview?.compat_tool_display_name ?? overview?.strCompatToolDisplayName ?? "",
    managerSelected,
    managerAvailable,
    available: Array.isArray(available) ? available : [],
    availableError
  };
})();
"#
    .replace("__DECKLINK_APP_ID__", &app_id.to_string());

    js::with_compat_helpers(&body)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompatibilityWire {
    #[serde(default)]
    is_shortcut: bool,
    #[serde(default)]
    details_name: String,
    #[serde(default)]
    details_display_name: String,
    #[serde(default)]
    overview_name: String,
    #[serde(default)]
    overview_display_name: String,
    #[serde(default)]
    manager_selected: String,
    #[serde(default)]
    manager_available: bool,
    #[serde(default)]
    available: Vec<ToolWire>,
    #[serde(default)]
    available_error: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolWire {
    #[serde(default, rename = "strToolName")]
    tool_name: String,
    #[serde(default, rename = "strDisplayName")]
    display_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManagerWire {
    #[serde(default)]
    selected_tool_identifier: String,
    #[serde(default)]
    default_tool_identifier: String,
    #[serde(default)]
    tools: Vec<ToolWire>,
}

#[derive(Debug)]
pub struct ManagerState {
    pub selected_tool_name: Option<String>,
    pub default_tool_name: Option<String>,
    pub tools: Vec<LiveCompatibilityTool>,
}

pub async fn read_manager(target: &CdpTarget, app_id: u32) -> Result<ManagerState, LiveError> {
    let mut session = connection::Session::open(target).await?;
    read_manager_with(&mut session, app_id).await
}

pub(crate) async fn read_manager_with(
    session: &mut connection::Session,
    app_id: u32,
) -> Result<ManagerState, LiveError> {
    let body = r#"
return (async () => await __decklinkReadCompatManager(__DECKLINK_APP_ID__))();
"#
    .replace("__DECKLINK_APP_ID__", &app_id.to_string());
    let script = js::with_compat_helpers(&body);
    let value = session.evaluate(&script, READ_TIMEOUT).await?;
    parse_manager(value)
}

fn parse_manager(value: serde_json::Value) -> Result<ManagerState, LiveError> {
    let wire: ManagerWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected compatibility manager response: {error}"
        ))
    })?;

    Ok(ManagerState {
        selected_tool_name: normalize_tool_name(&wire.selected_tool_identifier),
        default_tool_name: normalize_tool_name(&wire.default_tool_identifier),
        tools: normalize_tools(wire.tools),
    })
}

pub async fn read(target: &CdpTarget, app_id: u32) -> Result<LiveCompatibilityState, LiveError> {
    let value = connection::evaluate(target, &read_script(app_id), READ_TIMEOUT).await?;
    let mut wire: CompatibilityWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected compatibility response: {error}"
        ))
    })?;

    if !wire.is_shortcut {
        return Err(LiveError::new(
            "steam_not_a_shortcut",
            "That AppID is not a non-Steam shortcut, so DeckLink will not change its settings.",
            false,
        ));
    }

    let available_tools = normalize_tools(std::mem::take(&mut wire.available));
    let forced = forced_tool(&wire, &available_tools);

    let mut warnings = Vec::new();
    if available_tools.is_empty() {
        if wire.available_error.trim().is_empty() {
            warnings.push(
                "Steam returned no available compatibility tools for this shortcut.".to_owned(),
            );
        } else {
            warnings.push(
                "Steam's compatibility tool catalog could not be read. The forced tool state is still shown."
                    .to_owned(),
            );
        }
    }

    let (forced_tool_name, forced_tool_display_name) = match forced {
        Some((name, display)) => (Some(name), Some(display)),
        None => (None, None),
    };

    Ok(LiveCompatibilityState {
        app_id,
        using_default: forced_tool_name.is_none(),
        forced_tool_name,
        forced_tool_display_name,
        available_tools,
        warnings,
    })
}

fn forced_tool(
    wire: &CompatibilityWire,
    available_tools: &[LiveCompatibilityTool],
) -> Option<(String, String)> {
    if wire.manager_available {
        normalize_tool_name(&wire.manager_selected).map(|name| {
            let display = available_tools
                .iter()
                .find(|tool| tool.tool_name == name)
                .map(|tool| tool.display_name.clone())
                .unwrap_or_else(|| name.clone());
            (name, display)
        })
    } else {
        first_forced_tool([
            (wire.details_name.clone(), wire.details_display_name.clone()),
            (
                wire.overview_name.clone(),
                wire.overview_display_name.clone(),
            ),
        ])
    }
}

fn first_forced_tool<const N: usize>(
    candidates: [(String, String); N],
) -> Option<(String, String)> {
    candidates.into_iter().find_map(|(name, display)| {
        let name = normalize_tool_name(&name)?;
        let display = display.trim();
        let display = if display.is_empty() {
            name.clone()
        } else {
            display.to_owned()
        };
        Some((name, display))
    })
}

fn normalize_tool_name(value: &str) -> Option<String> {
    let value = value.trim();
    if DEFAULT_TOKENS
        .iter()
        .any(|token| value.eq_ignore_ascii_case(token))
    {
        None
    } else {
        Some(value.to_owned())
    }
}

fn normalize_tools(tools: Vec<ToolWire>) -> Vec<LiveCompatibilityTool> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for tool in tools {
        let Some(name) = normalize_tool_name(&tool.tool_name) else {
            continue;
        };
        if !seen.insert(name.clone()) {
            continue;
        }
        let display = tool.display_name.trim();
        result.push(LiveCompatibilityTool {
            display_name: if display.is_empty() {
                name.clone()
            } else {
                display.to_owned()
            },
            tool_name: name,
        });
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treats_steam_default_sentinels_as_default_behaviour() {
        assert_eq!(normalize_tool_name(""), None);
        assert_eq!(normalize_tool_name(" default "), None);
        assert_eq!(normalize_tool_name("proton_default"), None);
        assert_eq!(normalize_tool_name("steam_default"), None);
        assert_eq!(
            normalize_tool_name("proton_experimental"),
            Some("proton_experimental".to_owned())
        );
    }

    #[test]
    fn prefers_the_first_real_tool_over_a_sentinel() {
        assert_eq!(
            first_forced_tool([
                ("default".to_owned(), "Default".to_owned()),
                ("proton_9".to_owned(), "Proton 9.0".to_owned()),
            ]),
            Some(("proton_9".to_owned(), "Proton 9.0".to_owned()))
        );
    }

    #[test]
    fn deduplicates_tools_and_falls_back_to_the_internal_name() {
        let tools = normalize_tools(vec![
            ToolWire {
                tool_name: "proton_experimental".to_owned(),
                display_name: "Proton Experimental".to_owned(),
            },
            ToolWire {
                tool_name: "proton_experimental".to_owned(),
                display_name: "Duplicate".to_owned(),
            },
            ToolWire {
                tool_name: "GE-Proton9-20".to_owned(),
                display_name: String::new(),
            },
            ToolWire {
                tool_name: String::new(),
                display_name: "None".to_owned(),
            },
        ]);

        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0].display_name, "Proton Experimental");
        assert_eq!(tools[1].display_name, "GE-Proton9-20");
    }

    #[test]
    fn builds_a_numeric_script_without_string_interpolation() {
        let script = read_script(2_147_483_648);

        assert!(script.contains("const appId = 2147483648;"));
        assert!(!script.contains("AppId = \""));
    }

    fn wire(
        manager_available: bool,
        manager_selected: &str,
        details_name: &str,
    ) -> CompatibilityWire {
        CompatibilityWire {
            is_shortcut: true,
            details_name: details_name.to_owned(),
            details_display_name: details_name.to_owned(),
            overview_name: String::new(),
            overview_display_name: String::new(),
            manager_selected: manager_selected.to_owned(),
            manager_available,
            available: Vec::new(),
            available_error: String::new(),
        }
    }

    #[test]
    fn trusts_an_empty_manager_selection_even_when_details_show_a_default() {
        let wire = wire(true, "", "proton_experimental");

        assert_eq!(forced_tool(&wire, &[]), None);
    }

    #[test]
    fn uses_a_manager_selected_tool_over_stale_details() {
        let wire = wire(true, "proton_9", "proton_experimental");
        let tools = vec![LiveCompatibilityTool {
            tool_name: "proton_9".to_owned(),
            display_name: "Proton 9.0".to_owned(),
        }];

        assert_eq!(
            forced_tool(&wire, &tools),
            Some(("proton_9".to_owned(), "Proton 9.0".to_owned()))
        );
    }

    #[test]
    fn falls_back_to_details_when_the_manager_is_unavailable() {
        let wire = wire(false, "", "proton_experimental");

        assert_eq!(
            forced_tool(&wire, &[]),
            Some((
                "proton_experimental".to_owned(),
                "proton_experimental".to_owned()
            ))
        );
    }
}
