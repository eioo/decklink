use rune::Tx;

use crate::app::*;

use super::support::*;

#[test]
fn inspector_shows_existing_shortcuts_and_manual_removal() {
    let mut state = sample_state();
    let hollow = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Velvet Comet")
        .unwrap()
        .id
        .clone();
    state.open_inspector(&hollow);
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
    assert!(runtime.find("inspector-existing-shortcut").is_some());
    assert!(runtime.find("inspector-remove-manual-section").is_none());

    let chants = runtime
        .state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Cinder Atlas")
        .unwrap()
        .id
        .clone();
    runtime.update(|s: &mut AppState, _| s.open_inspector(&chants));
    runtime.frame(1.0);
    assert!(runtime.find("inspector-remove-manual-section").is_some());
    runtime.click("inspector-remove-manual-section");
    runtime.frame(2.0);
    assert!(runtime.find("inspector-remove-manual").is_some());
    runtime.update(|s: &mut AppState, _| s.request_remove_manual_selection());
    runtime.frame(3.0);
    runtime.update(|s: &mut AppState, _| assert!(s.inspector.confirm_remove_manual));
    runtime.update(|s: &mut AppState, _| s.request_remove_manual_selection());
    runtime.frame(4.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(
            s.inspector
                .error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
    });
}

#[test]
fn inspector_primary_action_reports_missing_context() {
    let mut state = sample_state();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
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
    assert!(runtime.find("inspector-primary").is_some());
    runtime.click("inspector-primary");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(
            s.inspector
                .error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
    });
}

#[test]
fn list_and_inspector_show_the_executable_kind_instead_of_repeating_the_title() {
    let mut state = sample_state();
    state.view.view = crate::app::library_view::LibraryView::List;
    let group = state.groups()[0].clone();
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
    let kind = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(&format!("game-row-kind-{}", group.id)))
        .and_then(|element| element.text);
    assert_eq!(kind.as_deref(), Some("Windows executable"));

    runtime.update(|s: &mut AppState, _| s.open_inspector(&group.target.id));
    runtime.frame(1.0);
    let kind = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("inspector-kind"))
        .and_then(|element| element.text);
    assert_eq!(kind.as_deref(), Some("Windows executable"));
}

#[test]
fn a_renamed_new_game_can_be_saved_and_imported_in_one_action() {
    let mut state = sample_state();
    let aster = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| {
            candidate.title == "Aster"
                && candidate.recommended
                && candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .unwrap()
        .id
        .clone();
    state.open_inspector(&aster);
    state.inspector.draft.title = TextEdit::new("Aster Prime");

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
    let primary = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("inspector-primary"))
        .expect("primary action");
    assert_eq!(primary.label.as_deref(), Some("Save and import to Steam"));
    assert!(!primary.disabled);
}

#[test]
fn inspector_footer_stacks_copy_above_its_actions() {
    let mut state = sample_state();
    let aster = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&aster);
    state.inspector.draft.title = TextEdit::new("Aster Prime");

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
    let copy = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("inspector-footer-copy"))
        .expect("footer copy");
    assert_eq!(
        copy.text.as_deref(),
        Some("Changes are saved in DeckLink, not Steam.")
    );
    let line = copy.text_style.as_ref().expect("text style").line_height;
    assert!(
        copy.text_size.expect("text size")[1] <= line * 1.5,
        "footer copy must not wrap into a narrow column"
    );
    let save = runtime.find("inspector-save").expect("save action");
    assert!(
        save.1 >= copy.rect[1] + copy.rect[3],
        "actions must sit below the footer copy"
    );
}

#[test]
fn inspector_opens_on_a_group_target_and_renders_details() {
    let mut state = TestApp::library();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster")
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    assert!(state.inspected_group().is_some());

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
    assert!(runtime.find("inspector").is_some());
    assert!(runtime.find("inspector-body").is_some());
    assert!(runtime.find("inspector-footer").is_none());
}

