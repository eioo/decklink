//! Orchestration for validated live Steam reads and writes.

use std::path::Path;

use crate::artwork::model::CandidateArtwork;

use super::artwork;
use super::capabilities;
use super::compatibility;
use super::compatibility_write;
use super::discovery::{self, DiscoveredCdp};
use super::errors::LiveError;
use super::models::{
    LiveArtworkResult, LiveCompatibilityChange, LiveCompatibilityReset, LiveCompatibilityState,
    LiveCompatibilityWriteResult, LiveShortcut, LiveShortcutDraft, LiveShortcutList,
    LiveShortcutRemoval, LiveShortcutRemovalResult, LiveShortcutUpdate, LiveShortcutWriteResult,
    SteamCapabilities, SteamIntegrationMode, SteamLiveStatus,
};
use super::process;
use super::shortcut_write;
use super::shortcuts;

#[derive(Debug, Clone)]
pub struct LiveContext {
    pub discovered: DiscoveredCdp,
    pub capabilities: SteamCapabilities,
}

pub async fn acquire(home: &Path) -> Result<LiveContext, LiveError> {
    if !process::steam_is_running(home) {
        return Err(LiveError::steam_not_running());
    }

    let discovery = discovery::discover().await;
    let discovered = discovery.discovered.ok_or_else(|| {
        if discovery.reachable_ports.is_empty() {
            LiveError::debugging_unavailable()
        } else {
            LiveError::target_unavailable()
        }
    })?;

    let capabilities = capabilities::probe(&discovered.target).await?;
    if !capabilities::is_usable(&capabilities) {
        return Err(LiveError::api_unavailable(
            "manage shortcuts in this Steam client",
        ));
    }

    Ok(LiveContext {
        discovered,
        capabilities,
    })
}

pub async fn status(home: &Path) -> SteamLiveStatus {
    let steam_running = process::steam_is_running(home);
    let flag_present = process::debugging_flag_present(home);

    if !steam_running {
        return SteamLiveStatus {
            mode: SteamIntegrationMode::Offline,
            steam_running: false,
            debugging_enabled: flag_present,
            endpoint: None,
            target_title: None,
            capabilities: None,
            warnings: Vec::new(),
            message: "Steam is closed. Offline shortcut import is available; live changes need Steam running."
                .to_owned(),
        };
    }

    let discovery = discovery::discover().await;
    let Some(discovered) = discovery.discovered else {
        let mut warnings = discovery.warnings;
        if !flag_present {
            warnings.push(
                "CEF remote debugging is not enabled. Enable it in Steam's developer settings (or create the .cef-enable-remote-debugging flag file), then restart Steam once."
                    .to_owned(),
            );
        }
        return SteamLiveStatus {
            mode: SteamIntegrationMode::RunningDisconnected,
            steam_running: true,
            debugging_enabled: flag_present,
            endpoint: None,
            target_title: None,
            capabilities: None,
            warnings,
            message: if discovery.reachable_ports.is_empty() {
                "Steam is running, but its debugging interface is not reachable. A one-time restart with CEF remote debugging may be needed."
                    .to_owned()
            } else {
                "Steam's debugger is reachable, but its shared UI context is not ready yet. Try again in a moment."
                    .to_owned()
            },
        };
    };

    match capabilities::probe(&discovered.target).await {
        Ok(capabilities) if capabilities::is_usable(&capabilities) => SteamLiveStatus {
            mode: SteamIntegrationMode::Live,
            steam_running: true,
            debugging_enabled: true,
            endpoint: Some(discovered.endpoint),
            target_title: Some(discovered.target.title),
            capabilities: Some(capabilities),
            warnings: discovery.warnings,
            message: "Steam live integration is ready.".to_owned(),
        },
        Ok(capabilities) => SteamLiveStatus {
            mode: SteamIntegrationMode::Incompatible,
            steam_running: true,
            debugging_enabled: true,
            endpoint: Some(discovered.endpoint),
            target_title: Some(discovered.target.title),
            capabilities: Some(capabilities),
            warnings: discovery.warnings,
            message: "Steam's debugging interface is present, but the APIs DeckLink needs are missing or incomplete."
                .to_owned(),
        },
        Err(error) => SteamLiveStatus {
            mode: SteamIntegrationMode::Incompatible,
            steam_running: true,
            debugging_enabled: true,
            endpoint: Some(discovered.endpoint),
            target_title: Some(discovered.target.title),
            capabilities: None,
            warnings: discovery.warnings,
            message: error.message,
        },
    }
}

