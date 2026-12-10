//! Validated live shortcut creation, updates and removal.
//!
//! Every operation reads the current live state first, validates user input in
//! Rust, writes only the requested shortcut, then reads the result back. A
//! successful JavaScript call is never treated as success on its own.

use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

use crate::discovery::executable::ExecutableKind;
use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::steam::compatibility::validate_compatibility_tool;
use crate::steam::identity::{executable_key, title_key};

use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::models::{
    LiveShortcut, LiveShortcutDraft, LiveShortcutRemoval, LiveShortcutRemovalResult,
    LiveShortcutUpdate, LiveShortcutWriteResult,
};
use super::shortcut_scripts::{create_script, remove_script, update_script};
use super::shortcuts;

const WRITE_TIMEOUT: Duration = Duration::from_secs(25);
const VERIFY_DELAY: Duration = Duration::from_millis(150);

#[derive(Debug)]
struct ValidatedShortcut {
    name: String,
    executable: String,
    start_dir: String,
    launch_options: String,
    compatibility_tool: Option<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateWire {
    app_id: u32,
    #[serde(default)]
    overview_found: bool,
    #[serde(default)]
    overview_name: String,
    #[serde(default)]
    write_errors: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateWire {
    #[serde(default)]
    write_errors: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoveWire {
    #[serde(default)]
    still_present: bool,
}

pub async fn create(
    target: &CdpTarget,
    draft: LiveShortcutDraft,
) -> Result<LiveShortcutWriteResult, LiveError> {
    if !draft.confirm {
        return Err(LiveError::confirmation_required());
    }

    let validated = validate_draft(
        &draft.name,
        &draft.executable,
        &draft.start_dir,
        &draft.launch_options,
        &draft.compatibility_tool,
    )?;
    ensure_no_duplicate(target, None, &validated).await?;

    let script = create_script(
        &validated.name,
        &validated.executable,
        &validated.start_dir,
        &validated.launch_options,
    )?;
    let value = connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
    let wire: CreateWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected shortcut creation response: {error}"
        ))
    })?;

    if wire.app_id == 0 {
        return Err(LiveError::new(
            "steam_shortcut_create_failed",
            "Steam did not create the shortcut.",
            true,
        ));
    }

    let mut warnings = validated.warnings.clone();
    warnings.extend(wire.write_errors);
    if !wire.overview_found {
        warnings.push("Steam did not register the new shortcut in its library yet.".to_owned());
    } else if wire.overview_name != validated.name {
        warnings.push(format!(
            "Steam's library shows {:?} for the new shortcut.",
            wire.overview_name
        ));
    }

    let shortcut = wait_for_matching_shortcut(target, wire.app_id, &validated).await?;
    let mut verified = shortcut
        .as_ref()
        .is_some_and(|shortcut| matches_draft(shortcut, &validated));
    if shortcut.is_none() {
        warnings.push("The new shortcut could not be read back.".to_owned());
    } else if !verified {
        warnings.push("Steam read back different shortcut fields than DeckLink wrote.".to_owned());
    }

    if let Some(tool_name) = validated.compatibility_tool.as_deref() {
        match super::compatibility_write::apply_tool(target, wire.app_id, tool_name).await {
            Ok(state) => {
                let tool_verified = state.selected_tool_name.as_deref() == Some(tool_name);
                if !tool_verified {
                    verified = false;
                    warnings.push(
                        "The shortcut was created, but Steam did not confirm the compatibility tool."
                            .to_owned(),
                    );
                }
            }
            Err(error) => {
                verified = false;
                warnings.push(format!(
                    "The shortcut was created, but the compatibility tool was not applied: {}",
                    error.message
                ));
            }
        }
    }

    Ok(LiveShortcutWriteResult {
        app_id: wire.app_id,
        verified,
        shortcut,
        warnings,
    })
}

