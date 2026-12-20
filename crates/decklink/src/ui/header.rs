use rune::{Cx, El, Tx, row, text};

use crate::app::AppState;
use crate::steam::live::models::SteamIntegrationMode;
use crate::ui::components::icon_button;
use crate::ui::icons::{CLOSE, MAXIMIZE, MINIMIZE, RESTORE};
use crate::ui::theme::{CONTROL, HEADER, HEADER_WIDE, RADIUS_WINDOW, Theme, type_};

fn steam_status(s: &AppState, t: &Theme) -> (rune::Color, &'static str, Option<&'static str>) {
    if s.steam.error().is_some() {
        return (t.danger, "Steam status unavailable", None);
    }
    let Some(status) = s.steam.value() else {
        return (t.fg_faint, "Checking Steam", None);
    };
    match status.mode {
        SteamIntegrationMode::Live => (t.success, "Steam connected", Some("Live integration")),
        SteamIntegrationMode::RunningDisconnected => (t.success, "Steam running", None),
        SteamIntegrationMode::Offline => (
            if status.steam_running {
                t.success
            } else {
                t.fg_muted
            },
            if status.steam_running {
                "Steam running"
            } else {
                "Steam is closed"
            },
            status.steam_running.then_some("Offline only"),
        ),
        SteamIntegrationMode::Incompatible => (
            t.warning,
            "Steam unsupported",
            status.steam_running.then_some("Live APIs unavailable"),
        ),
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>, t: &Theme, compact: bool) -> El {
    let (width, _) = cx.window_size();
    let height = if width >= 1536.0 { HEADER_WIDE } else { HEADER };
    let maximized = cx.is_maximized();

    let brand = row()
        .key("brand")
        .gap(10.0)
        .center_y()
        .child(rune::icon(&crate::ui::icons::ORBIT, 24.0))
        .child(text("DeckLink").font(type_::WORDMARK).color(t.fg));

    let drag = row()
        .key("header-drag")
        .grow(1.0)
        .h_full()
        .pl(16.0)
        .window_drag()
        .child(brand);

    let mut controls = row().key("window-controls").gap(2.0).center_y();
    if !maximized {
        controls = controls.child(
            icon_button(
                "window-minimize",
                "Minimize DeckLink",
                &MINIMIZE,
                CONTROL,
                t.fg_faint,
                t.raised,
                t.focus,
            )
            .on_press(|_: &mut AppState, tx: &mut Tx| tx.minimize()),
        );
        controls = controls.child(
            icon_button(
                "window-maximize",
                "Maximize DeckLink",
                &MAXIMIZE,
                CONTROL,
                t.fg_faint,
                t.raised,
                t.focus,
            )
            .on_press(|_: &mut AppState, tx: &mut Tx| tx.toggle_maximized()),
        );
    } else {
        controls = controls.child(
            icon_button(
                "window-restore",
                "Restore DeckLink",
                &RESTORE,
                CONTROL,
                t.fg_faint,
                t.raised,
                t.focus,
            )
            .on_press(|_: &mut AppState, tx: &mut Tx| tx.toggle_maximized()),
        );
        controls = controls.child(
            icon_button(
                "window-minimize",
                "Minimize DeckLink",
                &MINIMIZE,
                CONTROL,
                t.fg_faint,
                t.raised,
                t.focus,
            )
            .on_press(|_: &mut AppState, tx: &mut Tx| tx.minimize()),
        );
    }
    controls = controls.child(
        icon_button(
            "window-close",
            "Close DeckLink",
            &CLOSE,
            CONTROL,
            t.fg_faint,
            t.danger.alpha(0.16),
            t.focus,
        )
        .on_press(|_: &mut AppState, tx: &mut Tx| tx.close_window()),
    );

    let steam = if compact {
        row().gap(8.0).center_y()
    } else {
        let (color, label, detail) = steam_status(s, t);
        row()
            .gap(10.0)
            .center_y()
            .child(crate::ui::components::status_line(t, color, label, detail))
    };

    row()
        .key("app-header")
        .w_full()
        .h(height)
        .pr(20.0)
        .gap(16.0)
        .center_y()
        .fill(t.surface)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.line)
        .clip_corners([RADIUS_WINDOW, RADIUS_WINDOW, 0.0, 0.0])
        .child(drag)
        .child(steam)
        .child(controls)
}
