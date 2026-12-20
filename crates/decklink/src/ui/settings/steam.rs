use rune::{El, col, row, text};

use crate::app::{AppState, settings as settings_state};
use crate::steam::targets::{SteamAccount, SteamFlavor, SteamInstallation, SteamOverview};
use crate::ui::components::{Variant, button_compact, button_with_label, status_dot, status_line};
use crate::ui::theme::{RADIUS, Theme, type_};

use super::{error_text, header_row, section};

pub(super) fn view(s: &AppState, t: &Theme, first: bool) -> El {
    let busy = s.settings.steam.loading() || s.settings.steam.target_busy;
    let mut refresh = button_with_label(
        "settings-refresh-steam",
        if busy { "Detecting…" } else { "Refresh" },
        Variant::Secondary,
        t,
    );
    if busy {
        refresh = refresh.disabled(true);
    } else {
        refresh = refresh.on_press(|s: &mut AppState| settings_state::refresh_steam(s));
    }

    let mut content =
        col()
            .w_full()
            .gap(10.0)
            .child(header_row(t, "Detected installations", Some(refresh)));

    if let Some(error) = s.settings.steam.error() {
        content = content.child(error_text(t, error));
    }

    match s.settings.steam.value() {
        None => {
            content = content.child(
                text(if s.settings.steam.loading() {
                    "Looking for Steam installations…"
                } else {
                    "Steam detection has not run."
                })
                .font(type_::BODY)
                .color(t.fg_faint),
            );
        }
        Some(overview) if overview.installations.is_empty() => {
            content = content.child(
                text("No Steam installation found. DeckLink checks the usual native and Flatpak Steam locations, including mounted Steam library folders.")
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
            );
        }
        Some(overview) => {
            for installation in &overview.installations {
                content = content.child(installation_card(
                    t,
                    overview,
                    installation,
                    s.settings.steam.target_busy,
                ));
            }
        }
    }

    if let Some(overview) = s.settings.steam.value()
        && !overview.warnings.is_empty()
    {
        let mut warnings = col().w_full().gap(4.0);
        for warning in &overview.warnings {
            warnings = warnings.child(text(warning).font(type_::METADATA).color(t.warning).wrap());
        }
        content = content.child(warnings);
    }

    section(
        t,
        "Steam target",
        "DeckLink checks common native and Flatpak Steam locations, then reads account and shortcut metadata. Confirm the account used for duplicate checks and the Library target.",
        first,
        vec![content],
    )
}

fn installation_card(
    t: &Theme,
    overview: &SteamOverview,
    installation: &SteamInstallation,
    busy: bool,
) -> El {
    let flavor = match installation.flavor {
        SteamFlavor::Native => "Native Steam",
        SteamFlavor::Flatpak => "Flatpak Steam",
    };
    let mut card = col()
        .key(format!("steam-install-{}", installation.id))
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.line)
        .fill(t.surface)
        .child(
            row()
                .w_full()
                .px(14.0)
                .py(10.0)
                .gap(12.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(flavor).font(type_::COMPACT).color(t.fg))
                        .child(
                            text(installation.path.clone())
                                .font(type_::METADATA)
                                .color(t.fg_faint)
                                .wrap_anywhere(),
                        ),
                )
                .child(status_line(t, t.fg_faint, "Read only", None)),
        );

    if installation.accounts.is_empty() {
        return card.child(
            row().w_full().px(14.0).py(10.0).child(
                text("No accounts found in this installation.")
                    .font(type_::BODY)
                    .color(t.fg_faint),
            ),
        );
    }

    for (index, account) in installation.accounts.iter().enumerate() {
        card = card.child(account_row(
            t,
            overview,
            installation,
            account,
            busy,
            index > 0,
        ));
    }
    card
}

fn account_row(
    t: &Theme,
    overview: &SteamOverview,
    installation: &SteamInstallation,
    account: &SteamAccount,
    busy: bool,
    divided: bool,
) -> El {
    let selected = overview.selected.as_ref().is_some_and(|selection| {
        selection.installation_id == installation.id && selection.account_id == account.id
    });
    let detail = if let Some(error) = &account.read_error {
        format!("Shortcuts unreadable · {error}")
    } else if let Some(count) = account.shortcut_count {
        match count {
            1 => "1 existing shortcut".to_owned(),
            count => format!("{count} existing shortcuts"),
        }
    } else {
        "Shortcut count unavailable".to_owned()
    };

    let mut action = row().gap(10.0).center_y();
    if selected {
        action = action.child(status_dot(t.success)).child(
            text("Selected target")
                .font(type_::METADATA)
                .color(t.success),
        );
    } else {
        let mut use_account = button_compact(
            format!("use-steam-account-{}", account.id),
            "Use this account",
            Variant::Secondary,
            t,
        );
        if busy || account.read_error.is_some() {
            use_account = use_account.disabled(true);
        } else {
            let installation_id = installation.id.clone();
            let account_id = account.id.clone();
            use_account = use_account.on_press(move |s: &mut AppState| {
                settings_state::select_steam(s, installation_id.clone(), account_id.clone())
            });
        }
        action = action.child(use_account);
    }

    let mut line = row()
        .w_full()
        .px(14.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(
            col()
                .grow(1.0)
                .min_w(160.0)
                .gap(2.0)
                .child(text(account.label.clone()).font(type_::COMPACT).color(t.fg))
                .child(
                    text(detail)
                        .font(type_::METADATA)
                        .color(if account.read_error.is_some() {
                            t.danger
                        } else {
                            t.fg_faint
                        })
                        .wrap(),
                ),
        )
        .child(
            text(format!("Account ID {}", account.id))
                .font(type_::METADATA)
                .color(t.fg_faint),
        )
        .child(action);
    if divided {
        line = line.border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle);
    }
    line
}
