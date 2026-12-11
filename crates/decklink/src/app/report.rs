//! Discovery report visibility, decision drafts and PICS validation.

use std::collections::{HashMap, HashSet};

use rune::{Latest, TextEdit, Tx};

use crate::app::AppState;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::model::Installation;
use crate::services::discovery::identity::{
    SteamIdentityRequest, SteamIdentityTarget, SteamIdentityValidation,
};
use crate::services::discovery::library::{InstallationEdit, LibrarySnapshot};
use crate::storage::installation_overrides::TargetAnchor;

#[derive(Default)]
pub struct ReportState {
    pub open: bool,
    pub evidence: HashSet<String>,
    pub drafts: HashMap<String, ReportDraft>,
    pub saving: Option<String>,
    pub validating: Option<String>,
    pub notice: Option<ReportFeedback>,
    pub error: Option<ReportFeedback>,
    save: Latest<Result<LibrarySnapshot, String>>,
    validate: Latest<Result<Vec<SteamIdentityValidation>, String>>,
}

pub struct ReportDraft {
    pub title: TextEdit,
    pub app_id: TextEdit,
    pub sgdb_id: TextEdit,
    pub sgdb_name: TextEdit,
    pub preferred: Option<String>,
    pub alternative: HashSet<String>,
    pub ignored: HashSet<String>,
    pub confirmed: bool,
}

#[derive(Clone)]
pub struct ReportFeedback {
    pub installation_id: String,
    pub text: String,
}

impl ReportState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.save.set_waker(waker.clone());
        self.validate.set_waker(waker);
    }

    pub fn sync(&mut self, library: &LibrarySnapshot) {
        let ids: HashSet<&str> = library
            .installations
            .iter()
            .map(|installation| installation.id.as_str())
            .collect();
        self.drafts.retain(|id, _| ids.contains(id.as_str()));
        for installation in &library.installations {
            if self.drafts.contains_key(&installation.id) {
                continue;
            }
            let candidates: Vec<&ScanCandidate> = library
                .candidates
                .iter()
                .filter(|candidate| candidate.installation_id == installation.id)
                .collect();
            self.drafts.insert(
                installation.id.clone(),
                ReportDraft::new(installation, &candidates),
            );
        }
    }

    pub fn toggle_evidence(&mut self, installation_id: &str) {
        if !self.evidence.remove(installation_id) {
            self.evidence.insert(installation_id.to_owned());
        }
    }

    pub fn clear_feedback(&mut self, installation_id: &str) {
        if self
            .notice
            .as_ref()
            .is_some_and(|notice| notice.installation_id == installation_id)
        {
            self.notice = None;
        }
        if self
            .error
            .as_ref()
            .is_some_and(|error| error.installation_id == installation_id)
        {
            self.error = None;
        }
    }

    fn set_notice(&mut self, installation_id: &str, text: impl Into<String>) {
        self.error = None;
        self.notice = Some(ReportFeedback {
            installation_id: installation_id.to_owned(),
            text: text.into(),
        });
    }

    fn set_error(&mut self, installation_id: &str, text: impl Into<String>) {
        self.notice = None;
        self.error = Some(ReportFeedback {
            installation_id: installation_id.to_owned(),
            text: text.into(),
        });
    }
}

impl ReportDraft {
    fn new(installation: &Installation, candidates: &[&ScanCandidate]) -> Self {
        let preferred = installation
            .recommended_target
            .clone()
            .or_else(|| candidates.first().map(|candidate| candidate.id.clone()));
        Self {
            title: TextEdit::new(installation.title.clone()),
            app_id: TextEdit::new(
                installation
                    .identity
                    .app_id
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
            ),
            sgdb_id: TextEdit::new(
                installation
                    .identity
                    .sgdb_game_id
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
            ),
            sgdb_name: TextEdit::new(installation.identity.sgdb_name.clone().unwrap_or_default()),
            preferred,
            alternative: candidates
                .iter()
                .filter(|candidate| !candidate.recommended && !candidate.auxiliary)
                .map(|candidate| candidate.id.clone())
                .collect(),
            ignored: candidates
                .iter()
                .filter(|candidate| candidate.ignored)
                .map(|candidate| candidate.id.clone())
                .collect(),
            confirmed: !installation.provisional,
        }
    }
}