#[test]
fn compatibility_menu_opens_and_picks_a_tool_in_window() {
    if rune::popup_menu_supported() {
        return;
    }
    let mut state = TestApp::library();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    state.inspector.tools.replace(sample_compatibility_tools());
    state.inspector.launch_open = true;

    let mut runtime = Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.set_on_popup_menu(Some(|s: &mut AppState, request, _| {
        s.menu.request = Some(request);
    }));
    runtime.frame(0.0);
    runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 2000.0));
    runtime.frame(1.0);
    runtime.click("inspector-compatibility-select");
    runtime.frame(2.0);
    assert!(runtime.find("popup-menu").is_some());
    assert!(runtime.find("popup-menu-item-proton_9").is_some());

    runtime.click("popup-menu-item-proton_9");
    runtime.frame(3.0);
    runtime.update(|s: &mut AppState, _| {
        assert_eq!(s.inspector.draft.compatibility_tool, "proton_9");
    });
    runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 2000.0));
    runtime.frame(3.5);

    runtime.click("inspector-compatibility-select");
    runtime.frame(4.0);
    runtime.click(&format!(
        "popup-menu-item-{}",
        crate::app::inspector::STEAM_DEFAULT_TOOL
    ));
    runtime.frame(5.0);
    runtime.update(|s: &mut AppState, _| {
        assert_eq!(s.inspector.draft.compatibility_tool, "");
    });
}

#[test]
fn inspector_exposes_launch_target_settings_and_discard_prompt() {
    let mut state = TestApp::library();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    state.inspector.tools.replace(sample_compatibility_tools());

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
    assert!(runtime.find("inspector-scrim").is_some());
    assert!(runtime.find("inspector-target-select").is_some());
    assert!(runtime.find("inspector-launch-settings").is_some());
    assert!(runtime.find("inspector-detection").is_some());
    assert!(runtime.find("inspector-executable").is_none());

    runtime.click("inspector-launch-settings");
    runtime.frame(1.0);
    assert!(runtime.find("inspector-executable").is_some());
    assert!(runtime.find("inspector-working-directory").is_some());
    assert!(runtime.find("inspector-launch-options").is_some());
    assert!(runtime.find("inspector-compatibility-select").is_some());

    runtime.update(|s: &mut AppState, _| {
        s.inspector.draft.launch_options = TextEdit::new("-windowed");
    });
    runtime.frame(2.0);
    assert!(runtime.find("inspector-footer").is_some());
    runtime.click("inspector-close");
    runtime.frame(3.0);
    assert!(runtime.find("inspector-keep-editing").is_some());
    assert!(runtime.find("inspector-discard-close").is_some());
    runtime.click("inspector-keep-editing");
    runtime.frame(4.0);
    assert!(runtime.find("inspector-footer").is_some());
    runtime.click("inspector-close");
    runtime.frame(5.0);
    runtime.click("inspector-discard-close");
    runtime.frame(6.0);
    assert!(runtime.find("inspector").is_none());
    assert!(runtime.find("inspector-scrim").is_none());
}

#[test]
fn inspector_scrim_closes_a_clean_drawer() {
    let mut state = TestApp::library();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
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
    assert!(runtime.find("inspector-scrim").is_some());
    runtime.click("inspector-scrim");
    runtime.frame(1.0);
    assert!(runtime.find("inspector").is_none());
    assert!(runtime.find("inspector-scrim").is_none());
}

#[test]
fn inspector_title_edits_are_dirty_until_cancelled() {
    let mut state = TestApp::library();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Aster")
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    assert!(!state.inspector_dirty());
    state.inspector.draft.title = TextEdit::new("Aster Prime");
    assert!(state.inspector_dirty());
    state.cancel_inspector_edit();
    assert!(!state.inspector_dirty());
}

#[test]
fn escape_closes_the_popup_menu_before_the_inspector() {
    if rune::popup_menu_supported() {
        return;
    }
    let mut state = TestApp::with_inspector();
    state.inspector.tools.replace(sample_compatibility_tools());
    state.inspector.launch_open = true;
    let mut runtime = Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.set_on_popup_menu(Some(|s: &mut AppState, request, _| {
        s.menu.request = Some(request);
    }));
    runtime.frame(0.0);
    runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 900.0));
    runtime.frame(1.0);
    runtime.click("inspector-compatibility-select");
    runtime.frame(2.0);
    assert!(runtime.find("popup-menu").is_some());

    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.handle_escape(tx));
        assert!(s.inspector.is_open());
        assert!(s.menu.request.is_none());
    });
    runtime.frame(3.0);
    assert!(runtime.find("popup-menu").is_none());
    assert!(runtime.find("inspector").is_some());

    runtime.update(|s: &mut AppState, tx: &mut Tx| {
        assert!(s.handle_escape(tx));
        assert!(!s.inspector.is_open());
    });
    runtime.frame(4.0);
    assert!(runtime.find("inspector").is_none());
}