pub async fn list_shortcuts(home: &Path) -> Result<LiveShortcutList, LiveError> {
    let context = acquire(home).await?;
    if !context.capabilities.list_shortcuts {
        return Err(LiveError::api_unavailable(
            "list non-Steam shortcuts in this Steam client",
        ));
    }

    let read = shortcuts::read(&context.discovered.target).await?;
    Ok(LiveShortcutList {
        endpoint: context.discovered.endpoint,
        target_title: context.discovered.target.title,
        shortcuts: read.shortcuts,
        warnings: read.warnings,
    })
}

pub async fn read_shortcut(home: &Path, app_id: u32) -> Result<Option<LiveShortcut>, LiveError> {
    if app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.list_shortcuts {
        return Err(LiveError::api_unavailable(
            "read non-Steam shortcuts in this Steam client",
        ));
    }

    shortcuts::read_one(&context.discovered.target, app_id).await
}

pub async fn create_shortcut(
    home: &Path,
    draft: LiveShortcutDraft,
) -> Result<LiveShortcutWriteResult, LiveError> {
    if !draft.confirm {
        return Err(LiveError::confirmation_required());
    }

    let context = acquire(home).await?;
    if !context.capabilities.add_shortcut || !context.capabilities.update_shortcut {
        return Err(LiveError::api_unavailable(
            "create and complete a shortcut in this Steam client",
        ));
    }

    shortcut_write::create(&context.discovered.target, draft).await
}

pub async fn apply_artwork(
    home: &Path,
    app_id: u32,
    artwork: &CandidateArtwork,
    icon_dir: &Path,
    image_cache_dir: &Path,
    confirm: bool,
) -> Result<LiveArtworkResult, LiveError> {
    if !confirm {
        return Err(LiveError::confirmation_required());
    }
    if app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.set_artwork || !context.capabilities.remove_artwork {
        return Err(LiveError::api_unavailable(
            "apply custom artwork in this Steam client",
        ));
    }

    artwork::apply(
        &context.discovered.target,
        app_id,
        artwork,
        icon_dir,
        image_cache_dir,
    )
    .await
}

pub async fn update_shortcut(
    home: &Path,
    update: LiveShortcutUpdate,
) -> Result<LiveShortcutWriteResult, LiveError> {
    if !update.confirm {
        return Err(LiveError::confirmation_required());
    }
    if update.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.update_shortcut {
        return Err(LiveError::api_unavailable(
            "update shortcuts in this Steam client",
        ));
    }

    shortcut_write::update(&context.discovered.target, update).await
}

pub async fn remove_shortcut(
    home: &Path,
    removal: LiveShortcutRemoval,
) -> Result<LiveShortcutRemovalResult, LiveError> {
    if !removal.confirm {
        return Err(LiveError::confirmation_required());
    }
    if removal.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.remove_shortcut {
        return Err(LiveError::api_unavailable(
            "remove shortcuts in this Steam client",
        ));
    }

    shortcut_write::remove(&context.discovered.target, removal).await
}

pub async fn set_compatibility(
    home: &Path,
    change: LiveCompatibilityChange,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    if !change.confirm {
        return Err(LiveError::confirmation_required());
    }
    if change.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.set_compatibility_tool {
        return Err(LiveError::api_unavailable(
            "set a compatibility tool in this Steam client",
        ));
    }

    compatibility_write::set(&context.discovered.target, change.app_id, &change.tool_name).await
}

pub async fn reset_compatibility(
    home: &Path,
    reset: LiveCompatibilityReset,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    if !reset.confirm {
        return Err(LiveError::confirmation_required());
    }
    if reset.app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }

    let context = acquire(home).await?;
    if !context.capabilities.reset_compatibility_tool {
        return Err(LiveError::api_unavailable(
            "reset a compatibility tool in this Steam client",
        ));
    }

    compatibility_write::reset(&context.discovered.target, reset.app_id).await
}

