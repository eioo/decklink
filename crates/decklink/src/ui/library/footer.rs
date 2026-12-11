use rune::{El, row, spacer, text};

use crate::app::AppState;
use crate::ui::components::{Variant, button};
use crate::ui::theme::{Theme, type_};

pub fn view(s: &AppState, t: &Theme) -> El {
    let count = match s.selected_count() {
        0 => "No games selected".to_owned(),
        1 => "1 game selected".to_owned(),
        count => format!("{count} games selected"),
    };

    row()
        .key("selection-footer")
        .w_full()
        .h(64.0)
        .px(4.0)
        .gap(8.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line)
        .child(
            text(count)
                .font(type_::COMPACT)
                .color(if s.selected_count() == 0 {
                    t.fg_muted
                } else {
                    t.fg
                }),
        )
        .child(spacer())
        .child(
            button("clear-selection", "Clear", Variant::Ghost, t)
                .on_press(|s: &mut AppState| s.clear_selection()),
        )
        .child(
            button("exit-selection", "Exit selection", Variant::Secondary, t)
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.toggle_selection_mode(tx)),
        )
}
