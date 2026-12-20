//! Read non-Steam shortcuts from the running Steam client.
//!
//! Steam's `SteamClient.Apps` API is the source of truth here. The offline
//! `shortcuts.vdf` reader remains useful when Steam is closed, but it cannot
//! observe unsaved live changes.

use std::time::Duration;

use serde::Deserialize;

use crate::steam::identity::unquote_executable;

use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::models::LiveShortcut;

const READ_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_LIVE_SHORTCUTS: usize = 5_000;

const READ_SHORTCUTS_SCRIPT: &str = r#"(async () => {
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const hasDetails = (details) => !!details && (
    typeof details.strShortcutExe === "string"
    || typeof details.strShortcutStartDir === "string"
    || typeof details.strShortcutLaunchOptions === "string"
    || typeof details.strDisplayName === "string"
  );
  const apps = Array.isArray(appStore.allApps)
    ? appStore.allApps.filter((app) => {
        try {
          return typeof app.BIsShortcut === "function" && app.BIsShortcut();
        } catch (_) {
          return false;
        }
      })
    : [];

  const shortcuts = [];
  let truncated = false;

  for (const app of apps) {
    if (shortcuts.length >= 5000) {
      truncated = true;
      break;
    }

    let details = appDetailsStore.GetAppDetails(app.appid);
    if (!hasDetails(details) && typeof appDetailsStore.RequestAppDetails === "function") {
      appDetailsStore.RequestAppDetails(app.appid);
      for (let attempt = 0; attempt < 15 && !hasDetails(details); attempt += 1) {
        await sleep(100);
        details = appDetailsStore.GetAppDetails(app.appid);
      }
    }

    shortcuts.push({
      appid: app.appid >>> 0,
      appName: details?.strDisplayName ?? app.display_name ?? "",
      exe: details?.strShortcutExe ?? "",
      startDir: details?.strShortcutStartDir ?? "",
      launchOptions: details?.strShortcutLaunchOptions ?? "",
      shortcutPath: details?.strShortcutPath ?? ""
    });
  }

  return { shortcuts, truncated };
})()"#;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShortcutWire {
    appid: u32,
    #[serde(default)]
    app_name: String,
    #[serde(default)]
    exe: String,
    #[serde(default)]
    start_dir: String,
    #[serde(default)]
    launch_options: String,
    #[serde(default)]
    shortcut_path: String,
}

#[derive(Debug, Deserialize)]
struct ShortcutListWire {
    #[serde(default)]
    shortcuts: Vec<ShortcutWire>,
    #[serde(default)]
    truncated: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OneWire {
    #[serde(default)]
    found: bool,
    #[serde(default)]
    app_name: String,
    #[serde(default)]
    exe: String,
    #[serde(default)]
    start_dir: String,
    #[serde(default)]
    launch_options: String,
    #[serde(default)]
    shortcut_path: String,
}

pub struct ReadShortcuts {
    pub shortcuts: Vec<LiveShortcut>,
    pub warnings: Vec<String>,
}

pub async fn read_one(target: &CdpTarget, app_id: u32) -> Result<Option<LiveShortcut>, LiveError> {
    let mut session = connection::Session::open(target).await?;
    read_one_with(&mut session, app_id).await
}

pub(crate) async fn read_one_with(
    session: &mut connection::Session,
    app_id: u32,
) -> Result<Option<LiveShortcut>, LiveError> {
    let script = read_one_script(app_id);
    let value = session.evaluate(&script, READ_TIMEOUT).await?;
    parse_one(app_id, value)
}

fn parse_one(app_id: u32, value: serde_json::Value) -> Result<Option<LiveShortcut>, LiveError> {
    let wire: OneWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected shortcut response: {error}"
        ))
    })?;

    if !wire.found {
        return Ok(None);
    }

    Ok(Some(LiveShortcut {
        app_id,
        app_name: wire.app_name,
        executable: unquote_executable(&wire.exe).to_owned(),
        stored_executable: wire.exe,
        start_dir: wire.start_dir,
        launch_options: wire.launch_options,
        shortcut_path: wire.shortcut_path,
    }))
}

