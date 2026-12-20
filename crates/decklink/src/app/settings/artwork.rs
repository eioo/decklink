//! Artwork source and SteamGridDB key settings actions.

use rune::{TextEdit, Tx};

use super::{AppState, ArtworkFeedback};
use crate::artwork::model::OfficialArtworkSource;

pub(super) fn refresh(s: &mut AppState) {
    if s.settings.artwork.source_loading
        || s.settings.artwork.source_busy
        || s.settings.artwork.status_loading
        || s.settings.artwork.key_busy
    {
        return;
    }
    let Some(context) = s.context.clone() else {
        return;
    };
    s.settings.artwork.source_loading = true;
    s.settings.artwork.status_loading = true;
    s.settings
        .artwork
        .source_load
        .request(context.clone(), |context| context.artwork_preferences());
    s.settings
        .artwork
        .status_load
        .request(context, |context| context.artwork_key_status());
}

pub fn set_artwork_source(s: &mut AppState, source: OfficialArtworkSource) {
    if s.settings.artwork.source_busy || s.settings.artwork.source == source {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork.source_error =
            Some("DeckLink cannot save the artwork source without its app context.".to_owned());
        return;
    };
    s.settings.artwork.source_busy = true;
    s.settings.artwork.source_error = None;
    s.settings
        .artwork
        .source_save
        .request((context, source), |(context, source)| {
            context.set_artwork_source(source)
        });
}

pub fn open_artwork_source_menu(s: &mut AppState, tx: &mut Tx) {
    if s.settings.artwork.source_loading || s.settings.artwork.source_busy {
        return;
    }
    let current = match s.settings.artwork.source {
        OfficialArtworkSource::Steam => "steam",
        OfficialArtworkSource::SteamGridDb => "steamgriddb",
    };
    let choices = vec![
        ("steam".to_owned(), "Steam Store (default)".to_owned()),
        ("steamgriddb".to_owned(), "SteamGridDB".to_owned()),
    ];
    s.menu.open(crate::app::menu::Menu::ArtworkSource);
    tx.popup_menu(
        rune::PopupMenu::picker(choices, current),
        "settings-artwork-source",
        |s: &mut AppState, picked, _| {
            s.menu.close();
            match picked {
                Some("steam") => set_artwork_source(s, OfficialArtworkSource::Steam),
                Some("steamgriddb") => set_artwork_source(s, OfficialArtworkSource::SteamGridDb),
                _ => {}
            }
        },
    );
}

pub fn begin_artwork_key_edit(s: &mut AppState) {
    s.settings.artwork.editing = true;
    s.settings.artwork.key = TextEdit::default();
    s.settings.artwork.feedback = None;
}

pub fn cancel_artwork_key_edit(s: &mut AppState) {
    if s.settings.artwork.key_busy {
        return;
    }
    s.settings.artwork.editing = false;
    s.settings.artwork.key = TextEdit::default();
    s.settings.artwork.feedback = None;
}

pub fn save_artwork_key(s: &mut AppState) {
    if s.settings.artwork.key_busy {
        return;
    }
    let key = s.settings.artwork.key.text.trim().to_owned();
    if key.is_empty() {
        s.settings.artwork.feedback = Some(ArtworkFeedback {
            error: true,
            text: "Enter a SteamGridDB API key first.".to_owned(),
        });
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork.feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot save the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork.key_busy = true;
    s.settings.artwork.feedback = None;
    s.settings
        .artwork
        .key_write
        .request((context, key), |(context, key)| {
            context.save_artwork_key(key)
        });
}

pub fn test_artwork_key(s: &mut AppState) {
    if s.settings.artwork.key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork.feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot test the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork.key_busy = true;
    s.settings.artwork.feedback = None;
    s.settings
        .artwork
        .key_test
        .request(context, |context| context.test_artwork_key());
}

pub fn clear_artwork_key(s: &mut AppState) {
    if s.settings.artwork.key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork.feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot clear the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork.key_busy = true;
    s.settings.artwork.feedback = None;
    s.settings
        .artwork
        .key_clear
        .request(context, |context| context.clear_artwork_key());
}

pub(super) fn poll(s: &mut AppState) -> bool {
    let mut changed = false;

    if let Some(result) = s.settings.artwork.source_load.take() {
        s.settings.artwork.source_loading = false;
        match result {
            Ok(preferences) => {
                s.settings.artwork.source = preferences.official_source;
                s.settings.artwork.source_error = None;
            }
            Err(error) => s.settings.artwork.source_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork.status_load.take() {
        s.settings.artwork.status_loading = false;
        match result {
            Ok(status) => {
                s.settings.artwork.editing = !status.configured;
                s.settings.artwork.status = Some(status);
                s.settings.artwork.status_error = None;
            }
            Err(error) => {
                s.settings.artwork.editing = true;
                s.settings.artwork.status_error = Some(error);
            }
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork.source_save.take() {
        s.settings.artwork.source_busy = false;
        match result {
            Ok(preferences) => {
                s.settings.artwork.source = preferences.official_source;
                s.settings.artwork.source_error = None;
            }
            Err(error) => s.settings.artwork.source_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork.key_write.take() {
        s.settings.artwork.key_busy = false;
        match result {
            Ok(status) => {
                let text = format!(
                    "{} Test it before choosing artwork.",
                    artwork_storage_saved(status.storage)
                );
                s.settings.artwork.status = Some(status);
                s.settings.artwork.status_error = None;
                s.settings.artwork.key = TextEdit::default();
                s.settings.artwork.editing = false;
                s.settings.artwork.feedback = Some(ArtworkFeedback { error: false, text });
            }
            Err(error) => {
                s.settings.artwork.feedback = Some(ArtworkFeedback {
                    error: true,
                    text: error,
                });
            }
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork.key_test.take() {
        s.settings.artwork.key_busy = false;
        s.settings.artwork.feedback = Some(match result {
            Ok(()) => ArtworkFeedback {
                error: false,
                text: "SteamGridDB accepted the key.".to_owned(),
            },
            Err(error) => ArtworkFeedback {
                error: true,
                text: error,
            },
        });
        changed = true;
    }

    if let Some(result) = s.settings.artwork.key_clear.take() {
        s.settings.artwork.key_busy = false;
        match result {
            Ok(status) => {
                s.settings.artwork.status = Some(status);
                s.settings.artwork.status_error = None;
                s.settings.artwork.key = TextEdit::default();
                s.settings.artwork.editing = true;
                s.settings.artwork.feedback = Some(ArtworkFeedback {
                    error: false,
                    text: "SteamGridDB key cleared.".to_owned(),
                });
            }
            Err(error) => {
                s.settings.artwork.feedback = Some(ArtworkFeedback {
                    error: true,
                    text: error,
                });
            }
        }
        changed = true;
    }

    changed
}

fn artwork_storage_saved(storage: &str) -> &'static str {
    match storage {
        "keyring" => "Key saved in the system keyring.",
        "file" => "Key saved in an owner-only local credentials file.",
        _ => "Key is active for this session only.",
    }
}
