//! Validated live compatibility-tool changes with read-back verification.

use std::time::Duration;

use serde::Deserialize;

use crate::steam::compatibility::validate_compatibility_tool;

use super::compatibility::{self, ManagerState};
use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::models::{LiveCompatibilityWriteResult, LiveShortcut};
use super::protocol::js_string;
use super::shortcuts;

const WRITE_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetWire {
    #[serde(default)]
    clear_available: bool,
    #[serde(default)]
    write_errors: Vec<String>,
}

pub async fn set(
    target: &CdpTarget,
    app_id: u32,
    tool_name: &str,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    if app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }
    require_current_shortcut(target, app_id).await?;

    let tool_name = validate_compatibility_tool(tool_name)
        .map_err(LiveError::invalid_request)?
        .ok_or_else(|| LiveError::invalid_request("Choose a compatibility tool to apply."))?;

    let state = apply_tool(target, app_id, &tool_name).await?;
    let mut warnings = Vec::new();
    let mut verified = state.selected_tool_name.as_deref() == Some(tool_name.as_str());

    if !verified && let Ok(readback) = compatibility::read(target, app_id).await {
        verified = readback.forced_tool_name.as_deref() == Some(tool_name.as_str());
    }
    if !verified {
        warnings.push(
            "Steam accepted the compatibility request but did not read back the selected tool."
                .to_owned(),
        );
    }

    Ok(result_for(app_id, state, verified, warnings))
}

pub async fn reset(
    target: &CdpTarget,
    app_id: u32,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    if app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }
    require_current_shortcut(target, app_id).await?;

    let before = compatibility::read_manager(target, app_id).await?;
    if before.selected_tool_name.is_none() {
        return Ok(result_for(app_id, before, true, Vec::new()));
    }

    let script = reset_script(app_id);
    let value = connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
    let wire: ResetWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected compatibility reset response: {error}"
        ))
    })?;

    let mut warnings = wire.write_errors;
    let mut state = wait_for_selection(target, app_id, None).await?;

    if state.selected_tool_name.is_some() && wire.clear_available {
        let script = clear_script(app_id);
        let value = connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
        let clear: ResetWire = serde_json::from_value(value).map_err(|error| {
            LiveError::invalid_response(format!(
                "Steam returned an unexpected compatibility clear response: {error}"
            ))
        })?;
        warnings.extend(clear.write_errors);
        state = wait_for_selection(target, app_id, None).await?;
    }

    let verified = state.selected_tool_name.is_none();
    if !verified {
        warnings.push(
            "Steam did not confirm that the shortcut is back on its default compatibility behaviour."
                .to_owned(),
        );
    }

    Ok(result_for(app_id, state, verified, warnings))
}

pub(crate) async fn apply_tool(
    target: &CdpTarget,
    app_id: u32,
    tool_name: &str,
) -> Result<ManagerState, LiveError> {
    let tool_name = validate_compatibility_tool(tool_name)
        .map_err(LiveError::invalid_request)?
        .ok_or_else(|| LiveError::invalid_request("Choose a compatibility tool to apply."))?;

    let before = compatibility::read_manager(target, app_id).await?;
    if before.selected_tool_name.as_deref() == Some(tool_name.as_str()) {
        return Ok(before);
    }
    if !before.tools.iter().any(|tool| tool.tool_name == tool_name) {
        return Err(LiveError::new(
            "steam_compatibility_tool_unavailable",
            "That compatibility tool is not registered with the running Steam client.",
            false,
        ));
    }

    let script = set_script(app_id, &tool_name)?;
    connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
    wait_for_selection(target, app_id, Some(&tool_name)).await
}

async fn wait_for_selection(
    target: &CdpTarget,
    app_id: u32,
    expected: Option<&str>,
) -> Result<ManagerState, LiveError> {
    let mut session = connection::Session::open(target).await?;
    let mut state = compatibility::read_manager_with(&mut session, app_id).await?;
    for attempt in 0..15 {
        if state.selected_tool_name.as_deref() == expected {
            return Ok(state);
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
        state = compatibility::read_manager_with(&mut session, app_id).await?;
        if attempt == 14 {
            break;
        }
    }
    Ok(state)
}

fn result_for(
    app_id: u32,
    state: ManagerState,
    verified: bool,
    warnings: Vec<String>,
) -> LiveCompatibilityWriteResult {
    let display_name = state.selected_tool_name.as_ref().and_then(|name| {
        state
            .tools
            .iter()
            .find(|tool| &tool.tool_name == name)
            .map(|tool| tool.display_name.clone())
    });
    let using_default = state.selected_tool_name.is_none();
    LiveCompatibilityWriteResult {
        app_id,
        forced_tool_name: state.selected_tool_name,
        forced_tool_display_name: display_name,
        using_default,
        verified,
        warnings,
    }
}

async fn require_current_shortcut(
    target: &CdpTarget,
    app_id: u32,
) -> Result<LiveShortcut, LiveError> {
    shortcuts::read_one(target, app_id).await?.ok_or_else(|| {
        LiveError::new(
            "steam_shortcut_missing",
            "That non-Steam shortcut is no longer in Steam. Refresh the live list.",
            true,
        )
    })
}

fn set_script(app_id: u32, tool_name: &str) -> Result<String, LiveError> {
    let mut script = format!("(async () => {{\n  const appId = {app_id};\n  const toolName = ");
    script.push_str(&js_string(tool_name)?);
    script.push_str(
        r#";
  await SteamClient.Apps.SpecifyCompatTool(appId, toolName);
  return { ok: true };
})()"#,
    );
    Ok(script)
}

fn reset_script(app_id: u32) -> String {
    format!(
        r#"(async () => {{
  const appId = {app_id};
  const writeErrors = [];
  try {{ await SteamClient.Apps.SpecifyCompatTool(appId, ""); }}
  catch (error) {{ writeErrors.push(String(error?.message ?? error)); }}
  return {{
    clearAvailable: typeof SteamClient.Apps.ClearProton === "function",
    writeErrors
  }};
}})()"#
    )
}

fn clear_script(app_id: u32) -> String {
    format!(
        r#"(async () => {{
  const appId = {app_id};
  const writeErrors = [];
  try {{
    if (typeof SteamClient.Apps.ClearProton === "function") {{
      await SteamClient.Apps.ClearProton(appId);
    }} else {{
      writeErrors.push("Steam does not expose ClearProton");
    }}
  }} catch (error) {{
    writeErrors.push(String(error?.message ?? error));
  }}
  return {{ clearAvailable: false, writeErrors }};
}})()"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_tool_names_as_literals() {
        let script = set_script(42, "Proton \"Stable\"").expect("script");

        assert!(script.contains("const appId = 42;"));
        assert!(script.contains(r#"const toolName = "Proton \"Stable\"";"#));
        assert!(script.contains("SpecifyCompatTool"));
    }

    #[test]
    fn reset_script_uses_an_empty_tool_name_and_checks_clear_proton() {
        let script = reset_script(42);

        assert!(script.contains("const appId = 42;"));
        assert!(script.contains(r#"SpecifyCompatTool(appId, "")"#));
        assert!(script.contains("ClearProton"));
    }
}
