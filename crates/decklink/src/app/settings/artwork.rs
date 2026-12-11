//! Artwork source and SteamGridDB key settings actions.

use rune::{TextEdit, Tx};

use super::{AppState, ArtworkFeedback};
use crate::artwork::model::OfficialArtworkSource;

pub(super) fn refresh(s: &mut AppState) {
    if s.settings.artwork_source_loading
        || s.settings.artwork_source_busy
        || s.settings.artwork_status_loading
        || s.settings.artwork_key_busy
    {
        return;
    }
    let Some(context) = s.context.clone() else {
        return;
    };
    s.settings.artwork_source_loading = true;
    s.settings.artwork_status_loading = true;
    s.settings
        .artwork_source_load
        .request(context.clone(), |context| context.artwork_preferences());
    s.settings
        .artwork_status_load
        .request(context, |context| context.artwork_key_status());
}

pub fn set_artwork_source(s: &mut AppState, source: OfficialArtworkSource) {
    if s.settings.artwork_source_busy || s.settings.artwork_source == source {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_source_error =
            Some("DeckLink cannot save the artwork source without its app context.".to_owned());
        return;
    };
    s.settings.artwork_source_busy = true;
    s.settings.artwork_source_error = None;
    s.settings
        .artwork_source_save
        .request((context, source), |(context, source)| {
            context.set_artwork_source(source)
        });
}

pub fn open_artwork_source_menu(s: &mut AppState, tx: &mut Tx) {
    if s.settings.artwork_source_loading || s.settings.artwork_source_busy {
        return;
    }
    let current = match s.settings.artwork_source {
        OfficialArtworkSource::Steam => "steam",
        OfficialArtworkSource::SteamGridDb => "steamgriddb",
    };
    let choices = vec![
        ("steam".to_owned(), "Steam Store (default)".to_owned()),
        ("steamgriddb".to_owned(), "SteamGridDB".to_owned()),
    ];
    s.settings.artwork_source_menu_open = true;
    tx.popup_menu(
        rune::PopupMenu::picker(choices, current),
        "settings-artwork-source",
        |s: &mut AppState, picked, _| {
            s.settings.artwork_source_menu_open = false;
            match picked {
                Some("steam") => set_artwork_source(s, OfficialArtworkSource::Steam),
                Some("steamgriddb") => set_artwork_source(s, OfficialArtworkSource::SteamGridDb),
                _ => {}
            }
        },
    );
}

pub fn begin_artwork_key_edit(s: &mut AppState) {
    s.settings.artwork_editing = true;
    s.settings.artwork_key = TextEdit::default();
    s.settings.artwork_feedback = None;
}

pub fn cancel_artwork_key_edit(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    s.settings.artwork_editing = false;
    s.settings.artwork_key = TextEdit::default();
    s.settings.artwork_feedback = None;
}

pub fn save_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let key = s.settings.artwork_key.text.trim().to_owned();
    if key.is_empty() {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "Enter a SteamGridDB API key first.".to_owned(),
        });
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot save the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_write
        .request((context, key), |(context, key)| {
            context.save_artwork_key(key)
        });
}

pub fn test_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot test the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_test
        .request(context, |context| context.test_artwork_key());
}

pub fn clear_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot clear the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_clear
        .request(context, |context| context.clear_artwork_key());
}
