//! Fixed JavaScript bodies for live shortcut writes.
//!
//! User-controlled values are encoded by Rust as JSON string literals before
//! they reach these bodies. The scripts never concatenate raw user input.

use super::errors::LiveError;
use super::protocol::js_string;

pub(super) fn create_script(
    name: &str,
    executable: &str,
    start_dir: &str,
    launch_options: &str,
) -> Result<String, LiveError> {
    let mut script = String::from("(async () => {\n  const name = ");
    script.push_str(&js_string(name)?);
    script.push_str(";\n  const executable = ");
    script.push_str(&js_string(executable)?);
    script.push_str(";\n  const startDir = ");
    script.push_str(&js_string(start_dir)?);
    script.push_str(";\n  const launchOptions = ");
    script.push_str(&js_string(launch_options)?);
    script.push_str(CREATE_SCRIPT_BODY);
    Ok(script)
}

pub(super) fn update_script(
    app_id: u32,
    expected_name: &str,
    name: &str,
    executable: &str,
    start_dir: &str,
    launch_options: &str,
) -> Result<String, LiveError> {
    let mut script = format!("(async () => {{\n  const appId = {app_id};\n  const expectedName = ");
    script.push_str(&js_string(expected_name)?);
    script.push_str(";\n  const name = ");
    script.push_str(&js_string(name)?);
    script.push_str(";\n  const executable = ");
    script.push_str(&js_string(executable)?);
    script.push_str(";\n  const startDir = ");
    script.push_str(&js_string(start_dir)?);
    script.push_str(";\n  const launchOptions = ");
    script.push_str(&js_string(launch_options)?);
    script.push_str(UPDATE_SCRIPT_BODY);
    Ok(script)
}

pub(super) fn remove_script(app_id: u32, expected_name: &str) -> Result<String, LiveError> {
    let mut script = format!("(async () => {{\n  const appId = {app_id};\n  const expectedName = ");
    script.push_str(&js_string(expected_name)?);
    script.push_str(REMOVE_SCRIPT_BODY);
    Ok(script)
}

const CREATE_SCRIPT_BODY: &str = r#";
  const quote = (value) => `"${String(value).replace(/^"|"$/g, "")}"`;
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const attemptWrite = (action) => {
    try { action(); return ""; }
    catch (error) { return String(error?.message ?? error); }
  };

  let appId = await SteamClient.Apps.AddShortcut(name, executable, "", "");
  if (!appId) appId = await SteamClient.Apps.AddShortcut(name, quote(executable), "", "");
  appId = appId >>> 0;
  if (!appId) throw new Error("Steam did not create the shortcut");

  let overview = null;
  for (let attempt = 0; attempt < 50 && !overview; attempt += 1) {
    overview = appStore.GetAppOverviewByAppID(appId);
    if (!overview) await sleep(100);
  }

  const writeErrors = [];
  for (const action of [
    () => SteamClient.Apps.SetShortcutName(appId, name),
    () => SteamClient.Apps.SetShortcutExe(appId, quote(executable)),
    () => SteamClient.Apps.SetShortcutStartDir(appId, startDir),
    () => SteamClient.Apps.SetShortcutLaunchOptions(appId, launchOptions)
  ]) {
    const error = attemptWrite(action);
    if (error) writeErrors.push(error);
  }

  for (let attempt = 0; attempt < 20; attempt += 1) {
    await sleep(100);
    overview = appStore.GetAppOverviewByAppID(appId);
    if (overview && overview.display_name === name) break;
  }

  return {
    appId,
    overviewFound: !!overview,
    overviewName: overview?.display_name ?? "",
    writeErrors
  };
})()"#;

const UPDATE_SCRIPT_BODY: &str = r#";
  const quote = (value) => `"${String(value).replace(/^"|"$/g, "")}"`;
  const attemptWrite = (action) => {
    try { action(); return ""; }
    catch (error) { return String(error?.message ?? error); }
  };

  const overview = appStore.GetAppOverviewByAppID(appId);
  if (!overview || typeof overview.BIsShortcut !== "function" || !overview.BIsShortcut()) {
    throw new Error("That AppID is not a non-Steam shortcut");
  }
  if (overview.display_name !== expectedName) {
    throw new Error("That shortcut changed since DeckLink loaded it");
  }

  const writeErrors = [];
  for (const action of [
    () => SteamClient.Apps.SetShortcutName(appId, name),
    () => SteamClient.Apps.SetShortcutExe(appId, quote(executable)),
    () => SteamClient.Apps.SetShortcutStartDir(appId, startDir),
    () => SteamClient.Apps.SetShortcutLaunchOptions(appId, launchOptions)
  ]) {
    const error = attemptWrite(action);
    if (error) writeErrors.push(error);
  }

  return { writeErrors };
})()"#;

const REMOVE_SCRIPT_BODY: &str = r#";
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const overview = appStore.GetAppOverviewByAppID(appId);
  if (!overview) return { stillPresent: false };
  if (typeof overview.BIsShortcut !== "function" || !overview.BIsShortcut()) {
    throw new Error("That AppID is not a non-Steam shortcut");
  }
  if (overview.display_name !== expectedName) {
    throw new Error("That shortcut changed since DeckLink loaded it");
  }

  await SteamClient.Apps.RemoveShortcut(appId);
  for (let attempt = 0; attempt < 50; attempt += 1) {
    if (!appStore.GetAppOverviewByAppID(appId)) break;
    await sleep(100);
  }
  return { stillPresent: !!appStore.GetAppOverviewByAppID(appId) };
})()"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_user_strings_as_literals_in_create_scripts() {
        let script = create_script(
            "My \"Game\"",
            "/games/My Game/game",
            "/games/My Game",
            "-windowed",
        )
        .expect("script");

        assert!(script.contains(r#""My \"Game\"""#));
        assert!(script.contains(r#""/games/My Game/game""#));
        assert!(script.contains("AddShortcut"));
        assert!(!script.contains("__DECKLINK_"));
    }

    #[test]
    fn encodes_expected_name_and_fields_in_update_scripts() {
        let script = update_script(
            42,
            "Old \"Name\"",
            "My \"Game\"",
            "/games/My Game/game",
            "/games/My Game",
            "-windowed",
        )
        .expect("script");

        assert!(script.contains("const appId = 42;"));
        assert!(script.contains(r#"const expectedName = "Old \"Name\"""#));
        assert!(script.contains(r#"const executable = "/games/My Game/game";"#));
    }

    #[test]
    fn encodes_expected_name_in_remove_scripts() {
        let script = remove_script(42, "Old \"Name\"").expect("script");

        assert!(script.contains("const appId = 42;"));
        assert!(script.contains(r#"const expectedName = "Old \"Name\"""#));
        assert!(script.contains("RemoveShortcut"));
    }
}