fn read_one_script(app_id: u32) -> String {
    format!(
        r#"(async () => {{
  const appId = {app_id};
  const overview = typeof appStore !== "undefined" && appStore
    ? appStore.GetAppOverviewByAppID(appId)
    : null;
  if (!overview) return {{ found: false }};
  let isShortcut = false;
  try {{
    isShortcut = typeof overview.BIsShortcut === "function" && overview.BIsShortcut();
  }} catch (_) {{
    isShortcut = false;
  }}
  if (!isShortcut) return {{ found: false }};

  let cached = null;
  try {{ cached = appDetailsStore.GetAppDetails(appId); }} catch (_) {{}}
  const hasDetails = (value) => !!value && (
    typeof value.strShortcutExe === "string"
    || typeof value.strShortcutStartDir === "string"
    || typeof value.strShortcutLaunchOptions === "string"
    || typeof value.strDisplayName === "string"
  );
  const fresh = await new Promise((resolve) => {{
    let registration;
    let settled = false;
    const finish = (value) => {{
      if (settled) return;
      settled = true;
      try {{ registration?.unregister(); }} catch (_) {{}}
      resolve(value);
    }};
    try {{
      registration = SteamClient.Apps.RegisterForAppDetails(appId, (value) => {{
        if (hasDetails(value)) finish(value);
      }});
    }} catch (_) {{
      finish(null);
    }}
    setTimeout(() => finish(null), 2000);
  }});
  const details = hasDetails(fresh) ? fresh : cached;

  return {{
    found: true,
    appName: overview.display_name ?? details?.strDisplayName ?? "",
    exe: details?.strShortcutExe ?? "",
    startDir: details?.strShortcutStartDir ?? "",
    launchOptions: details?.strShortcutLaunchOptions ?? "",
    shortcutPath: details?.strShortcutPath ?? ""
  }};
}})()"#
    )
}

pub async fn read(target: &CdpTarget) -> Result<ReadShortcuts, LiveError> {
    let value = connection::evaluate(target, READ_SHORTCUTS_SCRIPT, READ_TIMEOUT).await?;
    let wire: ShortcutListWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected shortcut list: {error}"
        ))
    })?;

    let mut warnings = Vec::new();
    if wire.truncated {
        warnings.push(format!(
            "Steam has more than {MAX_LIVE_SHORTCUTS} non-Steam shortcuts; only the first {MAX_LIVE_SHORTCUTS} are shown."
        ));
    }

    let shortcuts = wire
        .shortcuts
        .into_iter()
        .filter(|shortcut| shortcut.appid != 0)
        .map(|shortcut| LiveShortcut {
            app_id: shortcut.appid,
            app_name: shortcut.app_name,
            executable: unquote_executable(&shortcut.exe).to_owned(),
            stored_executable: shortcut.exe,
            start_dir: shortcut.start_dir,
            launch_options: shortcut.launch_options,
            shortcut_path: shortcut.shortcut_path,
        })
        .collect();

    Ok(ReadShortcuts {
        shortcuts,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_the_outer_quotes_steam_adds() {
        assert_eq!(
            unquote_executable("\"/games/My Game/game\""),
            "/games/My Game/game"
        );
        assert_eq!(
            unquote_executable("/games/My Game/game"),
            "/games/My Game/game"
        );
        assert_eq!(unquote_executable("\""), "\"");
        assert_eq!(
            unquote_executable("\"/games/a\\\"b/game\""),
            "/games/a\\\"b/game"
        );
    }

    #[test]
    fn parses_a_shortcut_payload_and_drops_zero_app_ids() {
        let wire: ShortcutListWire = serde_json::from_value(serde_json::json!({
            "shortcuts": [
                {
                    "appid": 2147483648_u64,
                    "appName": "Game",
                    "exe": "\"/games/game\"",
                    "startDir": "/games",
                    "launchOptions": "-flag",
                    "shortcutPath": "/steam/userdata/1/config/shortcuts.vdf"
                },
                {
                    "appid": 0,
                    "appName": "Invalid"
                }
            ],
            "truncated": false
        }))
        .expect("payload");

        assert_eq!(wire.shortcuts.len(), 2);
        assert_eq!(wire.shortcuts[0].appid, 2_147_483_648);
        assert_eq!(unquote_executable(&wire.shortcuts[0].exe), "/games/game");
        assert!(wire.shortcuts.iter().any(|shortcut| shortcut.appid == 0));
    }
}
