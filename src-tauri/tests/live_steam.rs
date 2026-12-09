//! Opt-in read-only checks against a real Steam client.
//!
//! These tests never mutate Steam. Run them only when Steam is running with
//! CEF debugging enabled:
//!
//! ```sh
//! cargo test --test live_steam -- --ignored --nocapture
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use decklink_lib::steam::live::models::{
    LiveCompatibilityChange, LiveCompatibilityReset, LiveShortcutDraft, LiveShortcutRemoval,
    LiveShortcutUpdate, SteamIntegrationMode,
};
use decklink_lib::steam::live::{connection, discovery, js, service};
use tempfile::TempDir;

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("HOME should be set")
}

#[tokio::test]
#[ignore = "requires a running Steam client with CEF debugging enabled"]
async fn reports_live_status_and_capabilities() {
    let status = service::status(&home()).await;
    println!(
        "{}",
        serde_json::to_string_pretty(&status).expect("status should serialize")
    );

    assert_eq!(status.mode, SteamIntegrationMode::Live);
    let capabilities = status.capabilities.expect("live capabilities");
    assert!(capabilities.list_shortcuts);
}

#[tokio::test]
#[ignore = "requires a running Steam client with CEF debugging enabled"]
async fn reads_shortcuts_and_one_compatibility_state() {
    let shortcuts = service::list_shortcuts(&home())
        .await
        .expect("shortcut list");

    println!(
        "{}",
        serde_json::to_string_pretty(&shortcuts).expect("shortcut list should serialize")
    );

    if let Some(shortcut) = shortcuts.shortcuts.first() {
        let compatibility = service::read_compatibility(&home(), shortcut.app_id)
            .await
            .expect("compatibility state");
        println!(
            "{}",
            serde_json::to_string_pretty(&compatibility)
                .expect("compatibility state should serialize")
        );
        assert_eq!(compatibility.app_id, shortcut.app_id);
    }
}

#[tokio::test]
#[ignore = "requires a running Steam client with CEF debugging enabled"]
async fn reports_artwork_methods_without_writing() {
    let discovered = discovery::discover()
        .await
        .discovered
        .expect("live endpoint");
    let script = r#"(() => {
  const apps = typeof SteamClient !== "undefined" ? SteamClient.Apps : undefined;
  const store = typeof appStore !== "undefined" ? appStore : undefined;
  const has = (object, name) => !!object && typeof object[name] === "function";
  return {
    setArtwork: has(apps, "SetCustomArtworkForApp"),
    clearArtwork: has(apps, "ClearCustomArtworkForApp"),
    setIcon: has(apps, "SetShortcutIcon"),
    portrait: has(store, "GetCustomVerticalCapsuleURLs"),
    landscape: has(store, "GetCustomLandcapeImageURLs"),
    hero: has(store, "GetCustomHeroImageURLs"),
    logo: has(store, "GetCustomLogoImageURLs")
  };
})()"#;

    let value = connection::evaluate(&discovered.target, script, Duration::from_secs(10))
        .await
        .expect("artwork methods");
    println!(
        "{}",
        serde_json::to_string_pretty(&value).expect("artwork methods should serialize")
    );

    assert_eq!(value["setArtwork"], true);
    assert_eq!(value["clearArtwork"], true);
    assert_eq!(value["setIcon"], true);
}

#[tokio::test]
#[ignore = "requires a running Steam client with CEF debugging enabled"]
async fn reads_the_compatibility_tool_catalog() {
    let discovered = discovery::discover()
        .await
        .discovered
        .expect("live endpoint");
    let script =
        js::with_compat_helpers("return (async () => await __decklinkReadCompatTools(0))();");

    let value = connection::evaluate(&discovered.target, &script, Duration::from_secs(10))
        .await
        .expect("compatibility tools");
    println!(
        "{}",
        serde_json::to_string_pretty(&value).expect("tools should serialize")
    );

    let tools = value.as_array().expect("tool array");
    assert!(!tools.is_empty());
    assert!(tools.iter().any(|tool| {
        tool["strToolName"]
            .as_str()
            .is_some_and(|name| name.starts_with("proton"))
    }));
}

