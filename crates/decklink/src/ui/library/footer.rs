use rune::{El, row, spacer, text};

use crate::app::AppState;
use crate::ui::components::{Variant, button, status_dot};
use crate::ui::theme::{Theme, type_};

pub fn view(s: &AppState, t: &Theme, narrow: bool) -> El {
    let count = match s.selected_count() {
        0 => "No games selected".to_owned(),
        1 => "1 game selected".to_owned(),
        count => format!("{count} games selected"),
    };

    let hidden = s.hidden_selected_count();
    let visible_selectable = s.visible_selectable_ids();
    let all_visible_selected = s.all_visible_selected();
    let mut footer = row()
        .key("selection-footer")
        .w_full()
        .h(64.0)
        .px(if narrow { 16.0 } else { 24.0 })
        .gap(8.0)
        .center_y()
        .fill(t.surface)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line)
        .child(
            text(count)
                .role("status")
                .live_region(rune::LiveRegion::Polite)
                .font(type_::COMPACT)
                .color(if s.selected_count() == 0 {
                    t.fg_muted
                } else {
                    t.fg
                }),
        )
        .child(
            button(
                "selection-toggle-shown",
                if all_visible_selected {
                    "Deselect shown"
                } else {
                    "Select all shown"
                },
                Variant::Secondary,
                t,
            )
            .disabled(visible_selectable.is_empty())
            .on_press(|s: &mut AppState| s.toggle_visible_selection()),
        )
        .child(
            button("clear-selection", "Deselect all", Variant::Ghost, t)
                .disabled(s.selected_count() == 0)
                .on_press(|s: &mut AppState| s.clear_selection()),
        );
    if hidden > 0 {
        footer = footer
            .child(status_dot(t.warning))
            .child(
                text(format!(
                    "{hidden} selected {} hidden by filters",
                    if hidden == 1 { "game" } else { "games" }
                ))
                .key("selection-hidden")
                .role("status")
                .live_region(rune::LiveRegion::Polite)
                .font(type_::METADATA)
                .color(t.warning)
                .max_lines(1)
                .min_w(0.0),
            )
            .child(
                button("selection-show-all", "Show all", Variant::Ghost, t)
                    .on_press(|s: &mut AppState| s.show_all_selected()),
            );
    }
    footer.child(spacer()).child(
        button("exit-selection", "Exit selection", Variant::Secondary, t)
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.toggle_selection_mode(tx)),
    )
}
