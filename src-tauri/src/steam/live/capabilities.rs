//! Runtime capability detection.
//!
//! Steam's APIs are not a stable contract. DeckLink probes the running client
//! and disables individual operations instead of assuming a client build or a
//! community type definition still matches.

use std::time::Duration;

use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::js;
use super::models::SteamCapabilities;

const CAPABILITY_TIMEOUT: Duration = Duration::from_secs(8);

const CAPABILITIES_BODY: &str = r#"
return (async () => {
  const client = typeof SteamClient !== "undefined" ? SteamClient : undefined;
  const apps = client && client.Apps ? client.Apps : undefined;
  const settings = client && client.Settings ? client.Settings : undefined;
  const has = (object, name) => !!object && typeof object[name] === "function";
  const hasAppStore = typeof appStore !== "undefined"
    && !!appStore
    && Array.isArray(appStore.allApps)
    && has(appStore, "GetAppOverviewByAppID");
  const hasDetailsStore = typeof appDetailsStore !== "undefined"
    && !!appDetailsStore
    && has(appDetailsStore, "GetAppDetails");

  let hasCompatManager = false;
  try {
    hasCompatManager = !!(await __decklinkCompatService());
  } catch (_) {
    hasCompatManager = false;
  }

  return {
    listShortcuts: !!client && hasAppStore && hasDetailsStore,
    addShortcut: has(apps, "AddShortcut"),
    updateShortcut: ["SetShortcutName", "SetShortcutExe", "SetShortcutStartDir", "SetShortcutLaunchOptions"]
      .every((name) => has(apps, name)),
    removeShortcut: has(apps, "RemoveShortcut"),
    listCompatibilityTools: hasCompatManager
      || has(apps, "GetAvailableCompatTools")
      || has(settings, "GetGlobalCompatTools"),
    readCompatibilitySettings: has(apps, "RegisterForAppDetails") && hasDetailsStore,
    setCompatibilityTool: has(apps, "SpecifyCompatTool"),
    resetCompatibilityTool: has(apps, "ClearProton") || has(apps, "SpecifyCompatTool"),
    setArtwork: has(apps, "SetCustomArtworkForApp"),
    removeArtwork: has(apps, "ClearCustomArtworkForApp")
  };
})();
"#;

pub async fn probe(target: &CdpTarget) -> Result<SteamCapabilities, LiveError> {
    let script = js::with_compat_helpers(CAPABILITIES_BODY);
    let value = connection::evaluate(target, &script, CAPABILITY_TIMEOUT).await?;
    serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected capability response: {error}"
        ))
    })
}

pub fn is_usable(capabilities: &SteamCapabilities) -> bool {
    capabilities.list_shortcuts
        || capabilities.add_shortcut
        || capabilities.update_shortcut
        || capabilities.remove_shortcut
        || capabilities.list_compatibility_tools
        || capabilities.read_compatibility_settings
        || capabilities.set_compatibility_tool
        || capabilities.reset_compatibility_tool
        || capabilities.set_artwork
        || capabilities.remove_artwork
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_partial_capability_response_with_safe_defaults() {
        let capabilities: SteamCapabilities = serde_json::from_value(serde_json::json!({
            "listShortcuts": true,
            "addShortcut": true
        }))
        .expect("capabilities");

        assert!(capabilities.list_shortcuts);
        assert!(capabilities.add_shortcut);
        assert!(!capabilities.remove_shortcut);
        assert!(!capabilities.set_artwork);
        assert!(is_usable(&capabilities));
    }

    #[test]
    fn rejects_an_empty_client_as_unusable() {
        assert!(!is_usable(&SteamCapabilities::default()));
    }

    #[test]
    fn accepts_a_client_that_only_exposes_compatibility_operations() {
        let capabilities = SteamCapabilities {
            set_compatibility_tool: true,
            ..SteamCapabilities::default()
        };

        assert!(is_usable(&capabilities));
    }

    #[test]
    fn probes_the_internal_compat_manager_service() {
        let script = js::with_compat_helpers(CAPABILITIES_BODY);

        assert!(script.contains("__decklinkCompatService"));
        assert!(script.contains("listCompatibilityTools"));
    }
}