#[test]
fn inspector_shows_needs_sync_only_for_changed_shortcut() {
    let mut state = sample_state();
    let hollow = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Velvet Comet")
        .unwrap()
        .id
        .clone();
    let copper_armada = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Copper Armada")
        .unwrap()
        .id
        .clone();
    for matched in &mut state.library.as_mut().unwrap().shortcut_matches {
        matched.needs_sync = false;
    }
    state.open_inspector(&hollow);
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
    let inspector_texts = |runtime: &Runtime<AppState>| -> Vec<String> {
        let elements = runtime.elements();
        let panel = elements
            .iter()
            .find(|element| element.key.as_deref() == Some("inspector"))
            .expect("inspector panel")
            .rect;
        elements
            .into_iter()
            .filter(|element| {
                let rect = element.rect;
                rect[0] >= panel[0]
                    && rect[1] >= panel[1]
                    && rect[0] + rect[2] <= panel[0] + panel[2]
                    && rect[1] + rect[3] <= panel[1] + panel[3]
            })
            .filter_map(|element| element.text)
            .collect()
    };
    let synced = inspector_texts(&runtime);
    assert!(synced.iter().any(|text| text == "In Steam"));
    assert!(!synced.iter().any(|text| text == "Needs sync"));

    runtime.update(|s: &mut AppState, _| {
        if let Some(library) = s.library.as_mut() {
            for matched in &mut library.shortcut_matches {
                if matched.candidate_id.contains("/copper-armada/") {
                    matched.needs_sync = true;
                }
            }
        }
        s.open_inspector(&copper_armada);
    });
    runtime.frame(1.0);
    let changed = inspector_texts(&runtime);
    assert!(changed.iter().any(|text| text == "In Steam"));
    assert!(changed.iter().any(|text| text == "Needs sync"));
}

#[test]
fn inspector_identity_draft_is_dirty_until_cancelled() {
    let mut state = TestApp::with_inspector();
    assert!(!state.inspector_dirty());
    assert!(!state.inspector_identity_dirty());
    state.inspector.draft.app_id = TextEdit::new("2900000101");
    state.inspector.draft.sgdb_id = TextEdit::new("12345");
    state.inspector.draft.sgdb_name = TextEdit::new("Aster");
    assert!(state.inspector_dirty());
    assert!(state.inspector_identity_dirty());

    state.cancel_inspector_edit();
    assert!(!state.inspector_dirty());
    assert!(!state.inspector_identity_dirty());
    assert_eq!(state.inspector.draft.app_id.text, "");
    assert_eq!(state.inspector.draft.sgdb_id.text, "");
    assert_eq!(state.inspector.draft.sgdb_name.text, "");
}

#[test]
fn inspector_identity_controls_render_in_advanced_detection() {
    let mut state = TestApp::with_inspector();
    state.inspector.detection_open = true;
    state.inspector.draft.app_id = TextEdit::new("2900000101");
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
    runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 600.0));
    runtime.frame(1.0);
    assert!(runtime.find("inspector-identity").is_some());
    assert!(runtime.find("inspector-app-id").is_some());
    assert!(runtime.find("inspector-sgdb-id").is_some());
    assert!(runtime.find("inspector-sgdb-name").is_some());
    assert!(runtime.find("inspector-validate-pics").is_some());

    runtime.click("inspector-validate-pics");
    runtime.frame(2.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(
            s.inspector
                .identity_error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
    });
    assert!(runtime.find("inspector-identity-error").is_some());
}

