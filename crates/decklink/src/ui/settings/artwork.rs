use rune::{Align, El, col, icon, row, text, text_input};

use crate::app::{AppState, settings as settings_state};
use crate::artwork::model::OfficialArtworkSource;
use crate::ui::components::{
    Variant, button_compact, button_with_label, select_trigger, status_dot,
};
use crate::ui::icons::SHIELD;
use crate::ui::theme::{CONTROL, RADIUS, Theme, type_};

use super::{error_text, section};

pub(super) fn view(s: &AppState, t: &Theme, first: bool) -> El {
    let busy = s.settings.artwork.source_loading
        || s.settings.artwork.source_busy
        || s.settings.artwork.status_loading
        || s.settings.artwork.key_busy;
    let source_label = match s.settings.artwork.source {
        OfficialArtworkSource::Steam => "Steam Store (default)",
        OfficialArtworkSource::SteamGridDb => "SteamGridDB",
    };
    let source_detail = match s.settings.artwork.source {
        OfficialArtworkSource::Steam => {
            "Uses the local Steam catalog and official Steam Store images. No API key is required."
        }
        OfficialArtworkSource::SteamGridDb => {
            "Uses official-style SteamGridDB artwork. New games may not have an official style."
        }
    };

    let mut source = col()
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.line)
        .fill(t.surface)
        .padding(14.0)
        .gap(8.0)
        .child(
            text("Official artwork source")
                .font(type_::LABEL)
                .color(t.fg_muted),
        )
        .child(select_trigger(
            "settings-artwork-source",
            "Official artwork source",
            source_label,
            busy,
            s.menu.is_open(crate::app::menu::Menu::ArtworkSource),
            t,
            |s: &mut AppState, tx| settings_state::open_artwork_source_menu(s, tx),
        ))
        .child(
            text(source_detail)
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        );
    if let Some(error) = &s.settings.artwork.source_error {
        source = source.child(error_text(t, error));
    }

    let mut content = col().w_full().gap(10.0).child(source);

    content = content.child(key_card(s, t, busy));

    if s.settings
        .artwork
        .status
        .as_ref()
        .is_some_and(|status| status.configured && status.storage == "file")
    {
        content = content.child(
            text("The system keyring is unavailable. The key is stored in an owner-only file in DeckLink's config directory; it is not encrypted at rest.")
                .font(type_::METADATA)
                .color(t.fg_muted)
                .wrap()
                .padding(10.0)
                .radius(RADIUS)
                .border(1.0, t.warning.alpha(0.3))
                .fill(t.warning.alpha(0.05)),
        );
    }

    if s.settings.artwork.editing {
        content = content.child(key_editor(s, t, busy));
    } else if s
        .settings
        .artwork
        .status
        .as_ref()
        .is_some_and(|status| status.configured)
    {
        content = content.child(key_actions(s, t, busy));
    }

    if let Some(feedback) = &s.settings.artwork.feedback {
        content = content.child(
            text(feedback.text.clone())
                .role(if feedback.error { "alert" } else { "status" })
                .font(type_::METADATA)
                .color(if feedback.error { t.danger } else { t.success })
                .wrap(),
        );
    }

    section(
        t,
        "Artwork",
        "Choose where official artwork comes from and configure the SteamGridDB key used by the picker.",
        first,
        vec![content],
    )
}

fn key_card(s: &AppState, t: &Theme, busy: bool) -> El {
    let configured = s
        .settings
        .artwork
        .status
        .as_ref()
        .is_some_and(|status| status.configured);
    let storage = s
        .settings
        .artwork
        .status
        .as_ref()
        .map(|status| status.storage)
        .unwrap_or("session");
    let description = if let Some(error) = &s.settings.artwork.status_error {
        error.clone()
    } else if s.settings.artwork.status_loading {
        "Checking…".to_owned()
    } else if !configured {
        "Not configured".to_owned()
    } else {
        storage_description(storage).to_owned()
    };
    let badge = if s.settings.artwork.status_error.is_some() {
        "Unavailable"
    } else if s.settings.artwork.status_loading {
        "Checking…"
    } else if !configured {
        "Not configured"
    } else {
        storage_badge(storage)
    };
    let mut line = row()
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.line)
        .fill(t.surface)
        .padding(14.0)
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(
            col()
                .grow(1.0)
                .min_w(180.0)
                .gap(2.0)
                .child(text("API key").font(type_::COMPACT).color(t.fg_muted))
                .child(
                    text(description)
                        .font(type_::METADATA)
                        .color(if s.settings.artwork.status_error.is_some() {
                            t.danger
                        } else {
                            t.fg_faint
                        })
                        .wrap(),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(if configured && s.settings.artwork.status_error.is_none() {
                    status_dot(t.success)
                } else {
                    icon(&SHIELD, 14.0).color(if s.settings.artwork.status_error.is_some() {
                        t.danger
                    } else {
                        t.fg_faint
                    })
                })
                .child(text(badge).font(type_::METADATA).color(
                    if configured && s.settings.artwork.status_error.is_none() {
                        t.fg_muted
                    } else {
                        t.fg_faint
                    },
                )),
        );
    if busy {
        line = line.opacity(0.75);
    }
    line
}

