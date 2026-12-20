//! Official artwork application and the Steam match chooser.

use rune::{TextEdit, WakeKey};

use super::{AppState, OfficialRequest, PendingOfficial, PendingRename, SteamMatchDialog};
use crate::catalog::matcher::SteamCandidate;
use crate::services::artwork::OfficialArtworkOutcome;
use crate::services::discovery::library::CandidateEdit;

const NAME_FEEDBACK_WAKE: WakeKey = WakeKey::new(0x4e414d45);
const NAME_FEEDBACK_SECONDS: f64 = 0.85;

impl AppState {
    pub fn use_official_artwork(&mut self) {
        if self.artwork_ui.official_busy {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.artwork_ui.error =
                Some("DeckLink cannot fetch artwork without its app context.".to_owned());
            return;
        };
        let title = self.inspector.draft.title.text.trim().to_owned();
        if title.is_empty() {
            self.artwork_ui.error = Some("Enter a display name first.".to_owned());
            return;
        }
        let candidate_id = group.target.id.clone();
        self.artwork_ui.official_busy = true;
        self.artwork_ui.error = None;
        self.artwork_ui.notice = None;
        self.artwork_ui.match_dialog = None;
        self.artwork_ui.pending_official = Some(PendingOfficial {
            candidate_id: candidate_id.clone(),
            title: title.clone(),
            request: OfficialRequest::Panel,
        });
        self.artwork_ui.official.request(
            (context, candidate_id, title),
            |(context, candidate_id, title)| {
                context.apply_official_artwork(candidate_id, title, Some(true), None)
            },
        );
    }