pub async fn read_compatibility(
    home: &Path,
    app_id: u32,
) -> Result<LiveCompatibilityState, LiveError> {
    if app_id == 0 {
        return Err(LiveError::new(
            "steam_invalid_app_id",
            "Choose a non-Steam shortcut before reading compatibility settings.",
            false,
        ));
    }

    let context = acquire(home).await?;
    if !context.capabilities.read_compatibility_settings {
        return Err(LiveError::api_unavailable(
            "read compatibility settings in this Steam client",
        ));
    }

    compatibility::read(&context.discovered.target, app_id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unconfirmed_draft() -> LiveShortcutDraft {
        LiveShortcutDraft {
            name: "Game".to_owned(),
            executable: "/games/game".to_owned(),
            start_dir: "/games".to_owned(),
            launch_options: String::new(),
            compatibility_tool: String::new(),
            confirm: false,
        }
    }

    #[test]
    fn rejects_unconfirmed_live_writes_before_connecting() {
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let home = Path::new("/tmp");

        let create_error = runtime
            .block_on(create_shortcut(home, unconfirmed_draft()))
            .expect_err("create confirmation");
        assert_eq!(create_error.code, "steam_confirmation_required");

        let update_error = runtime
            .block_on(update_shortcut(
                home,
                LiveShortcutUpdate {
                    app_id: 7,
                    expected_name: "Game".to_owned(),
                    name: "Game".to_owned(),
                    executable: "/games/game".to_owned(),
                    start_dir: "/games".to_owned(),
                    launch_options: String::new(),
                    compatibility_tool: String::new(),
                    confirm: false,
                },
            ))
            .expect_err("update confirmation");
        assert_eq!(update_error.code, "steam_confirmation_required");

        let remove_error = runtime
            .block_on(remove_shortcut(
                home,
                LiveShortcutRemoval {
                    app_id: 7,
                    expected_name: "Game".to_owned(),
                    confirm: false,
                },
            ))
            .expect_err("remove confirmation");
        assert_eq!(remove_error.code, "steam_confirmation_required");

        let set_error = runtime
            .block_on(set_compatibility(
                home,
                LiveCompatibilityChange {
                    app_id: 7,
                    tool_name: "proton_experimental".to_owned(),
                    confirm: false,
                },
            ))
            .expect_err("set confirmation");
        assert_eq!(set_error.code, "steam_confirmation_required");

        let reset_error = runtime
            .block_on(reset_compatibility(
                home,
                LiveCompatibilityReset {
                    app_id: 7,
                    confirm: false,
                },
            ))
            .expect_err("reset confirmation");
        assert_eq!(reset_error.code, "steam_confirmation_required");
    }

    #[test]
    fn rejects_unconfirmed_artwork_before_connecting() {
        let artwork = CandidateArtwork {
            candidate_id: "candidate".to_owned(),
            provider: crate::artwork::model::ArtworkProvider::SteamStore,
            game: crate::artwork::model::ArtworkGame {
                id: 1,
                name: "Game".to_owned(),
                release_date: None,
                types: Vec::new(),
                verified: false,
            },
            choices: Vec::new(),
        };
        let runtime = tokio::runtime::Runtime::new().expect("runtime");

        let error = runtime
            .block_on(apply_artwork(
                Path::new("/tmp"),
                7,
                &artwork,
                Path::new("/tmp"),
                Path::new("/tmp"),
                false,
            ))
            .expect_err("artwork confirmation");
        assert_eq!(error.code, "steam_confirmation_required");

        let error = runtime
            .block_on(apply_artwork(
                Path::new("/tmp"),
                0,
                &artwork,
                Path::new("/tmp"),
                Path::new("/tmp"),
                true,
            ))
            .expect_err("invalid app id");
        assert_eq!(error.code, "steam_invalid_request");
    }

    #[test]
    fn serializes_integration_modes_for_the_frontend() {
        assert_eq!(
            serde_json::to_value(SteamIntegrationMode::Live).expect("mode"),
            serde_json::json!("live")
        );
        assert_eq!(
            serde_json::to_value(SteamIntegrationMode::RunningDisconnected).expect("mode"),
            serde_json::json!("runningDisconnected")
        );
    }

    #[test]
    fn rejects_a_zero_app_id_without_touching_steam() {
        let error = tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(read_compatibility(Path::new("/tmp"), 0))
            .expect_err("invalid app id");

        assert_eq!(error.code, "steam_invalid_app_id");
    }
}
