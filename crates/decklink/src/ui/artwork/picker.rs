use rune::{
    Align, Color, Cursor, El, ScrollSpec, SurfaceFit, col, el, icon, row, spacer, text, text_input,
};

use crate::app::AppState;
use crate::app::artwork_ui::ArtworkPicker;
use crate::artwork::model::{ArtworkAsset, ArtworkCategory, ArtworkGame};
use crate::ui::components::{Variant, button_compact, button_with_label};
use crate::ui::icons::{CHECK, CLOSE, IMAGE};
use crate::ui::theme::{COMPACT_CONTROL, CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

const WIDTH: f32 = 672.0;
const CONTENT: f32 = WIDTH - 40.0;
const GAP: f32 = 12.0;
const GALLERY_CONTENT: f32 = CONTENT - 32.0;

pub fn view(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    let picker = s.artwork_ui.picker.as_ref()?;
    let busy = picker.saving || s.artwork_ui.delete_busy;

    let mut close = el()
        .key("artwork-picker-close")
        .role("button")
        .label("Close artwork picker")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .child(icon(&CLOSE, 18.0).color(t.fg_muted));
    if busy {
        close = close.disabled(true).opacity(0.6);
    } else {
        close = close
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_artwork_picker(tx));
    }

    let header = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text(format!("Choose artwork for {}", picker.title))
                        .font(type_::TITLE)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text("SteamGridDB · Match the game, then choose one image per category.")
                        .font(type_::BODY)
                        .color(t.fg_muted)
                        .wrap(),
                ),
        )
        .child(close);

    let body = col()
        .key("artwork-picker-body")
        .w_full()
        .gap(16.0)
        .max_h((window_height - 260.0).clamp(240.0, 560.0))
        .scroll(ScrollSpec::default())
        .child(match_section(picker, t, busy));
    let body = if picker.key_ready() {
        body.child(gallery(picker, t, busy))
    } else {
        body
    };
    let body = crate::ui::scroll::scroll_area(body, "artwork-picker-body", t).w_full();

    let save_enabled = !busy && picker.game.is_some() && !picker.choices.is_empty();
    let mut save = button_with_label(
        "artwork-picker-save",
        if picker.saving {
            "Saving…"
        } else {
            "Save artwork"
        },
        Variant::Primary,
        t,
    )
    .disabled(!save_enabled)
    .opacity(if save_enabled { 1.0 } else { 0.6 });
    if save_enabled {
        save = save.on_press(|s: &mut AppState| s.save_artwork_picker());
    }
    let mut cancel = button_with_label("artwork-picker-cancel", "Cancel", Variant::Secondary, t);
    if busy {
        cancel = cancel.disabled(true).opacity(0.6);
    } else {
        cancel = cancel.on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_artwork_picker(tx));
    }

    let mut clear = button_with_label(
        "artwork-picker-clear",
        if s.artwork_ui.delete_busy {
            "Clearing…"
        } else {
            "Clear artwork"
        },
        Variant::Danger,
        t,
    );
    if busy || !picker.has_existing {
        clear = clear.disabled(true);
    } else {
        clear = clear.on_press(|s: &mut AppState| s.clear_artwork_from_picker());
    }

    let mut footer = col().w_full().gap(8.0);
    if let Some(error) = &picker.save_error {
        footer = footer.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }
    let mut actions = row().w_full().gap(8.0).flex_wrap().center_y();
    if picker.has_existing {
        actions = actions.child(clear);
    }
    actions = actions.child(spacer()).child(cancel).child(save);
    footer = footer.child(actions);

    let panel = col()
        .key("artwork-picker")
        .role("dialog")
        .label("Choose SteamGridDB artwork")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_artwork_picker(tx))
        .w(WIDTH)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(body)
        .child(footer);

    Some(
        el().key("artwork-picker-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.55))
            .center()
            .child(panel),
    )
}