    pub fn search_steam_matches(&mut self) {
        if self.artwork_ui.match_busy {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                dialog.error =
                    Some("DeckLink cannot search Steam without its app context.".to_owned());
            }
            return;
        };
        let Some(query) = self
            .artwork_ui
            .match_dialog
            .as_ref()
            .map(|dialog| dialog.query.text.trim().to_owned())
        else {
            return;
        };
        if query.is_empty() {
            if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                dialog.error = Some("Enter a game name to search Steam.".to_owned());
            }
            return;
        }
        let candidate_id = group.target.id.clone();
        self.artwork_ui.match_busy = true;
        if let Some(dialog) = &mut self.artwork_ui.match_dialog {
            dialog.error = None;
        }
        self.artwork_ui.pending_official = Some(PendingOfficial {
            candidate_id: candidate_id.clone(),
            title: query.clone(),
            request: OfficialRequest::MatchSearch,
        });
        self.artwork_ui.official.request(
            (context, candidate_id, query),
            |(context, candidate_id, query)| {
                context.apply_official_artwork(candidate_id, query, Some(true), Some(true))
            },
        );
    }

    pub fn choose_steam_match(&mut self, matched: SteamCandidate) {
        if self.artwork_ui.match_busy {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                dialog.error = Some(
                    "DeckLink cannot confirm the Steam match without its app context.".to_owned(),
                );
            }
            return;
        };
        let update_name = self
            .artwork_ui
            .match_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.update_name);
        let candidate_id = group.target.id.clone();
        if let Err(error) = context.confirm_steam_match(candidate_id.clone(), matched.app_id) {
            if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                dialog.error = Some(error);
            }
            return;
        }

        self.artwork_ui.match_busy = true;
        if let Some(dialog) = &mut self.artwork_ui.match_dialog {
            dialog.error = None;
        }
        self.artwork_ui.pending_official = Some(PendingOfficial {
            candidate_id: candidate_id.clone(),
            title: matched.name.clone(),
            request: OfficialRequest::MatchConfirm {
                matched: matched.clone(),
                update_name,
            },
        });
        self.artwork_ui.official.request(
            (context, candidate_id, matched.name.clone()),
            |(context, candidate_id, title)| {
                context.apply_official_artwork(candidate_id, title, None, Some(true))
            },
        );
    }

    pub fn close_steam_match_dialog(&mut self, tx: &mut rune::Tx) {
        if !self.can_close_overlay(crate::app::overlays::Overlay::SteamMatch) {
            return;
        }
        self.artwork_ui.match_dialog = None;
        tx.return_focus("artwork-official", true);
    }

    pub fn toggle_steam_match_update_name(&mut self) {
        if let Some(dialog) = &mut self.artwork_ui.match_dialog {
            dialog.update_name = !dialog.update_name;
        }
    }

    fn open_match_dialog(
        &mut self,
        title: &str,
        candidates: Vec<SteamCandidate>,
        error: Option<String>,
    ) {
        self.artwork_ui.match_dialog = Some(SteamMatchDialog {
            query: TextEdit::new(title),
            candidates,
            update_name: true,
            error,
        });
    }

    fn begin_rename(&mut self, candidate_id: &str, title: String) {
        let Some(library) = self.library.as_ref() else {
            return;
        };
        let Some(target) = library
            .candidates
            .iter()
            .find(|candidate| candidate.id == candidate_id)
        else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.artwork_ui.error = Some(
                "Artwork saved, but DeckLink cannot update the display name without its app context."
                    .to_owned(),
            );
            return;
        };
        let edit = CandidateEdit {
            id: target.id.clone(),
            title: title.clone(),
            executable: target.executable.clone(),
            working_directory: target.working_directory.clone(),
            launch_options: target.launch_options.clone(),
            compatibility_tool: target.compatibility_tool.clone().unwrap_or_default(),
        };
        self.artwork_ui.rename_busy = true;
        self.artwork_ui.pending_rename = Some(PendingRename {
            candidate_id: candidate_id.to_owned(),
            title,
        });
        self.artwork_ui
            .rename
            .request((context, edit), |(context, edit)| {
                context.update_candidate(edit)
            });
    }

    pub(super) fn poll_official_artwork(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let changed = self.poll_artwork_rename(now, tx);
        let Some(result) = self.artwork_ui.official.take() else {
            return changed;
        };
        let match_was_open = self.artwork_ui.match_dialog.is_some();
        let pending = self.artwork_ui.pending_official.take();
        self.artwork_ui.official_busy = false;
        self.artwork_ui.match_busy = false;
        let request = pending
            .as_ref()
            .map(|pending| pending.request.clone())
            .unwrap_or(OfficialRequest::Panel);
        match result {
            Ok(OfficialArtworkOutcome::Applied { artworks }) => {
                self.set_artwork_selected(artworks);
                self.artwork_ui.error = None;
                self.artwork_ui.notice = Some("Artwork saved.".to_owned());
                self.artwork_ui.match_dialog = None;
                if match_was_open {
                    tx.return_focus("artwork-official", true);
                }
                if let Some(PendingOfficial {
                    candidate_id,
                    request:
                        OfficialRequest::MatchConfirm {
                            matched,
                            update_name: true,
                        },
                    ..
                }) = pending
                {
                    let current_title = self
                        .inspected_group()
                        .map(|group| group.target.title)
                        .unwrap_or_default();
                    if matched.name != current_title {
                        self.begin_rename(&candidate_id, matched.name);
                    }
                }
            }
            Ok(OfficialArtworkOutcome::NeedsMatch { candidates, error }) => match request {
                OfficialRequest::Panel => {
                    let title = pending
                        .as_ref()
                        .map(|pending| pending.title.clone())
                        .unwrap_or_else(|| "Game".to_owned());
                    self.open_match_dialog(&title, candidates, error);
                }
                OfficialRequest::MatchSearch => {
                    if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                        dialog.candidates = candidates;
                        dialog.error = error;
                    }
                }
                OfficialRequest::MatchConfirm { .. } => {
                    if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                        dialog.error = Some(
                            "Steam still needs a confirmed match. Choose one of the suggestions."
                                .to_owned(),
                        );
                    }
                }
            },
            Err(error) => match request {
                OfficialRequest::Panel => self.artwork_ui.error = Some(error),
                OfficialRequest::MatchSearch | OfficialRequest::MatchConfirm { .. } => {
                    if let Some(dialog) = &mut self.artwork_ui.match_dialog {
                        dialog.error = Some(error);
                    }
                }
            },
        }
        true
    }

    fn poll_artwork_rename(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let Some(result) = self.artwork_ui.rename.take() else {
            return false;
        };
        self.artwork_ui.rename_busy = false;
        let pending = self.artwork_ui.pending_rename.take();
        match result {
            Ok(library) => {
                self.set_library(library);
                if let Some(pending) = pending
                    && self.inspector.candidate_id() == Some(pending.candidate_id.as_str())
                {
                    self.inspector.draft.title = TextEdit::new(pending.title);
                    let until = now + NAME_FEEDBACK_SECONDS;
                    self.inspector.name_feedback_until = Some(until);
                    self.inspector.name_feedback_id =
                        self.inspector.name_feedback_id.wrapping_add(1);
                    tx.wake_at_key(NAME_FEEDBACK_WAKE, until);
                }
                self.artwork_ui.notice = Some("Artwork saved; game name updated.".to_owned());
            }
            Err(error) => {
                self.artwork_ui.error = Some(format!(
                    "Artwork saved, but the game name was not updated. {error}"
                ));
            }
        }
        true
    }
}