pub async fn update(
    target: &CdpTarget,
    update: LiveShortcutUpdate,
) -> Result<LiveShortcutWriteResult, LiveError> {
    if !update.confirm {
        return Err(LiveError::confirmation_required());
    }
    if update.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let current = require_current_shortcut(target, update.app_id).await?;
    if current.app_name != update.expected_name {
        return Err(LiveError::new(
            "steam_shortcut_changed",
            "That shortcut changed since it was loaded. Refresh the list before updating it.",
            true,
        ));
    }

    let validated = validate_draft(
        &update.name,
        &update.executable,
        &update.start_dir,
        &update.launch_options,
        &update.compatibility_tool,
    )?;
    ensure_no_duplicate(target, Some(update.app_id), &validated).await?;

    let script = update_script(
        update.app_id,
        &update.expected_name,
        &validated.name,
        &validated.executable,
        &validated.start_dir,
        &validated.launch_options,
    )?;
    let value = connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
    let wire: UpdateWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected shortcut update response: {error}"
        ))
    })?;

    let mut warnings = validated.warnings.clone();
    warnings.extend(wire.write_errors);

    let shortcut = wait_for_matching_shortcut(target, update.app_id, &validated).await?;
    let mut verified = shortcut
        .as_ref()
        .is_some_and(|shortcut| matches_draft(shortcut, &validated));
    if shortcut.is_none() {
        warnings.push("The updated shortcut could not be read back.".to_owned());
    } else if !verified {
        warnings.push("Steam read back different shortcut fields than DeckLink wrote.".to_owned());
    }

    if let Some(tool_name) = validated.compatibility_tool.as_deref() {
        match super::compatibility_write::apply_tool(target, update.app_id, tool_name).await {
            Ok(state) => {
                if state.selected_tool_name.as_deref() != Some(tool_name) {
                    verified = false;
                    warnings.push(
                        "The shortcut was updated, but Steam did not confirm the compatibility tool."
                            .to_owned(),
                    );
                }
            }
            Err(error) => {
                verified = false;
                warnings.push(format!(
                    "The shortcut was updated, but the compatibility tool was not applied: {}",
                    error.message
                ));
            }
        }
    }

    Ok(LiveShortcutWriteResult {
        app_id: update.app_id,
        verified,
        shortcut,
        warnings,
    })
}

pub async fn remove(
    target: &CdpTarget,
    removal: LiveShortcutRemoval,
) -> Result<LiveShortcutRemovalResult, LiveError> {
    if !removal.confirm {
        return Err(LiveError::confirmation_required());
    }
    if removal.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let current = require_current_shortcut(target, removal.app_id).await?;
    if current.app_name != removal.expected_name {
        return Err(LiveError::new(
            "steam_shortcut_changed",
            "That shortcut changed since it was loaded. Refresh the list before removing it.",
            true,
        ));
    }

    let script = remove_script(removal.app_id, &removal.expected_name)?;
    let value = connection::evaluate(target, &script, WRITE_TIMEOUT).await?;
    let wire: RemoveWire = serde_json::from_value(value).map_err(|error| {
        LiveError::invalid_response(format!(
            "Steam returned an unexpected shortcut removal response: {error}"
        ))
    })?;

    let mut warnings = Vec::new();
    if wire.still_present {
        warnings.push("Steam still reports the shortcut after the removal request.".to_owned());
    }

    let removed = wait_for_absence(target, removal.app_id).await?;
    if !removed {
        warnings.push("The shortcut is still in DeckLink's live shortcut list.".to_owned());
    }

    Ok(LiveShortcutRemovalResult {
        app_id: removal.app_id,
        removed,
        verified: removed,
        warnings,
    })
}

fn validate_draft(
    name: &str,
    executable: &str,
    start_dir: &str,
    launch_options: &str,
    compatibility_tool: &str,
) -> Result<ValidatedShortcut, LiveError> {
    let name = validate_title(name).map_err(LiveError::invalid_request)?;
    let executable = inspect_manual_executable(Path::new(executable.trim()))
        .map_err(LiveError::invalid_request)?;
    let start_dir = if start_dir.trim().is_empty() {
        executable.working_directory.clone()
    } else {
        validate_working_directory(Path::new(start_dir.trim()))
            .map_err(LiveError::invalid_request)?
    };
    let launch_options =
        validate_launch_options(launch_options).map_err(LiveError::invalid_request)?;
    let requested_tool =
        validate_compatibility_tool(compatibility_tool).map_err(LiveError::invalid_request)?;

    let mut warnings = Vec::new();
    let compatibility_tool = if executable.kind == ExecutableKind::WindowsPe {
        requested_tool
    } else {
        if requested_tool.is_some() {
            warnings.push(
                "Compatibility tools only apply to Windows executables; the selected tool was ignored."
                    .to_owned(),
            );
        }
        None
    };

    Ok(ValidatedShortcut {
        name,
        executable: executable.executable,
        start_dir,
        launch_options,
        compatibility_tool,
        warnings,
    })
}

