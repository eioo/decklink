//! Validation and decision merge for installation-level edits.

use crate::storage::installation_overrides::{
    InstallationOverride, TargetAnchor, upsert_installation_override,
};

use super::manual::validate_title;
use super::model::Installation;

const MAX_ID_CHARACTERS: usize = 200;
const MAX_TARGET_DECISIONS: usize = 256;

/// One requested change to an installation.
#[derive(Debug, Clone)]
pub struct InstallationEditRequest {
    pub id: String,
    pub title: Option<String>,
    pub preferred_target: Option<TargetAnchor>,
    pub alternative_target_ids: Vec<String>,
    pub ignored_target_ids: Vec<String>,
    pub app_id: Option<u64>,
    pub sgdb_game_id: Option<u64>,
    pub sgdb_name: Option<String>,
    pub confirmed: bool,
}

impl InstallationEditRequest {
    /// Carries decision-only fields forward while changing the title or target.
    pub fn preserving_existing(
        id: String,
        title: Option<String>,
        preferred_target: Option<TargetAnchor>,
        existing: Option<&InstallationOverride>,
    ) -> Self {
        Self {
            id,
            title,
            preferred_target,
            alternative_target_ids: existing
                .map(|decision| decision.alternative_target_ids.clone())
                .unwrap_or_default(),
            ignored_target_ids: existing
                .map(|decision| decision.ignored_target_ids.clone())
                .unwrap_or_default(),
            app_id: existing.and_then(|decision| decision.app_id),
            sgdb_game_id: existing.and_then(|decision| decision.sgdb_game_id),
            sgdb_name: existing.and_then(|decision| decision.sgdb_name.clone()),
            confirmed: existing.is_some_and(|decision| decision.confirmed),
        }
    }
}

/// The scan installation and stored decision the edit is resolved against.
#[derive(Debug, Clone, Copy, Default)]
pub struct InstallationEditContext<'a> {
    pub installation: Option<&'a Installation>,
    pub existing_decision: Option<&'a InstallationOverride>,
}

