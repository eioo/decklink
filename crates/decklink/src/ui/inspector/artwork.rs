use rune::{El, col, text};

use crate::app::AppState;
use crate::app::artwork_ui::provider_label;
use crate::ui::components::{Variant, button_compact, button_with_label};
use crate::ui::icons::IMAGE;
use crate::ui::theme::{Theme, type_};

use super::fields::disclosure;

pub fn panel(s: &AppState, t: &Theme, candidate_id: &str) -> El {
    let artwork = s.artwork_ui.for_candidate(candidate_id);
    let count = artwork.map(|artwork| artwork.choices.len()).unwrap_or(0);
    let provider = artwork.map(|artwork| provider_label(artwork.provider));
    let busy = s.artwork_ui.official_busy || s.artwork_ui.delete_busy || s.artwork_ui.match_busy;

    let mut content = col().w_full().gap(8.0);
    let status = match (count, provider) {
        (0, _) => "No artwork saved yet.".to_owned(),
        (1, Some(provider)) => format!("1 image saved · {provider}"),
        (count, Some(provider)) => format!("{count} images saved · {provider}"),
        (count, None) => format!("{count} images saved."),
    };
    content = content.child(
        text(status)
            .font(type_::METADATA)
            .color(if count == 0 { t.fg_faint } else { t.fg_muted })
            .wrap(),
    );

    if count > 0 {
        let mut view = button_with_label(
            "artwork-view-saved",
            "View saved artwork",
            Variant::Secondary,
            t,
        )
        .w_full();
        if busy {
            view = view.disabled(true).opacity(0.6);
        } else {
            view = view.on_press(|s: &mut AppState| s.open_saved_artwork());
        }
        content = content.child(view);
    }

    let official_label = if s.artwork_ui.official_busy {
        "Finding artwork…"
    } else {
        "Use official artwork"
    };
    let mut official =
        button_with_label("artwork-official", official_label, Variant::Secondary, t).w_full();
    if busy {
        official = official.disabled(true).opacity(0.6);
    } else {
        official = official.on_press(|s: &mut AppState| s.use_official_artwork());
    }
    content = content.child(official);

    let mut choose =
        button_with_label("artwork-griddb", "Use SteamGridDB", Variant::Secondary, t).w_full();
    if busy {
        choose = choose.disabled(true).opacity(0.6);
    } else {
        choose = choose.on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_artwork_picker(tx));
    }
    content = content.child(choose);

    if count > 0 {
        let delete_label = if s.artwork_ui.delete_busy {
            "Deleting…"
        } else {
            "Delete artwork"
        };
        let mut delete = button_compact("artwork-delete", delete_label, Variant::Danger, t);
        if busy {
            delete = delete.disabled(true).opacity(0.6);
        } else {
            delete = delete.on_press(|s: &mut AppState| s.delete_artwork());
        }
        content = content.child(delete);
    }

    if let Some(error) = &s.artwork_ui.error {
        content = content.child(
            text(error)
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    } else if let Some(error) = s.artwork_ui.selections.error() {
        content = content.child(
            text(error)
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    } else if let Some(notice) = &s.artwork_ui.notice {
        content = content.child(
            text(notice.clone())
                .font(type_::METADATA)
                .color(t.success)
                .wrap(),
        );
    } else if s.artwork_ui.selections.loading() {
        content = content.child(
            text("Loading saved artwork…")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    }

    let content = content.child(
        text("Official artwork uses the configured source; Steam matches are confirmed first.")
            .key("inspector-artwork-note")
            .font(type_::METADATA)
            .color(t.fg_faint)
            .wrap(),
    );

    disclosure(
        "inspector-artwork",
        "Artwork",
        &IMAGE,
        s.artwork_ui.panel_open,
        t,
        |s: &mut AppState| s.artwork_ui.panel_open = !s.artwork_ui.panel_open,
        content,
    )
}