async fn ensure_no_duplicate(
    target: &CdpTarget,
    app_id: Option<u32>,
    draft: &ValidatedShortcut,
) -> Result<(), LiveError> {
    let read = shortcuts::read(target).await?;
    let duplicate = read.shortcuts.into_iter().find(|shortcut| {
        Some(shortcut.app_id) != app_id
            && title_key(&shortcut.app_name) == title_key(&draft.name)
            && executable_key(&shortcut.executable) == executable_key(&draft.executable)
    });
    if duplicate.is_some() {
        return Err(LiveError::new(
            "steam_shortcut_duplicate",
            "That executable is already in Steam with the same display name.",
            false,
        ));
    }
    Ok(())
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

async fn wait_for_matching_shortcut(
    target: &CdpTarget,
    app_id: u32,
    draft: &ValidatedShortcut,
) -> Result<Option<LiveShortcut>, LiveError> {
    let mut session = connection::Session::open(target).await?;
    let mut last = None;
    for attempt in 0..15 {
        if attempt > 0 {
            tokio::time::sleep(VERIFY_DELAY).await;
        }
        if let Some(shortcut) = shortcuts::read_one_with(&mut session, app_id).await? {
            if matches_draft(&shortcut, draft) {
                return Ok(Some(shortcut));
            }
            last = Some(shortcut);
        }
    }
    Ok(last)
}

async fn wait_for_absence(target: &CdpTarget, app_id: u32) -> Result<bool, LiveError> {
    let mut session = connection::Session::open(target).await?;
    for attempt in 0..8 {
        if attempt > 0 {
            tokio::time::sleep(VERIFY_DELAY).await;
        }
        if shortcuts::read_one_with(&mut session, app_id)
            .await?
            .is_none()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn matches_draft(shortcut: &LiveShortcut, draft: &ValidatedShortcut) -> bool {
    shortcut.app_name == draft.name
        && shortcut.executable == draft.executable
        && shortcut.start_dir == draft.start_dir
        && shortcut.launch_options == draft.launch_options
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use serde_json::{Value, json};

    use super::*;
    use crate::steam::live::models::LiveShortcut;
    use crate::steam::live::test_support::{next_request_id, respond_value, target_with_server};

    fn draft() -> ValidatedShortcut {
        ValidatedShortcut {
            name: "My \"Game\"".to_owned(),
            executable: "/games/My Game/game".to_owned(),
            start_dir: "/games/My Game".to_owned(),
            launch_options: "-windowed".to_owned(),
            compatibility_tool: None,
            warnings: Vec::new(),
        }
    }

    fn write_draft() -> ValidatedShortcut {
        ValidatedShortcut {
            name: "My Game".to_owned(),
            executable: "/games/game".to_owned(),
            start_dir: "/games".to_owned(),
            launch_options: "-windowed".to_owned(),
            compatibility_tool: None,
            warnings: Vec::new(),
        }
    }

    fn shortcut_payload(app_id: u32, app_name: &str, executable: &str, start_dir: &str) -> Value {
        json!({
            "appid": app_id,
            "appName": app_name,
            "exe": executable,
            "startDir": start_dir,
            "launchOptions": "",
            "shortcutPath": ""
        })
    }

    fn read_one_payload(app_name: &str, start_dir: &str) -> Value {
        json!({
            "found": true,
            "appName": app_name,
            "exe": "\"/games/game\"",
            "startDir": start_dir,
            "launchOptions": "-windowed",
            "shortcutPath": ""
        })
    }

    async fn serve_shortcuts(shortcuts: Vec<Value>) -> (CdpTarget, tokio::task::JoinHandle<()>) {
        target_with_server(move |mut socket| {
            let shortcuts = shortcuts.clone();
            async move {
                let id = next_request_id(&mut socket).await.expect("request");
                respond_value(
                    &mut socket,
                    id,
                    json!({"shortcuts": shortcuts, "truncated": false}),
                )
                .await;
            }
        })
        .await
    }

    async fn serve_read_one_sequence(
        values: Vec<Value>,
    ) -> (CdpTarget, tokio::task::JoinHandle<()>, Arc<AtomicUsize>) {
        let queue = Arc::new(Mutex::new(VecDeque::from(values)));
        let calls = Arc::new(AtomicUsize::new(0));
        let (target, join) = target_with_server({
            let queue = Arc::clone(&queue);
            let calls = Arc::clone(&calls);
            move |mut socket| {
                let queue = Arc::clone(&queue);
                let calls = Arc::clone(&calls);
                async move {
                    while let Some(id) = next_request_id(&mut socket).await {
                        calls.fetch_add(1, Ordering::SeqCst);
                        let value = queue
                            .lock()
                            .expect("mock queue")
                            .pop_front()
                            .expect("mock response");
                        respond_value(&mut socket, id, value).await;
                    }
                }
            }
        })
        .await;
        (target, join, calls)
    }

    #[tokio::test]
    async fn duplicate_identity_rejects_a_new_app_id() {
        let (target, join) = serve_shortcuts(vec![shortcut_payload(
            7,
            "cairn 2",
            "\"/games/Cairn 2/cairn2\"",
            "/games/Cairn 2",
        )])
        .await;
        let draft = ValidatedShortcut {
            name: "Cairn 2".to_owned(),
            executable: "/games/Cairn 2/cairn2".to_owned(),
            start_dir: "/games/Cairn 2".to_owned(),
            launch_options: String::new(),
            compatibility_tool: None,
            warnings: Vec::new(),
        };

        let error = ensure_no_duplicate(&target, None, &draft)
            .await
            .expect_err("matching identity");
        assert_eq!(error.code, "steam_shortcut_duplicate");
        join.abort();
    }

    #[tokio::test]
    async fn duplicate_identity_allows_a_different_shortcut_or_the_same_app_id() {
        let different = ValidatedShortcut {
            name: "Cairn 2".to_owned(),
            executable: "/games/Cairn 2/cairn2".to_owned(),
            start_dir: "/games/Cairn 2".to_owned(),
            launch_options: String::new(),
            compatibility_tool: None,
            warnings: Vec::new(),
        };

        let (target, join) = serve_shortcuts(vec![shortcut_payload(
            8,
            "Cairn 2",
            "\"/games/Cairn 3/cairn3\"",
            "/games/Cairn 3",
        )])
        .await;
        ensure_no_duplicate(&target, None, &different)
            .await
            .expect("different executable");
        join.abort();

        let (target, join) = serve_shortcuts(vec![shortcut_payload(
            7,
            "Cairn 2",
            "\"/games/Cairn 2/cairn2\"",
            "/games/Cairn 2",
        )])
        .await;
        ensure_no_duplicate(&target, Some(7), &different)
            .await
            .expect("the shortcut being updated is not a duplicate of itself");
        join.abort();
    }

    #[tokio::test]
    async fn verify_loop_accepts_an_immediate_match() {
        let draft = write_draft();
        let (target, join, calls) =
            serve_read_one_sequence(vec![read_one_payload("My Game", "/games")]).await;

        let shortcut = wait_for_matching_shortcut(&target, 1, &draft)
            .await
            .expect("verification")
            .expect("visible shortcut");

        assert!(matches_draft(&shortcut, &draft));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        join.abort();
    }

    #[tokio::test]
    async fn verify_loop_retries_until_the_write_is_visible() {
        let draft = write_draft();
        let (target, join, calls) = serve_read_one_sequence(vec![
            read_one_payload("My Game", "/elsewhere"),
            read_one_payload("My Game", "/games"),
        ])
        .await;

        let shortcut = wait_for_matching_shortcut(&target, 1, &draft)
            .await
            .expect("verification")
            .expect("visible shortcut");

        assert!(matches_draft(&shortcut, &draft));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        join.abort();
    }

    #[tokio::test]
    async fn verify_loop_returns_the_last_visible_shortcut_after_all_attempts() {
        let draft = write_draft();
        let (target, join, calls) =
            serve_read_one_sequence(vec![read_one_payload("Other", "/games"); 15]).await;

        let shortcut = wait_for_matching_shortcut(&target, 1, &draft)
            .await
            .expect("verification")
            .expect("last visible shortcut");

        assert_eq!(shortcut.app_name, "Other");
        assert!(!matches_draft(&shortcut, &draft));
        assert_eq!(calls.load(Ordering::SeqCst), 15);
        join.abort();
    }

    #[test]
    fn matches_only_when_all_read_back_fields_are_identical() {
        let draft = draft();
        let shortcut = LiveShortcut {
            app_id: 1,
            app_name: draft.name.clone(),
            executable: draft.executable.clone(),
            stored_executable: format!("\"{}\"", draft.executable),
            start_dir: draft.start_dir.clone(),
            launch_options: draft.launch_options.clone(),
            shortcut_path: String::new(),
        };

        assert!(matches_draft(&shortcut, &draft));

        let mut changed = shortcut;
        changed.start_dir = "/elsewhere".to_owned();
        assert!(!matches_draft(&changed, &draft));
    }

    #[test]
    fn rejects_missing_confirmation_before_touching_steam() {
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let target = CdpTarget {
            title: "unused".to_owned(),
            page_url: "https://steamloopback.host/".to_owned(),
            websocket_url: url::Url::parse("ws://127.0.0.1:1/devtools/page/test").expect("url"),
        };
        let draft = LiveShortcutDraft {
            name: "Game".to_owned(),
            executable: "/games/game".to_owned(),
            start_dir: "/games".to_owned(),
            launch_options: String::new(),
            compatibility_tool: String::new(),
            confirm: false,
        };

        let error = runtime
            .block_on(create(&target, draft))
            .expect_err("confirmation required");
        assert_eq!(error.code, "steam_confirmation_required");
    }
}
