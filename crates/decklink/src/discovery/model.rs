//! Shared discovery domain types.
//!
//! Scores are evidence, never calibrated probabilities. Confidence dimensions
//! are intentionally independent so a strong executable match does not imply a
//! strong product identity or launch configuration.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    #[default]
    Unknown,
    Low,
    Medium,
    High,
}

impl Confidence {
    pub fn rank(self) -> u8 {
        match self {
            Self::High => 3,
            Self::Medium => 2,
            Self::Low => 1,
            Self::Unknown => 0,
        }
    }

    pub fn is_known(self) -> bool {
        !matches!(self, Self::Unknown)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExecutableRole {
    GameBinary,
    BootstrapLauncher,
    GameLauncher,
    AlternativeEdition,
    ConfigurationTool,
    Editor,
    ModdingTool,
    Runtime,
    Installer,
    Uninstaller,
    CrashReporter,
    Updater,
    DedicatedServer,
    Unknown,
}

impl ExecutableRole {
    /// Roles that are not a normal playable entry point. They remain available
    /// for manual selection but are hidden from the default recommendation.
    pub fn is_auxiliary(self) -> bool {
        matches!(
            self,
            Self::ConfigurationTool
                | Self::Editor
                | Self::ModdingTool
                | Self::Runtime
                | Self::Installer
                | Self::Uninstaller
                | Self::CrashReporter
                | Self::Updater
                | Self::DedicatedServer
        )
    }

    pub fn is_playable(self) -> bool {
        matches!(
            self,
            Self::GameBinary
                | Self::BootstrapLauncher
                | Self::GameLauncher
                | Self::AlternativeEdition
                | Self::Unknown
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GameBinary => "Game binary",
            Self::BootstrapLauncher => "Bootstrap launcher",
            Self::GameLauncher => "Game launcher",
            Self::AlternativeEdition => "Alternative edition",
            Self::ConfigurationTool => "Configuration tool",
            Self::Editor => "Editor",
            Self::ModdingTool => "Modding tool",
            Self::Runtime => "Runtime",
            Self::Installer => "Installer",
            Self::Uninstaller => "Uninstaller",
            Self::CrashReporter => "Crash reporter",
            Self::Updater => "Updater",
            Self::DedicatedServer => "Dedicated server",
            Self::Unknown => "Unknown role",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    Unity,
    Unreal,
    Godot,
    GameMaker,
    RpgMaker,
    RenPy,
    Source,
    MonoGame,
    Java,
    Native,
    Unknown,
}

impl Engine {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unity => "Unity",
            Self::Unreal => "Unreal Engine",
            Self::Godot => "Godot",
            Self::GameMaker => "GameMaker",
            Self::RpgMaker => "RPG Maker",
            Self::RenPy => "Ren'Py",
            Self::Source => "Source",
            Self::MonoGame => "MonoGame/FNA",
            Self::Java => "Java",
            Self::Native => "Native",
            Self::Unknown => "Unknown engine",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub kind: String,
    pub detail: String,
    /// Positive or negative heuristic weight. Not a probability.
    pub weight: i32,
}

impl Evidence {
    pub fn positive(kind: impl Into<String>, detail: impl Into<String>, weight: i32) -> Self {
        Self {
            kind: kind.into(),
            detail: detail.into(),
            weight,
        }
    }

    pub fn negative(kind: impl Into<String>, detail: impl Into<String>, weight: i32) -> Self {
        Self {
            kind: kind.into(),
            detail: detail.into(),
            weight: -weight.abs(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalIdentity {
    pub app_id: Option<u64>,
    pub app_id_source: Option<String>,
    pub title: Option<String>,
    pub title_source: Option<String>,
    pub gog_id: Option<String>,
    pub manifest_name: Option<String>,
    pub desktop_file: Option<String>,
    pub sgdb_game_id: Option<u64>,
    pub sgdb_name: Option<String>,
    pub confidence: Confidence,
    pub pics_validated: bool,
    pub pics_name: Option<String>,
    pub pics_app_type: Option<String>,
    pub pics_launch_options: Vec<PicsLaunchOptionSummary>,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PicsLaunchOptionSummary {
    pub key: String,
    pub executable: Option<String>,
    /// Evidence only. Never applied automatically.
    pub arguments: Option<String>,
    pub description: Option<String>,
    pub option_type: Option<String>,
    pub default: bool,
    pub matched_target_id: Option<String>,
    pub matched_relative_path: Option<String>,
}

impl LocalIdentity {
    pub fn is_empty(&self) -> bool {
        self.app_id.is_none()
            && self.title.is_none()
            && self.gog_id.is_none()
            && self.manifest_name.is_none()
            && self.desktop_file.is_none()
            && self.sgdb_game_id.is_none()
            && !self.pics_validated
    }
}

/// Summary of one physical installation. Detailed launch targets remain in the
/// flat candidate list, keyed by `installationId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub id: String,
    pub root_id: String,
    pub root: String,
    pub title: String,
    pub engine: Engine,
    pub root_confidence: Confidence,
    pub identity_confidence: Confidence,
    #[serde(default)]
    pub identity: LocalIdentity,
    pub launch_confidence: Confidence,
    pub recommended_target: Option<String>,
    pub targets: Vec<String>,
    pub evidence: Vec<String>,
    pub provisional: bool,
}

/// A launch target is the executable-oriented view of a candidate. It is kept
/// separate from product identity and shortcut identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchTarget {
    pub id: String,
    pub executable: String,
    pub working_directory: String,
    pub relative_path: String,
    pub role: ExecutableRole,
    pub engine: Engine,
    pub selection_confidence: Confidence,
    pub recommended: bool,
    pub auxiliary: bool,
    pub evidence: Vec<Evidence>,
}
