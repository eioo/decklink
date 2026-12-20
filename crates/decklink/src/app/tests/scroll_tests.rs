use crate::app::*;

use super::support::*;

fn element_rect(runtime: &Runtime<AppState>, key: &str) -> Option<[f32; 4]> {
    runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .map(|element| element.rect)
}

#[test]
fn library_shelf_shows_a_scroll_thumb_that_follows_the_scroll() {
    let mut runtime = Runtime::new(
        sample_state(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);

    let shelf = element_rect(&runtime, "library-shelf").expect("library shelf");
    let thumb = element_rect(&runtime, "library-shelf-scroll-thumb").expect("shelf scroll thumb");
    assert!(thumb[3] > 0.0, "the thumb hides while the shelf overflows");
    assert!(thumb[3] < shelf[3], "the thumb is shorter than the shelf");
    let right = shelf[0] + shelf[2];
    assert!(
        thumb[0] >= right - 2.0 && thumb[0] + thumb[2] <= right + 14.0,
        "the thumb sits in the shelf's gutter: shelf {shelf:?}, thumb {thumb:?}"
    );

    runtime.update(|_, tx| tx.scroll_to_bottom_instant("library-shelf"));
    runtime.frame(1.0);

    let scrolled = element_rect(&runtime, "library-shelf-scroll-thumb").expect("scroll thumb");
    assert!(
        scrolled[1] > thumb[1],
        "the thumb follows the shelf down: before {thumb:?}, after {scrolled:?}"
    );
    assert!(
        scrolled[1] + scrolled[3] <= shelf[1] + shelf[3],
        "the thumb stays inside the shelf: shelf {shelf:?}, thumb {scrolled:?}"
    );
}

#[test]
fn library_grid_cards_stay_clear_of_the_scrollbar() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut runtime = Runtime::new(
            sample_state(),
            view,
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);

        let content =
            element_rect(&runtime, "library-shelf-scroll-content").expect("shelf scroll content");
        let thumb =
            element_rect(&runtime, "library-shelf-scroll-thumb").expect("shelf scroll thumb");
        let content_right = content[0] + content[2];
        let mut cards = 0;
        for card in runtime.elements() {
            if card.role != "button" || !card.path.contains("/library-grid/") {
                continue;
            }
            cards += 1;
            let right = card.rect[0] + card.rect[2];
            assert!(
                right <= content_right + 0.01,
                "card {right} stays inside the scroll viewport {content_right} at {width}x{height}"
            );
            assert!(
                right <= thumb[0] + 0.01,
                "card {right} stays clear of the scrollbar {} at {width}x{height}",
                thumb[0]
            );
        }
        assert!(cards > 0, "library grid rendered cards at {width}x{height}");
    }
}

#[test]
fn dragging_the_shelf_scroll_thumb_scrolls_the_shelf() {
    let mut runtime = Runtime::new(
        sample_state(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);

    let thumb = element_rect(&runtime, "library-shelf-scroll-thumb").expect("shelf scroll thumb");
    let x = thumb[0] + thumb[2] / 2.0;
    let y = thumb[1] + thumb[3] / 2.0;
    runtime.pointer_down(x, y);
    runtime.frame(0.1);
    runtime.pointer_move(x, y + 40.0);
    runtime.frame(0.2);
    runtime.pointer_up(x, y + 40.0);
    runtime.frame(0.3);

    let dragged = element_rect(&runtime, "library-shelf-scroll-thumb").expect("scroll thumb");
    assert!(
        dragged[1] > thumb[1],
        "dragging the thumb scrolls the shelf down: before {thumb:?}, after {dragged:?}"
    );
}

#[test]
fn settings_screen_shows_a_scroll_thumb() {
    let mut runtime = Runtime::new(
        TestApp::settings(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);

    let screen = element_rect(&runtime, "settings-screen").expect("settings screen");
    let thumb =
        element_rect(&runtime, "settings-screen-scroll-thumb").expect("settings scroll thumb");
    assert!(thumb[3] > 0.0, "the thumb hides while Settings overflows");
    assert!(thumb[3] < screen[3]);
    let right = screen[0] + screen[2];
    assert!(
        thumb[0] >= right - 2.0 && thumb[0] + thumb[2] <= right + 14.0,
        "the thumb sits in the screen's gutter: screen {screen:?}, thumb {thumb:?}"
    );
}

#[test]
fn saved_artwork_dialog_has_no_scrollbar_and_fits_at_both_sizes() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        for (loading, error) in [
            (false, None),
            (true, None),
            (
                false,
                Some("DeckLink cannot load artwork images without its app context."),
            ),
        ] {
            let mut state = inspector_artwork_state();
            state.open_saved_artwork();
            state.artwork_ui.images_loading = loading;
            state.artwork_ui.images_error = error.map(str::to_owned);
            let mut runtime = Runtime::new(
                state,
                view,
                (width, height),
                Env {
                    system_dark: true,
                    scale: 1.0,
                },
            );
            runtime.frame(0.0);

            assert!(runtime.find("saved-artwork-body-scroll-thumb").is_none());
            assert!(runtime.find("saved-artwork-body-scroll-area").is_none());
            let dialog =
                element_rect(&runtime, "saved-artwork-dialog").expect("saved artwork dialog");
            assert!(
                dialog[1] >= 0.0 && dialog[1] + dialog[3] <= height + 0.01,
                "dialog {dialog:?} fits inside {width}x{height} (loading: {loading})"
            );
            let body = element_rect(&runtime, "saved-artwork-body").expect("saved artwork body");
            let body_right = body[0] + body[2];
            for category in ["hero", "portrait", "wide", "logo", "icon"] {
                let preview = element_rect(&runtime, &format!("saved-artwork-{category}"))
                    .unwrap_or_else(|| panic!("missing saved artwork preview {category}"));
                let right = preview[0] + preview[2];
                assert!(
                    right <= body_right + 0.1,
                    "{category} preview {right} stays inside the body {body_right} at {width}x{height}"
                );
            }
        }
    }
}

#[test]
fn a_fitting_dialog_hides_its_scroll_thumb() {
    let mut runtime = Runtime::new(
        TestApp::import(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);

    let thumb = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("import-body-scroll-thumb"))
        .expect("import scroll thumb");
    assert_eq!(thumb.rect[3], 0.0);
}