fn match_section(picker: &ArtworkPicker, t: &Theme, busy: bool) -> El {
    let mut section = col().w_full().gap(8.0).child(
        text("SteamGridDB match")
            .font(type_::LABEL)
            .color(t.fg_muted),
    );

    if let Some(error) = &picker.key_error {
        section = section.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap(),
        );
        return section;
    }
    if picker.key_loading {
        section = section.child(
            text("Checking the artwork key…")
                .role("status")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
        return section;
    }
    if !picker.key_ready() {
        return section.child(
            col()
                .w_full()
                .gap(4.0)
                .padding(14.0)
                .radius(RADIUS)
                .fill(t.surface)
                .border(1.0, t.line)
                .child(
                    text("SteamGridDB key required")
                        .font(type_::COMPACT)
                        .color(t.fg),
                )
                .child(
                    text("Add your own SteamGridDB API key in Settings. Artwork is optional and shortcut import remains available without it.")
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap(),
                ),
        );
    }

    let field = text_input(&picker.query, type_::BODY)
        .align_y(Align::Center)
        .key("artwork-picker-query")
        .label("Search SteamGridDB games")
        .single_line()
        .disabled(busy)
        .h(CONTROL)
        .px(12.0)
        .radius(RADIUS)
        .fill(t.window)
        .border(1.0, t.line)
        .placeholder("Search by game title", t.fg_faint)
        .on_edit(|s: &mut AppState| {
            let picker = s
                .artwork_ui
                .picker
                .as_mut()
                .expect("artwork picker is mounted");
            picker.query_dirty = true;
            picker.auto_search = true;
            picker.search_due = None;
            picker.games_loading = false;
            picker.games_error = None;
            picker.search_generation = picker.search_generation.wrapping_add(1);
            &mut picker.query
        })
        .grow(1.0)
        .min_w(0.0);
    let query_long_enough = picker.query.text.trim().chars().count() >= 2;
    let can_search = !busy && !picker.games_loading && query_long_enough;
    let mut search = button_with_label(
        "artwork-picker-search",
        if picker.games_loading {
            "Searching…"
        } else {
            "Search"
        },
        Variant::Secondary,
        t,
    )
    .disabled(!can_search)
    .opacity(if can_search { 1.0 } else { 0.6 });
    if can_search {
        search = search.on_press(|s: &mut AppState| s.search_artwork_games());
    }
    section = section.child(row().w_full().gap(8.0).child(field).child(search));

    if picker.query_dirty
        && !picker.games_loading
        && picker.games_error.is_none()
        && query_long_enough
    {
        if picker.games.is_empty() {
            section = section.child(
                text(format!(
                    "No SteamGridDB matches for “{}”.",
                    picker.query.text.trim()
                ))
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
            );
        } else {
            let mut list = col()
                .key("artwork-picker-matches")
                .w_full()
                .max_h(184.0)
                .scroll(ScrollSpec::default())
                .radius(RADIUS)
                .border(1.0, t.line)
                .fill(t.surface);
            for game in &picker.games {
                list = list.child(game_row(picker, game, t, busy));
            }
            section = section
                .child(crate::ui::scroll::scroll_area(list, "artwork-picker-matches", t).w_full());
        }
    }
    if picker.games_loading {
        section = section.child(
            text("Searching SteamGridDB…")
                .role("status")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    }
    if let Some(error) = &picker.games_error {
        section = section.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }

    if let Some(game) = &picker.game {
        let year = release_year(game.release_date);
        let mut meta = format!("SteamGridDB game {}", game.id);
        if let Some(year) = year {
            meta = format!("{year} · {meta}");
        }
        if game.verified {
            meta.push_str(" · Verified match");
        }
        let mut clear = button_compact(
            "artwork-picker-clear-match",
            "Clear match",
            Variant::Ghost,
            t,
        );
        if busy || picker.saving {
            clear = clear.disabled(true).opacity(0.6);
        } else {
            clear = clear.on_press(|s: &mut AppState| s.clear_artwork_match());
        }
        section = section.child(
            row()
                .key("artwork-picker-match")
                .w_full()
                .gap(12.0)
                .center_y()
                .flex_wrap()
                .padding(12.0)
                .radius(RADIUS)
                .fill(t.accent.alpha(0.1))
                .border(1.0, t.accent.alpha(0.4))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(140.0)
                        .gap(2.0)
                        .child(
                            text(game.name.clone())
                                .font(type_::COMPACT)
                                .color(t.fg)
                                .max_lines(1),
                        )
                        .child(
                            text(meta)
                                .font(type_::METADATA)
                                .color(t.fg_faint)
                                .max_lines(1),
                        ),
                )
                .child(clear),
        );
    }

    section
}