#[test]
fn inspector_identity_validation_and_save_report_errors() {
    let mut state = TestApp::with_inspector();
    state.validate_inspector_identity();
    assert_eq!(
        state.inspector.identity_error.as_deref(),
        Some("Enter a local App ID before PICS validation.")
    );

    state.inspector.identity_error = None;
    state.inspector.draft.app_id = TextEdit::new("not-a-number");
    state.save_inspector();
    assert!(
        state
            .inspector
            .error
            .as_deref()
            .is_some_and(|error| error.contains("numeric local App ID"))
    );
    assert!(!state.inspector.saving);

    state.inspector.error = None;
    state.inspector.draft.app_id = TextEdit::new("2900000101");
    state.inspector.draft.sgdb_id = TextEdit::new("0");
    state.save_inspector();
    assert!(
        state
            .inspector
            .error
            .as_deref()
            .is_some_and(|error| error.contains("numeric SteamGridDB game ID"))
    );

    state.inspector.error = None;
    state.inspector.draft.sgdb_id = TextEdit::new("12345");
    state.save_inspector();
    assert!(
        state
            .inspector
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );

    state.inspector.error = None;
    state.inspector.draft.app_id = TextEdit::new("2900000101");
    state.validate_inspector_identity();
    assert!(
        state
            .inspector
            .identity_error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn inspector_identity_fields_fit_at_both_target_sizes() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut state = TestApp::with_inspector();
        state.inspector.detection_open = true;
        state.inspector.draft.app_id = TextEdit::new("2900000101");
        state.inspector.draft.sgdb_id = TextEdit::new("12345");
        state.inspector.draft.sgdb_name = TextEdit::new("Aster");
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
        runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 2000.0));
        runtime.frame(1.0);
        let elements = runtime.elements();
        let panel = elements
            .iter()
            .find(|element| element.key.as_deref() == Some("inspector"))
            .expect("inspector panel")
            .rect;
        let right = panel[0] + panel[2];
        for key in [
            "inspector-app-id",
            "inspector-sgdb-id",
            "inspector-sgdb-name",
            "inspector-validate-pics",
        ] {
            let rect = elements
                .iter()
                .find(|element| element.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key} at {width}x{height}"))
                .rect;
            assert!(
                rect[0] >= panel[0] && rect[0] + rect[2] <= right + 0.01,
                "{key} stays inside the inspector at {width}x{height}: {rect:?} vs {panel:?}"
            );
        }
    }
}

#[test]
fn inspector_disclosures_use_compact_spacing_with_expanded_padding() {
    let mut runtime = Runtime::new(
        TestApp::inspector_artwork(),
        view,
        (1280.0, 1400.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    let elements = runtime.elements();
    let rect = |key: &str| {
        elements
            .iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"))
            .rect
    };
    let artwork = rect("inspector-artwork-section");
    let content = rect("inspector-artwork-content");
    let note = rect("inspector-artwork-note");
    let launch_target = rect("inspector-launch-target");
    let launch = rect("inspector-launch-settings");
    let detection = rect("inspector-detection");

    let artwork_bottom = artwork[1] + artwork[3];
    let content_bottom = content[1] + content[3];
    let note_bottom = note[1] + note[3];
    let launch_target_bottom = launch_target[1] + launch_target[3];
    assert!(
        (content_bottom - note_bottom - 20.0).abs() < 0.01,
        "expanded content keeps 20px bottom padding: content {content:?}, note {note:?}"
    );
    assert!(
        (artwork_bottom - content_bottom).abs() < 0.01,
        "content fills its disclosure section: section {artwork:?}, content {content:?}"
    );
    assert!(
        (launch_target[1] - artwork_bottom - 4.0).abs() < 0.01,
        "artwork and launch target keep a 4px gap: {artwork:?}, {launch_target:?}"
    );
    assert!(
        (launch[1] - launch_target_bottom - 4.0).abs() < 0.01,
        "launch target and launch settings keep a 4px gap: {launch_target:?}, {launch:?}"
    );
    assert!(
        (detection[1] - launch[1] - launch[3] - 4.0).abs() < 0.01,
        "collapsed disclosures keep a 4px gap: {launch:?}, {detection:?}"
    );
}

#[test]
fn inspector_scroll_bottom_keeps_space_after_the_last_disclosure() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut runtime = Runtime::new(
            TestApp::inspector_artwork(),
            view,
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        for el in runtime.elements() {
            if el.key.as_deref().is_some_and(|k| {
                k == "inspector-detection-section"
                    || k == "inspector-body"
                    || k == "inspector-bottom-space"
            }) {
                eprintln!("BEFORE {} {:?}", el.key.unwrap(), el.rect);
            }
        }
        runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 2000.0));
        runtime.frame(1.0);
        for el in runtime.elements() {
            if el.key.as_deref().is_some_and(|k| {
                k == "inspector-detection-section"
                    || k == "inspector-body"
                    || k == "inspector-bottom-space"
            }) {
                eprintln!("AFTER {} {:?}", el.key.unwrap(), el.rect);
            }
        }
        let elements = runtime.elements();
        let rect = |key: &str| {
            elements
                .iter()
                .find(|element| element.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key}"))
                .rect
        };
        let body = rect("inspector-body");
        let detection = rect("inspector-detection-section");
        let bottom_gap = body[1] + body[3] - (detection[1] + detection[3]);
        assert!(
            (bottom_gap - 16.0).abs() < 0.01,
            "last disclosure keeps 16px space at the scroll bottom at {width}x{height}: body {body:?}, detection {detection:?}"
        );
    }
}