/// Validates an installation edit, resolves its root, and upserts the resulting
/// decision. The caller owns persistence.
pub fn apply_installation_edit(
    request: InstallationEditRequest,
    context: InstallationEditContext<'_>,
    decisions: &mut Vec<InstallationOverride>,
) -> Result<InstallationOverride, String> {
    if request.id.trim().is_empty() || request.id.chars().count() > MAX_ID_CHARACTERS {
        return Err("The installation identity is invalid.".to_owned());
    }
    if request.alternative_target_ids.len() > MAX_TARGET_DECISIONS
        || request.ignored_target_ids.len() > MAX_TARGET_DECISIONS
    {
        return Err("Too many target decisions for one installation.".to_owned());
    }
    if request
        .app_id
        .is_some_and(|app_id| app_id == 0 || app_id > u64::from(u32::MAX))
    {
        return Err("The local App ID is outside the Steam app range.".to_owned());
    }
    if request.sgdb_game_id.is_some_and(|id| id == 0) {
        return Err("The SteamGridDB game ID is invalid.".to_owned());
    }
    let title = match request.title {
        Some(title) if !title.trim().is_empty() => Some(validate_title(&title)?),
        _ => None,
    };

    let (root_id, root) = context
        .installation
        .map(|installation| (installation.root_id.clone(), installation.root.clone()))
        .or_else(|| {
            context
                .existing_decision
                .map(|decision| (decision.root_id.clone(), decision.root.clone()))
        })
        .ok_or_else(|| "The installation is no longer in the library.".to_owned())?;

    if let Some(target) = &request.preferred_target
        && (target.id.trim().is_empty()
            || target.executable.trim().is_empty()
            || target.working_directory.trim().is_empty())
    {
        return Err("The preferred target is malformed.".to_owned());
    }

    let decision = InstallationOverride {
        id: request.id,
        root_id,
        root,
        title,
        preferred_target: request.preferred_target,
        alternative_target_ids: request.alternative_target_ids,
        ignored_target_ids: request.ignored_target_ids,
        app_id: request.app_id,
        sgdb_game_id: request.sgdb_game_id,
        sgdb_name: request.sgdb_name,
        confirmed: request.confirmed,
    };
    upsert_installation_override(decisions, decision.clone());
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::model::{Confidence, Engine, LocalIdentity};

    fn installation() -> Installation {
        Installation {
            id: "aster".to_owned(),
            root_id: "/games".to_owned(),
            root: "/games/Aster".to_owned(),
            title: "Aster".to_owned(),
            engine: Engine::Unknown,
            root_confidence: Confidence::Medium,
            identity_confidence: Confidence::Unknown,
            identity: LocalIdentity::default(),
            launch_confidence: Confidence::Medium,
            recommended_target: None,
            targets: Vec::new(),
            evidence: Vec::new(),
            provisional: true,
        }
    }

    fn target() -> TargetAnchor {
        TargetAnchor {
            id: "/games/Aster/Aster.exe".to_owned(),
            executable: "/games/Aster/Aster.exe".to_owned(),
            working_directory: "/games/Aster".to_owned(),
            kind: ExecutableKind::WindowsPe,
            title: Some("Aster".to_owned()),
        }
    }

    fn request() -> InstallationEditRequest {
        InstallationEditRequest {
            id: "aster".to_owned(),
            title: Some("  Aster  ".to_owned()),
            preferred_target: Some(target()),
            alternative_target_ids: vec!["/games/Aster/Other.exe".to_owned()],
            ignored_target_ids: vec!["/games/Aster/Tool.exe".to_owned()],
            app_id: Some(1145360),
            sgdb_game_id: Some(1234),
            sgdb_name: Some("Aster".to_owned()),
            confirmed: true,
        }
    }

    #[test]
    fn applies_a_valid_edit_and_persists_the_expected_decision() {
        let installation = installation();
        let mut decisions = Vec::new();

        apply_installation_edit(
            request(),
            InstallationEditContext {
                installation: Some(&installation),
                existing_decision: None,
            },
            &mut decisions,
        )
        .expect("valid edit");

        assert_eq!(decisions.len(), 1);
        let decision = &decisions[0];
        assert_eq!(decision.root_id, "/games");
        assert_eq!(decision.root, "/games/Aster");
        assert_eq!(decision.title.as_deref(), Some("Aster"));
        assert_eq!(decision.app_id, Some(1145360));
        assert_eq!(decision.sgdb_game_id, Some(1234));
        assert_eq!(
            decision.alternative_target_ids,
            vec!["/games/Aster/Other.exe"]
        );
        assert_eq!(decision.ignored_target_ids, vec!["/games/Aster/Tool.exe"]);
        assert!(decision.confirmed);
        assert_eq!(
            decision
                .preferred_target
                .as_ref()
                .map(|target| target.id.as_str()),
            Some("/games/Aster/Aster.exe")
        );
    }

    #[test]
    fn falls_back_to_the_stored_root_when_the_scan_installation_is_gone() {
        let existing = InstallationOverride {
            id: "aster".to_owned(),
            root_id: "/old-games".to_owned(),
            root: "/old-games/Aster".to_owned(),
            title: None,
            preferred_target: None,
            alternative_target_ids: Vec::new(),
            ignored_target_ids: Vec::new(),
            app_id: None,
            sgdb_game_id: None,
            sgdb_name: None,
            confirmed: false,
        };
        let mut decisions = vec![existing.clone()];
        let mut edit = request();
        edit.title = None;
        edit.preferred_target = None;
        edit.alternative_target_ids.clear();
        edit.ignored_target_ids.clear();

        apply_installation_edit(
            edit,
            InstallationEditContext {
                installation: None,
                existing_decision: Some(&existing),
            },
            &mut decisions,
        )
        .expect("existing decision root");

        assert_eq!(decisions.len(), 1);
        assert_eq!(decisions[0].root_id, "/old-games");
        assert_eq!(decisions[0].root, "/old-games/Aster");
    }

    #[test]
    fn rejects_invalid_edits_without_touching_decisions() {
        let installation = installation();
        let context = InstallationEditContext {
            installation: Some(&installation),
            existing_decision: None,
        };

        let invalid: Vec<(InstallationEditRequest, &str)> = vec![
            (
                InstallationEditRequest {
                    id: "  ".to_owned(),
                    ..request()
                },
                "The installation identity is invalid.",
            ),
            (
                InstallationEditRequest {
                    alternative_target_ids: vec!["target".to_owned(); 257],
                    ..request()
                },
                "Too many target decisions for one installation.",
            ),
            (
                InstallationEditRequest {
                    app_id: Some(u64::from(u32::MAX) + 1),
                    ..request()
                },
                "The local App ID is outside the Steam app range.",
            ),
            (
                InstallationEditRequest {
                    sgdb_game_id: Some(0),
                    ..request()
                },
                "The SteamGridDB game ID is invalid.",
            ),
            (
                InstallationEditRequest {
                    title: Some("\u{1}".to_owned()),
                    ..request()
                },
                "The display name must not contain control characters.",
            ),
            (
                InstallationEditRequest {
                    preferred_target: Some(TargetAnchor {
                        executable: String::new(),
                        ..target()
                    }),
                    ..request()
                },
                "The preferred target is malformed.",
            ),
        ];

        for (edit, expected) in invalid {
            let mut decisions = Vec::new();
            let error =
                apply_installation_edit(edit, context, &mut decisions).expect_err("invalid edit");
            assert_eq!(error, expected);
            assert!(decisions.is_empty());
        }

        let mut decisions = Vec::new();
        let error = apply_installation_edit(
            request(),
            InstallationEditContext {
                installation: None,
                existing_decision: None,
            },
            &mut decisions,
        )
        .expect_err("missing installation");
        assert_eq!(error, "The installation is no longer in the library.");
        assert!(decisions.is_empty());
    }
}