fn write_pe(path: &Path) {
    let mut bytes = vec![0_u8; 256];
    bytes[0..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    fs::write(path, bytes).expect("PE fixture");
}

async fn remove_if_present(home: &Path, app_id: u32) {
    let Ok(Some(shortcut)) = service::read_shortcut(home, app_id).await else {
        return;
    };
    let _ = service::remove_shortcut(
        home,
        LiveShortcutRemoval {
            app_id,
            expected_name: shortcut.app_name,
            confirm: true,
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "writes a disposable shortcut; run only with explicit confirmation"]
async fn writes_updates_and_removes_a_disposable_shortcut() {
    let home = home();
    let temp = TempDir::new().expect("temp directory");
    let executable = temp.path().join("DeckLink Live Write Test.exe");
    write_pe(&executable);
    let executable_text = executable.to_str().expect("utf-8 path").to_owned();
    let start_dir = temp.path().to_str().expect("utf-8 path").to_owned();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    let name = format!("DeckLink Live Write Test {stamp}");
    let updated_name = format!("{name} Updated");

    let created = service::create_shortcut(
        &home,
        LiveShortcutDraft {
            name: name.clone(),
            executable: executable_text.clone(),
            start_dir: start_dir.clone(),
            launch_options: String::new(),
            compatibility_tool: String::new(),
            confirm: true,
        },
    )
    .await
    .expect("create shortcut");

    println!(
        "{}",
        serde_json::to_string_pretty(&created).expect("created shortcut")
    );
    assert!(created.verified, "created shortcut should read back");
    let app_id = created.app_id;

    let lifecycle = async {
        let updated = service::update_shortcut(
            &home,
            LiveShortcutUpdate {
                app_id,
                expected_name: name.clone(),
                name: updated_name.clone(),
                executable: executable_text.clone(),
                start_dir: start_dir.clone(),
                launch_options: "--decklink-live-test".to_owned(),
                compatibility_tool: String::new(),
                confirm: true,
            },
        )
        .await?;
        println!(
            "{}",
            serde_json::to_string_pretty(&updated).expect("updated shortcut")
        );
        assert!(updated.verified, "updated shortcut should read back");
        assert_eq!(
            updated
                .shortcut
                .as_ref()
                .map(|shortcut| shortcut.app_name.as_str()),
            Some(updated_name.as_str())
        );

        let compatibility = service::read_compatibility(&home, app_id).await?;
        let tool_name = compatibility
            .available_tools
            .iter()
            .find(|tool| tool.tool_name == "proton_experimental")
            .or_else(|| compatibility.available_tools.first())
            .map(|tool| tool.tool_name.clone())
            .expect("at least one compatibility tool");

        let set = service::set_compatibility(
            &home,
            LiveCompatibilityChange {
                app_id,
                tool_name: tool_name.clone(),
                confirm: true,
            },
        )
        .await?;
        println!(
            "{}",
            serde_json::to_string_pretty(&set).expect("set result")
        );
        assert!(set.verified, "compatibility tool should read back");
        assert_eq!(set.forced_tool_name.as_deref(), Some(tool_name.as_str()));

        let reset = service::reset_compatibility(
            &home,
            LiveCompatibilityReset {
                app_id,
                confirm: true,
            },
        )
        .await?;
        println!(
            "{}",
            serde_json::to_string_pretty(&reset).expect("reset result")
        );
        assert!(reset.verified, "compatibility reset should read back");
        assert!(reset.using_default);

        let removed = service::remove_shortcut(
            &home,
            LiveShortcutRemoval {
                app_id,
                expected_name: updated_name.clone(),
                confirm: true,
            },
        )
        .await?;
        println!(
            "{}",
            serde_json::to_string_pretty(&removed).expect("removal result")
        );
        assert!(removed.verified, "shortcut removal should read back");

        Ok::<(), decklink_lib::steam::live::errors::LiveError>(())
    }
    .await;

    remove_if_present(&home, app_id).await;
    lifecycle.expect("disposable shortcut lifecycle");
}