impl AppState {
    pub fn toggle_report(&mut self, tx: &mut Tx) {
        if self.report.open {
            self.close_report(tx);
        } else {
            self.open_report(tx);
        }
    }

    pub fn open_report(&mut self, tx: &mut Tx) {
        if self.inspector.is_open() {
            if self.inspector_dirty() {
                self.inspector.confirm_discard = true;
                return;
            }
            self.close_inspector();
        }
        self.report.open = true;
        self.report.evidence.clear();
        self.report.drafts.clear();
        self.report.notice = None;
        self.report.error = None;
        if let Some(library) = &self.library {
            self.report.sync(library);
        }
        tx.scroll_to_instant("library-shelf", 0.0, 0.0);
        tx.focus("report-close", true);
    }

    pub fn close_report(&mut self, tx: &mut Tx) {
        self.report.open = false;
        tx.return_focus("library-report", true);
    }

    pub fn toggle_report_evidence(&mut self, installation_id: &str) {
        self.report.toggle_evidence(installation_id);
    }

    pub fn set_report_preferred(&mut self, installation_id: &str, target_id: &str) {
        if let Some(draft) = self.report.drafts.get_mut(installation_id) {
            draft.preferred = Some(target_id.to_owned());
            self.report.clear_feedback(installation_id);
        }
    }

    pub fn toggle_report_alternative(&mut self, installation_id: &str, target_id: &str) {
        if let Some(draft) = self.report.drafts.get_mut(installation_id) {
            if !draft.alternative.remove(target_id) {
                draft.alternative.insert(target_id.to_owned());
            }
            self.report.clear_feedback(installation_id);
        }
    }

    pub fn toggle_report_ignored(&mut self, installation_id: &str, target_id: &str) {
        if let Some(draft) = self.report.drafts.get_mut(installation_id) {
            if !draft.ignored.remove(target_id) {
                draft.ignored.insert(target_id.to_owned());
            }
            self.report.clear_feedback(installation_id);
        }
    }

    pub fn toggle_report_confirmed(&mut self, installation_id: &str) {
        if let Some(draft) = self.report.drafts.get_mut(installation_id) {
            draft.confirmed = !draft.confirmed;
            self.report.clear_feedback(installation_id);
        }
    }

    pub fn save_report_installation(&mut self, installation_id: &str) {
        if self.report.saving.is_some() || self.report.validating.is_some() {
            return;
        }
        let edit = match self.report_edit(installation_id) {
            Ok(edit) => edit,
            Err(error) => {
                self.report.set_error(installation_id, error);
                return;
            }
        };
        let Some(context) = self.context.clone() else {
            self.report.set_error(
                installation_id,
                "DeckLink cannot save installation decisions without its app context.",
            );
            return;
        };
        self.report.clear_feedback(installation_id);
        self.report.saving = Some(installation_id.to_owned());
        self.report
            .save
            .request(context, move |context| context.update_installation(edit));
    }

    pub fn validate_report_installation(&mut self, installation_id: &str) {
        if self.report.saving.is_some() || self.report.validating.is_some() {
            return;
        }
        let Some(library) = &self.library else {
            self.report
                .set_error(installation_id, "The library is not loaded.");
            return;
        };
        let Some(draft) = self.report.drafts.get(installation_id) else {
            return;
        };
        let app_id = match parse_optional_id(&draft.app_id.text, "local App ID") {
            Ok(Some(app_id)) => app_id,
            Ok(None) => {
                self.report.set_error(
                    installation_id,
                    "Enter a local App ID before PICS validation.",
                );
                return;
            }
            Err(error) => {
                self.report.set_error(installation_id, error);
                return;
            }
        };
        let Some(installation) = library
            .installations
            .iter()
            .find(|installation| installation.id == installation_id)
        else {
            return;
        };
        let targets = library
            .candidates
            .iter()
            .filter(|candidate| candidate.installation_id == installation_id)
            .map(|candidate| SteamIdentityTarget {
                id: candidate.id.clone(),
                relative_path: if candidate.relative_path.is_empty() {
                    candidate.executable.clone()
                } else {
                    candidate.relative_path.clone()
                },
            })
            .collect();
        let requests = vec![SteamIdentityRequest {
            installation_id: installation_id.to_owned(),
            app_id,
            installation_root: installation.root.clone(),
            targets,
        }];
        let Some(context) = self.context.clone() else {
            self.report.set_error(
                installation_id,
                "DeckLink cannot validate with PICS without its app context.",
            );
            return;
        };
        self.report.clear_feedback(installation_id);
        self.report.validating = Some(installation_id.to_owned());
        self.report.validate.request(context, move |context| {
            context.validate_steam_identities(requests)
        });
    }