fn key_editor(s: &AppState, t: &Theme, busy: bool) -> El {
    let configured = s
        .settings
        .artwork
        .status
        .as_ref()
        .is_some_and(|status| status.configured);
    let can_save = !busy && !s.settings.artwork.key.text.trim().is_empty();
    let mut save = button_with_label(
        "settings-artwork-key-save",
        if s.settings.artwork.key_busy {
            "Saving…"
        } else {
            "Save key"
        },
        Variant::Primary,
        t,
    )
    .disabled(!can_save)
    .opacity(if can_save { 1.0 } else { 0.6 });
    if can_save {
        save = save.on_press(|s: &mut AppState| settings_state::save_artwork_key(s));
    }
    let field = text_input(&s.settings.artwork.key, type_::BODY)
        .align_y(Align::Center)
        .key("settings-artwork-key")
        .label("SteamGridDB API key")
        .single_line()
        .secure()
        .disabled(busy)
        .h(CONTROL)
        .px(12.0)
        .radius(RADIUS)
        .fill(t.window)
        .border(1.0, t.line)
        .placeholder("Paste your API key", t.fg_faint)
        .on_edit(|s: &mut AppState| &mut s.settings.artwork.key)
        .grow(1.0)
        .min_w(160.0);
    let mut actions = row().gap(8.0).flex_wrap();
    actions = actions.child(field).child(save);
    if configured {
        let mut cancel = button_with_label(
            "settings-artwork-key-cancel",
            "Cancel",
            Variant::Secondary,
            t,
        )
        .disabled(busy);
        if !busy {
            cancel = cancel.on_press(|s: &mut AppState| settings_state::cancel_artwork_key_edit(s));
        }
        actions = actions.child(cancel);
    }

    col()
        .w_full()
        .gap(6.0)
        .child(
            text(if configured {
                "Replace SteamGridDB key"
            } else {
                "SteamGridDB API key"
            })
            .font(type_::LABEL)
            .color(t.fg_muted),
        )
        .child(actions)
        .child(
            text("Create a key in your SteamGridDB profile preferences. DeckLink saves it in the system keyring when available, otherwise in an owner-only local file. It is never logged.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        )
}

fn key_actions(_s: &AppState, t: &Theme, busy: bool) -> El {
    let mut test = button_compact("settings-artwork-test", "Test key", Variant::Secondary, t);
    let mut replace = button_compact(
        "settings-artwork-replace",
        "Replace key",
        Variant::Secondary,
        t,
    );
    let mut clear = button_compact("settings-artwork-clear", "Clear key", Variant::Danger, t);
    if busy {
        test = test.disabled(true);
        replace = replace.disabled(true);
        clear = clear.disabled(true);
    } else {
        test = test.on_press(|s: &mut AppState| settings_state::test_artwork_key(s));
        replace = replace.on_press(|s: &mut AppState| settings_state::begin_artwork_key_edit(s));
        clear = clear.on_press(|s: &mut AppState| settings_state::clear_artwork_key(s));
    }
    row()
        .w_full()
        .gap(8.0)
        .flex_wrap()
        .child(test)
        .child(replace)
        .child(clear)
}

fn storage_badge(storage: &str) -> &'static str {
    match storage {
        "keyring" => "System keyring",
        "file" => "Local file",
        _ => "Session only",
    }
}

fn storage_description(storage: &str) -> &'static str {
    match storage {
        "keyring" => "Saved in the system keyring",
        "file" => "Saved in an owner-only local file",
        _ => "Configured for this session",
    }
}