fn game_row(picker: &ArtworkPicker, game: &ArtworkGame, t: &Theme, busy: bool) -> El {
    let active = picker
        .game
        .as_ref()
        .is_some_and(|current| current.id == game.id);
    let year = release_year(game.release_date);
    let mut line = row()
        .key(format!("artwork-picker-game-{}", game.id))
        .role("button")
        .label(format!("Match {} on SteamGridDB", game.name))
        .checked(active)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .w_full()
        .min_h(40.0)
        .px(12.0)
        .py(6.0)
        .gap(10.0)
        .center_y()
        .fill(if active {
            t.accent.alpha(0.1)
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(t.raised)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(game.name.clone())
                        .font(type_::COMPACT)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text(format!(
                        "{}{}",
                        year.map(|year| format!("{year} · ")).unwrap_or_default(),
                        if game.verified {
                            "Verified"
                        } else {
                            "Community match"
                        }
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_faint)
                    .max_lines(1),
                ),
        )
        .children(if active {
            vec![icon(&CHECK, 16.0).color(t.accent)]
        } else {
            Vec::new()
        });
    if busy {
        line = line.disabled(true).opacity(0.6);
    } else {
        let game = game.clone();
        line = line
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.choose_artwork_game(game.clone()));
    }
    line
}

fn gallery(picker: &ArtworkPicker, t: &Theme, busy: bool) -> El {
    let mut section = col()
        .w_full()
        .gap(10.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .padding(16.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text("Artwork")
                        .font(type_::LABEL)
                        .color(t.fg_muted)
                        .grow(1.0),
                )
                .child(
                    text(format!("{} of 5 selected", picker.choices.len()))
                        .font(type_::METADATA)
                        .color(t.fg_faint),
                ),
        );

    let mut tabs = row()
        .w_full()
        .gap(2.0)
        .padding(2.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line)
        .flex_wrap()
        .role("group")
        .label("Artwork category");
    for category in ArtworkCategory::ALL {
        let active = picker.category == category;
        let chosen = picker.choices.contains_key(&category);
        let mut tab = el()
            .key(format!("artwork-category-{}", category_key(category)))
            .role("segment")
            .label(format!("{} artwork", category.label()))
            .checked(active)
            .focusable(true)
            .press_on_return()
            .focus_ring(2.0, -2.0, t.focus)
            .h(COMPACT_CONTROL)
            .px(12.0)
            .gap(6.0)
            .center_y()
            .radius(4.0)
            .fill(if active { t.raised } else { Color::TRANSPARENT })
            .hover_fill(if active { t.raised } else { t.hover() })
            .child(
                text(category.label())
                    .font(type_::COMPACT)
                    .color(if active { t.accent } else { t.fg_muted }),
            )
            .children(if chosen {
                vec![el().size(6.0, 6.0).radius(3.0).fill(t.accent)]
            } else {
                Vec::new()
            });
        if busy {
            tab = tab.disabled(true).opacity(0.6);
        } else {
            tab = tab
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| s.set_artwork_category(category));
        }
        tabs = tabs.child(tab);
    }
    section = section.child(tabs);

    if let Some(error) = picker.category_errors.get(&picker.category) {
        let mut retry = button_compact(
            "artwork-picker-category-retry",
            "Retry",
            Variant::Secondary,
            t,
        );
        if busy {
            retry = retry.disabled(true).opacity(0.6);
        } else {
            retry = retry.on_press(|s: &mut AppState| s.retry_artwork_category());
        }
        return section
            .child(
                text(error.clone())
                    .role("alert")
                    .font(type_::METADATA)
                    .color(t.danger)
                    .wrap_anywhere(),
            )
            .child(retry);
    }

    if picker.category_loading == Some(picker.category) {
        return section.child(
            text(format!(
                "Loading {} artwork…",
                picker.category.label().to_lowercase()
            ))
            .role("status")
            .font(type_::METADATA)
            .color(t.fg_faint),
        );
    }

    let Some(assets) = picker.assets.get(&picker.category) else {
        return section;
    };
    if assets.is_empty() {
        return section.child(
            text(format!(
                "No {} artwork found for this match. Choose another category or match.",
                picker.category.label().to_lowercase()
            ))
            .font(type_::METADATA)
            .color(t.fg_faint)
            .wrap(),
        );
    }

    let cols = gallery_columns(picker.category);
    let cell_width = (GALLERY_CONTENT - GAP * (cols as f32 - 1.0)) / cols as f32;
    let mut grid = col().w_full().gap(GAP);
    for row_assets in assets.iter().take(24).collect::<Vec<_>>().chunks(cols) {
        let mut grid_row = row().w_full().gap(GAP).items_start();
        for asset in row_assets {
            let selected = picker
                .choices
                .get(&picker.category)
                .is_some_and(|choice| choice.id == asset.id);
            grid_row = grid_row.child(asset_cell(
                picker,
                picker.category,
                asset,
                cell_width,
                selected,
                t,
                busy,
            ));
        }
        grid = grid.child(grid_row);
    }
    section.child(grid)
}

