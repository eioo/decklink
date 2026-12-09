//! Shared discovery domain types.
//!
//! Scores are evidence, never calibrated probabilities. Confidence dimensions
//! are intentionally independent so a strong executable match does not imply a
//! strong product identity or launch configuration.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    High,
    Medium,
    Low,
    Unknown,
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
