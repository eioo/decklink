use rune::Tx;

use crate::app::*;

use super::support::*;

#[test]
fn escape_host_closes_the_top_overlay_and_keeps_busy_work_open() {
    let mut state = TestApp::with_inspector();
    state.bulk_artwork.open = true;
    let mut runtime = Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);

    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.close_top_overlay(tx));
        assert!(!s.bulk_artwork.open);
        assert!(s.inspector.is_open());
    });

    runtime.update(|s: &mut AppState, _| {
        s.bulk_artwork.open = true;
        s.bulk_artwork.running = true;
    });
    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.close_top_overlay(tx));
        assert!(s.bulk_artwork.open);
        assert!(s.inspector.is_open());
    });

    runtime.update(|s: &mut AppState, _| {
        s.bulk_artwork.running = false;
        s.bulk_artwork.open = false;
    });
    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.close_top_overlay(tx));
        assert!(!s.inspector.is_open());
    });
}

#[test]
fn popup_and_focus_restoration_are_unchanged() {
    let mut runtime = Runtime::new(
        TestApp::artwork_picker(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.close_top_overlay(tx));
        assert!(s.artwork_ui.picker.is_none());
    });
    runtime.frame(1.0);
    assert_eq!(runtime.presented_focus_key(), Some("artwork-griddb"));
}
