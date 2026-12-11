use rune::{El, FileDialogOptions, Tx, col, row, text};

use crate::app::{AppState, settings as settings_state};
use crate::ui::components::{Variant, button_compact, button_with_label};
use crate::ui::theme::{RADIUS, Theme, type_};

use super::{error_text, header_row, section};

pub(super) fn view(s: &AppState, t: &Theme, first: bool) -> El {
    let mut add_folder = button_with_label(
        "settings-add-folder",
        if s.settings.roots_busy {
            "Updating…"
        } else {
            "Add folder"
        },
        Variant::Secondary,
        t,
    );
    if s.settings.roots_busy {
        add_folder = add_folder.disabled(true);
    } else {
        add_folder = add_folder.on_press(choose_folder);
    }

    let mut content =
        col()
            .w_full()
            .gap(10.0)
            .child(header_row(t, "Approved folders", Some(add_folder)));

    if let Some(error) = s
        .settings
        .roots_error
        .as_deref()
        .or(s.roots_error.as_deref())
    {
        content = content.child(error_text(t, error));
    }

    match &s.roots {
        None => {
            content = content.child(
                text("Loading approved folders…")
                    .font(type_::BODY)
                    .color(t.fg_faint),
            );
        }
        Some(roots) if roots.is_empty() => {
            content = content.child(
                text("No folders approved yet. Add a games folder before scanning.")
                    .font(type_::BODY)
                    .color(t.fg_muted),
            );
        }
        Some(roots) => {
            let mut list = col()
                .key("settings-roots")
                .w_full()
                .radius(RADIUS)
                .border(1.0, t.line)
                .fill(t.surface);
            for (index, root) in roots.iter().enumerate() {
                let mut remove = button_compact(
                    format!("remove-scan-root-{}", root.id),
                    "Remove",
                    Variant::Danger,
                    t,
                );
                if s.settings.roots_busy {
                    remove = remove.disabled(true);
                } else {
                    let id = root.id.clone();
                    remove = remove.on_press(move |s: &mut AppState| {
                        settings_state::remove_scan_root(s, id.clone())
                    });
                }
                let mut line = row()
                    .w_full()
                    .px(14.0)
                    .py(8.0)
                    .gap(12.0)
                    .center_y()
                    .flex_wrap()
                    .child(
                        text(root.path.clone())
                            .font(type_::BODY)
                            .color(t.fg_muted)
                            .grow(1.0)
                            .min_w(160.0)
                            .wrap_anywhere(),
                    )
                    .child(remove);
                if index > 0 {
                    line = line.border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle);
                }
                list = list.child(line);
            }
            content = content.child(list);
        }
    }

    let mut add_executable = button_with_label(
        "settings-add-executable",
        if s.settings.manual_busy {
            "Adding executable…"
        } else {
            "Add executable"
        },
        Variant::Primary,
        t,
    );
    if s.settings.manual_busy {
        add_executable = add_executable.disabled(true);
    } else {
        add_executable = add_executable.on_press(choose_executable);
    }

    let mut manual = col()
        .w_full()
        .pt(12.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .flex_wrap()
                .child(
                    text("Add a single game without scanning a folder.")
                        .font(type_::BODY)
                        .color(t.fg_muted)
                        .grow(1.0)
                        .min_w(180.0),
                )
                .child(add_executable),
        );
    if let Some(error) = &s.settings.manual_error {
        manual = manual.child(error_text(t, error));
    }
    if let Some(notice) = &s.settings.manual_notice {
        manual = manual.child(
            text(notice.clone())
                .font(type_::METADATA)
                .color(t.success)
                .wrap(),
        );
    }
    content = content.child(manual);

    section(
        t,
        "Scan roots",
        "Only folders you explicitly approve are scanned. Discovery does not follow symlinks and stops at safety limits.",
        first,
        vec![content],
    )
}

fn choose_folder(_s: &mut AppState, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Add a games folder".to_owned(),
        ..FileDialogOptions::default()
    };
    tx.open_folder(options, |s: &mut AppState, result, _| match result {
        Ok(Some(path)) => {
            settings_state::add_scan_root(s, path.to_string_lossy().into_owned());
        }
        Ok(None) => {}
        Err(error) => {
            settings_state::set_roots_error(
                s,
                format!("Could not open the folder picker: {error}"),
            );
        }
    });
}

fn choose_executable(_s: &mut AppState, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose a game executable".to_owned(),
        ..FileDialogOptions::default()
    };
    tx.open_file(options, |s: &mut AppState, result, _| match result {
        Ok(Some(path)) => {
            settings_state::add_manual_executable(s, path.to_string_lossy().into_owned());
        }
        Ok(None) => {}
        Err(error) => {
            s.settings.manual_error =
                Some(format!("Could not open the executable picker: {error}"));
        }
    });
}
