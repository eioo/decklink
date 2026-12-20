//! Library grouping, filters, sorting and persisted view preferences.
//!
//! Ported from the React shelf logic. A group is one installation, or a
//! standalone candidate when discovery has no installation record. The group's
//! target is the recommended launch target; the inspector will switch targets.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::model::Installation;
use crate::services::discovery::library::LibrarySnapshot;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LibraryFilter {
    #[default]
    All,
    New,
    InSteam,
    Conflict,
}

impl LibraryFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::New, Self::InSteam, Self::Conflict];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All games",
            Self::New => "Not imported",
            Self::InSteam => "In Steam",
            Self::Conflict => "Steam name conflict",
        }
    }

    fn matches(self, status: CandidateStatus) -> bool {
        match self {
            Self::All => true,
            Self::New => status == CandidateStatus::Discovered,
            Self::InSteam => status == CandidateStatus::InSteam,
            Self::Conflict => status == CandidateStatus::Conflict,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LibrarySort {
    #[default]
    TitleAsc,
    TitleDesc,
    Status,
}

impl LibrarySort {
    pub fn label(self) -> &'static str {
        match self {
            Self::TitleAsc => "Name A–Z",
            Self::TitleDesc => "Name Z–A",
            Self::Status => "Status",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::TitleAsc => Self::TitleDesc,
            Self::TitleDesc => Self::Status,
            Self::Status => Self::TitleAsc,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LibraryView {
    #[default]
    Grid,
    List,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LibraryDensity {
    Compact,
    #[default]
    Normal,
    Large,
}

impl LibraryDensity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Large => "Large",
        }
    }

    pub fn card_width(self) -> f32 {
        match self {
            Self::Compact => 144.0,
            Self::Normal => 196.0,
            Self::Large => 220.0,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Compact => Self::Normal,
            Self::Normal => Self::Large,
            Self::Large => Self::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibraryViewPreferences {
    pub view: LibraryView,
    pub density: LibraryDensity,
    pub sort: LibrarySort,
    #[serde(skip)]
    pub filter: LibraryFilter,
    #[serde(skip)]
    pub missing_artwork: bool,
    #[serde(skip)]
    pub needs_sync: bool,
}

const PREFERENCES_FILE: &str = "library-view.json";

impl LibraryViewPreferences {
    pub fn load(config_dir: &Path) -> Self {
        std::fs::read_to_string(config_dir.join(PREFERENCES_FILE))
            .ok()
            .and_then(|value| serde_json::from_str(&value).ok())
            .unwrap_or_default()
    }

    pub fn save(self, config_dir: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(&self)
            .map_err(|error| format!("Could not serialize library preferences: {error}"))?;
        std::fs::write(config_dir.join(PREFERENCES_FILE), bytes)
            .map_err(|error| format!("Could not save library preferences: {error}"))
    }
}

#[derive(Clone, Debug)]
pub struct LibraryGroup {
    pub id: String,
    pub title: String,
    pub root: String,
    pub target: ScanCandidate,
    pub targets: Vec<ScanCandidate>,
}

/// Builds every visible group once, without applying the current view.
pub fn all_groups(library: &LibrarySnapshot) -> Vec<LibraryGroup> {
    let installations: HashMap<&str, &Installation> = library
        .installations
        .iter()
        .map(|installation| (installation.id.as_str(), installation))
        .collect();
    let mut grouped: HashMap<&str, Vec<&ScanCandidate>> = HashMap::new();
    for candidate in &library.candidates {
        if candidate.auxiliary || candidate.ignored {
            continue;
        }
        grouped
            .entry(candidate.installation_id.as_str())
            .or_default()
            .push(candidate);
    }

    grouped
        .into_iter()
        .filter_map(|(id, targets)| {
            let installation = installations.get(id).copied();
            let target = pick_target(&targets, installation)?;
            let title = installation
                .map(|value| value.title.clone())
                .unwrap_or_else(|| target.title.clone());
            let root = installation
                .map(|value| value.root.clone())
                .unwrap_or_else(|| target.installation_root.clone());
            Some(LibraryGroup {
                id: id.to_owned(),
                title,
                root,
                target: target.clone(),
                targets: targets.into_iter().cloned().collect(),
            })
        })
        .collect()
}

/// Applies search, status and sort preferences to an already built group list.
pub fn apply_view(
    groups: &[LibraryGroup],
    preferences: LibraryViewPreferences,
    query: &str,
) -> Vec<LibraryGroup> {
    let needle = query.trim().to_lowercase();
    let mut result: Vec<LibraryGroup> = groups
        .iter()
        .filter(|group| preferences.filter.matches(group.target.status))
        .filter(|group| {
            needle.is_empty()
                || group.title.to_lowercase().contains(&needle)
                || group.root.to_lowercase().contains(&needle)
                || group.targets.iter().any(|candidate| {
                    candidate.title.to_lowercase().contains(&needle)
                        || candidate.executable.to_lowercase().contains(&needle)
                        || candidate.working_directory.to_lowercase().contains(&needle)
                })
        })
        .cloned()
        .collect();

    result.sort_by(|left, right| {
        let title = || left.title.to_lowercase().cmp(&right.title.to_lowercase());
        match preferences.sort {
            LibrarySort::TitleAsc => title(),
            LibrarySort::TitleDesc => title().reverse(),
            LibrarySort::Status => status_rank(left.target.status)
                .cmp(&status_rank(right.target.status))
                .then_with(title),
        }
    });
    result
}

pub fn groups(
    library: &LibrarySnapshot,
    preferences: LibraryViewPreferences,
    query: &str,
) -> Vec<LibraryGroup> {
    apply_view(&all_groups(library), preferences, query)
}

fn pick_target<'a>(
    targets: &[&'a ScanCandidate],
    installation: Option<&Installation>,
) -> Option<&'a ScanCandidate> {
    let recommended = installation.and_then(|value| value.recommended_target.as_deref());
    targets
        .iter()
        .find(|candidate| Some(candidate.id.as_str()) == recommended)
        .or_else(|| targets.iter().find(|candidate| candidate.recommended))
        .or_else(|| targets.first())
        .copied()
}

fn status_rank(status: CandidateStatus) -> u8 {
    match status {
        CandidateStatus::Conflict => 0,
        CandidateStatus::Unavailable => 1,
        CandidateStatus::Discovered => 2,
        CandidateStatus::InSteam => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Confidence, Engine, ExecutableRole};

    fn candidate(id: &str, title: &str, status: CandidateStatus) -> ScanCandidate {
        ScanCandidate {
            id: id.to_owned(),
            root_id: "/games".to_owned(),
            installation_id: format!("/games/{id}"),
            installation_root: format!("/games/{id}"),
            title: title.to_owned(),
            executable: format!("/games/{id}/game.exe"),
            working_directory: format!("/games/{id}"),
            relative_path: format!("{id}/game.exe"),
            kind: ExecutableKind::WindowsPe,
            role: ExecutableRole::GameBinary,
            engine: Engine::Native,
            recommended: true,
            auxiliary: false,
            ignored: false,
            root_confidence: Confidence::High,
            selection_confidence: Confidence::High,
            identity_confidence: Confidence::High,
            launch_confidence: Confidence::High,
            evidence: Vec::new(),
            metadata: ExecutableMetadata::default(),
            reasons: Vec::new(),
            status,
            launch_options: String::new(),
            compatibility_tool: None,
            manual: false,
        }
    }

    fn library(candidates: Vec<ScanCandidate>) -> LibrarySnapshot {
        LibrarySnapshot {
            target: crate::services::discovery::library::LibraryTarget {
                installation_id: "local".to_owned(),
                account_id: "local".to_owned(),
                label: "Local".to_owned(),
                confirmed: false,
            },
            candidates,
            installations: Vec::new(),
            shortcuts: Vec::new(),
            shortcut_matches: Vec::new(),
            scanned_at: None,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn filters_and_sorts_groups_instead_of_raw_candidates() {
        let library = library(vec![
            candidate("zeta", "Zeta", CandidateStatus::InSteam),
            candidate("alpha", "Alpha", CandidateStatus::Discovered),
            candidate("beta", "Beta", CandidateStatus::Conflict),
        ]);
        let preferences = LibraryViewPreferences::default();
        let titles: Vec<_> = groups(&library, preferences, "")
            .into_iter()
            .map(|group| group.title)
            .collect();
        assert_eq!(titles, ["Alpha", "Beta", "Zeta"]);

        let preferences = LibraryViewPreferences {
            filter: LibraryFilter::Conflict,
            ..preferences
        };
        let titles: Vec<_> = groups(&library, preferences, "")
            .into_iter()
            .map(|group| group.title)
            .collect();
        assert_eq!(titles, ["Beta"]);
    }

    #[test]
    fn searches_title_root_and_any_target() {
        let library = library(vec![candidate(
            "alpha",
            "Alpha",
            CandidateStatus::Discovered,
        )]);
        let preferences = LibraryViewPreferences::default();
        assert_eq!(groups(&library, preferences, "game.exe").len(), 1);
        assert_eq!(groups(&library, preferences, "missing").len(), 0);
    }
}