fn asset_cell(
    picker: &ArtworkPicker,
    category: ArtworkCategory,
    asset: &ArtworkAsset,
    width: f32,
    selected: bool,
    t: &Theme,
    busy: bool,
) -> El {
    let height = match category {
        ArtworkCategory::Portrait => width * 3.0 / 2.0,
        ArtworkCategory::Landscape => width * 43.0 / 92.0,
        ArtworkCategory::Hero => width * 620.0 / 1920.0,
        ArtworkCategory::Logo => width * 3.0 / 10.0,
        ArtworkCategory::Icon => width,
    };
    let mut frame = el()
        .key(format!("artwork-asset-{}", asset.id))
        .role("button")
        .label(format!(
            "{} {} artwork, {} by {}",
            if selected { "Remove" } else { "Choose" },
            category.label(),
            asset.width,
            asset.height
        ))
        .checked(selected)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .w(width)
        .h(height)
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .fill(t.sunken)
        .border(
            if selected { 2.0 } else { 1.0 },
            if selected { t.accent } else { t.line },
        )
        .hover_border(t.line_hover)
        .center();
    if let Some(image) = picker.images.get(&asset.thumb_url) {
        frame = frame.child(el().w_full().h_full().pixels_fit(
            image.pixels(),
            if category == ArtworkCategory::Logo {
                SurfaceFit::Fit
            } else {
                SurfaceFit::Fill
            },
        ));
    } else {
        let mut missing = col()
            .gap(4.0)
            .center()
            .child(icon(&IMAGE, 18.0).color(t.fg_faint));
        if picker.images_loading {
            missing = missing.child(text("Loading…").font(type_::METADATA).color(t.fg_muted));
        }
        frame = frame.child(missing);
    }
    if selected {
        frame = frame.child(
            el().pin(None, Some(6.0), Some(6.0), None)
                .size(24.0, 24.0)
                .radius(4.0)
                .fill(t.accent)
                .center()
                .child(icon(&CHECK, 16.0).color(t.accent_ink)),
        );
    }
    if busy {
        frame = frame.disabled(true).opacity(0.6);
    } else {
        let asset = asset.clone();
        frame = frame
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| {
                s.toggle_artwork_choice(category, asset.clone());
            });
    }

    let mut meta = format!("{}×{}", asset.width, asset.height);
    if !asset.style.trim().is_empty() {
        meta.push_str(" · ");
        meta.push_str(&asset.style);
    }
    if let Some(author) = &asset.author {
        meta.push_str(" · ");
        meta.push_str(author);
    }
    col().w(width).min_w(0.0).gap(4.0).child(frame).child(
        row().w_full().gap(4.0).center_y().child(
            text(meta)
                .font(type_::METADATA)
                .color(t.fg_faint)
                .max_lines(1)
                .grow(1.0)
                .min_w(0.0),
        ),
    )
}

fn gallery_columns(category: ArtworkCategory) -> usize {
    let minimum = match category {
        ArtworkCategory::Portrait => 104.0,
        ArtworkCategory::Landscape => 190.0,
        ArtworkCategory::Hero => 220.0,
        ArtworkCategory::Logo => 180.0,
        ArtworkCategory::Icon => 84.0,
    };
    (((GALLERY_CONTENT + GAP) / (minimum + GAP)).floor() as usize).max(1)
}

fn category_key(category: ArtworkCategory) -> &'static str {
    match category {
        ArtworkCategory::Portrait => "portrait",
        ArtworkCategory::Landscape => "landscape",
        ArtworkCategory::Hero => "hero",
        ArtworkCategory::Logo => "logo",
        ArtworkCategory::Icon => "icon",
    }
}

fn release_year(value: Option<i64>) -> Option<i32> {
    let value = value?;
    if value == 0 {
        return None;
    }
    let milliseconds = if value > 10_000_000_000 {
        value
    } else {
        value.saturating_mul(1000)
    };
    let days = milliseconds.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = (year + i64::from(month <= 2)) as i32;
    (1900..=2200).contains(&year).then_some(year)
}
