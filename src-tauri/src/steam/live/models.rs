//! Wire models for live Steam access.
//!
//! AppIDs are unsigned 32-bit values everywhere. The JavaScript side converts
//! them with `>>> 0` so signed values never leak into the frontend.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SteamIntegrationMode {
    Live,
    RunningDisconnected,
    Offline,
    Incompatible,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SteamCapabilities {
    pub list_shortcuts: bool,
    pub add_shortcut: bool,
    pub update_shortcut: bool,
    pub remove_shortcut: bool,
    pub list_compatibility_tools: bool,
    pub read_compatibility_settings: bool,
    pub set_compatibility_tool: bool,
    pub reset_compatibility_tool: bool,
    pub set_artwork: bool,
    pub remove_artwork: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLiveStatus {
    pub mode: SteamIntegrationMode,
    pub steam_running: bool,
    pub debugging_enabled: bool,
    pub endpoint: Option<String>,
    pub target_title: Option<String>,
    pub capabilities: Option<SteamCapabilities>,
    pub warnings: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcut {
    pub app_id: u32,
    pub app_name: String,
    /// Path without Steam's surrounding quotes, ready for display and editing.
    pub executable: String,
    /// Exact string Steam reported, usually quoted for shortcut targets.
    pub stored_executable: String,
    pub start_dir: String,
    pub launch_options: String,
    pub shortcut_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutList {
    pub endpoint: String,
    pub target_title: String,
    pub shortcuts: Vec<LiveShortcut>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveCompatibilityTool {
    pub tool_name: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveCompatibilityState {
    pub app_id: u32,
    /// `None` means Steam's default compatibility behaviour is active.
    pub forced_tool_name: Option<String>,
    pub forced_tool_display_name: Option<String>,
    pub using_default: bool,
    pub available_tools: Vec<LiveCompatibilityTool>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutDraft {
    pub name: String,
    pub executable: String,
    /// Empty derives the executable's parent folder.
    #[serde(default)]
    pub start_dir: String,
    #[serde(default)]
    pub launch_options: String,
    /// Empty leaves the shortcut on Steam's default compatibility behaviour.
    #[serde(default)]
    pub compatibility_tool: String,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutUpdate {
    pub app_id: u32,
    /// The display name the caller last loaded. A mismatch aborts the update.
    pub expected_name: String,
    pub name: String,
    pub executable: String,
    /// Empty derives the executable's parent folder.
    #[serde(default)]
    pub start_dir: String,
    #[serde(default)]
    pub launch_options: String,
    /// Empty leaves the existing compatibility selection unchanged. Use the
    /// reset command to return to Steam's default.
    #[serde(default)]
    pub compatibility_tool: String,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutRemoval {
    pub app_id: u32,
    /// The display name the caller last loaded. A mismatch aborts the removal.
    pub expected_name: String,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveCompatibilityChange {
    pub app_id: u32,
    pub tool_name: String,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveCompatibilityReset {
    pub app_id: u32,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutWriteResult {
    pub app_id: u32,
    pub verified: bool,
    pub shortcut: Option<LiveShortcut>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShortcutRemovalResult {
    pub app_id: u32,
    pub removed: bool,
    pub verified: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveCompatibilityWriteResult {
    pub app_id: u32,
    pub forced_tool_name: Option<String>,
    pub forced_tool_display_name: Option<String>,
    pub using_default: bool,
    pub verified: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveArtworkFailure {
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveArtworkResult {
    pub app_id: u32,
    /// Category labels that Steam confirmed through its custom-art URLs.
    pub applied: Vec<String>,
    pub failed: Vec<LiveArtworkFailure>,
    pub verified: bool,
    /// At least one artwork URL returned 404, so cached metadata can be
    /// refreshed and the write retried once.
    #[serde(default)]
    pub stale_metadata: bool,
    pub warnings: Vec<String>,
}