    pub fn poll_report(&mut self) -> bool {
        let mut changed = false;
        if let Some(result) = self.report.save.take() {
            let installation_id = self.report.saving.take().unwrap_or_default();
            match result {
                Ok(library) => {
                    self.set_library(library);
                    self.report.set_notice(&installation_id, "Saved.");
                }
                Err(error) => self.report.set_error(&installation_id, error),
            }
            changed = true;
        }
        if let Some(result) = self.report.validate.take() {
            let installation_id = self.report.validating.take().unwrap_or_default();
            match result {
                Ok(validations) => {
                    self.refresh_library();
                    let text = match validations.first() {
                        Some(validation) if validation.validated => {
                            format!(
                                "PICS validated {}.",
                                validation.name.as_deref().unwrap_or("the App ID")
                            )
                        }
                        _ => "PICS did not validate this App ID.".to_owned(),
                    };
                    self.report.set_notice(&installation_id, text);
                }
                Err(error) => self.report.set_error(&installation_id, error),
            }
            changed = true;
        }
        changed
    }

    pub(super) fn report_edit(&self, installation_id: &str) -> Result<InstallationEdit, String> {
        let draft = self
            .report
            .drafts
            .get(installation_id)
            .ok_or_else(|| "The installation decisions are no longer available.".to_owned())?;
        let library = self
            .library
            .as_ref()
            .ok_or_else(|| "The library is not loaded.".to_owned())?;
        let app_id = parse_optional_id(&draft.app_id.text, "local App ID")?;
        let sgdb_id = parse_optional_id(&draft.sgdb_id.text, "SGDB game ID")?;
        let title = draft.title.text.trim();
        let sgdb_name = draft.sgdb_name.text.trim();
        let preferred_target = draft.preferred.as_deref().and_then(|target_id| {
            library
                .candidates
                .iter()
                .find(|candidate| candidate.id == target_id)
                .map(|candidate| TargetAnchor {
                    id: candidate.id.clone(),
                    executable: candidate.executable.clone(),
                    working_directory: candidate.working_directory.clone(),
                    kind: candidate.kind,
                    title: Some(candidate.title.clone()),
                })
        });
        let mut alternative_target_ids: Vec<String> = draft.alternative.iter().cloned().collect();
        alternative_target_ids.sort();
        let mut ignored_target_ids: Vec<String> = draft.ignored.iter().cloned().collect();
        ignored_target_ids.sort();
        Ok(InstallationEdit {
            id: installation_id.to_owned(),
            title: (!title.is_empty()).then(|| title.to_owned()),
            preferred_target,
            alternative_target_ids,
            ignored_target_ids,
            app_id,
            sgdb_game_id: sgdb_id,
            sgdb_name: (!sgdb_name.is_empty()).then(|| sgdb_name.to_owned()),
            confirmed: draft.confirmed,
        })
    }
}

fn parse_optional_id(value: &str, label: &str) -> Result<Option<u64>, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    match trimmed.parse::<u64>() {
        Ok(0) | Err(_) => Err(format!("Enter a numeric {label}.")),
        Ok(id) => Ok(Some(id)),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_optional_id;

    #[test]
    fn optional_ids_require_positive_numbers() {
        assert_eq!(parse_optional_id("", "App ID"), Ok(None));
        assert_eq!(parse_optional_id("  ", "App ID"), Ok(None));
        assert_eq!(parse_optional_id("42", "App ID"), Ok(Some(42)));
        assert_eq!(
            parse_optional_id("0", "App ID"),
            Err("Enter a numeric App ID.".to_owned())
        );
        assert_eq!(
            parse_optional_id("-2", "App ID"),
            Err("Enter a numeric App ID.".to_owned())
        );
        assert_eq!(
            parse_optional_id("1.5", "App ID"),
            Err("Enter a numeric App ID.".to_owned())
        );
    }
}
