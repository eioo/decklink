use crate::app::*;

use super::support::*;

#[test]
fn report_keeps_the_shelf_scrollable() {
    let mut state = sample_state();
    state.report.open = true;
    state.report.sync(state.library.as_ref().unwrap());
    let last = state.groups().last().unwrap().id.clone();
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
    runtime.update(|_, tx| tx.scroll_to_bottom_instant("library-shelf"));
    runtime.frame(1.0);
    assert!(runtime.find(&format!("game-{last}")).is_some());
}

#[test]
fn toolbar_report_toggle_opens_and_closes_the_report() {
    let state = sample_state();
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
    runtime.click("library-report");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(s.report.open));
    assert!(runtime.find("library-report-section").is_some());
    assert!(runtime.find("report-close").is_some());
    assert_eq!(runtime.presented_focus_key(), Some("report-close"));
    runtime.click("library-report");
    runtime.frame(2.0);
    runtime.update(|s: &mut AppState, _| assert!(!s.report.open));
    assert_eq!(runtime.presented_focus_key(), Some("library-report"));
}

#[test]
fn report_opens_from_the_inspector_and_returns_focus_to_the_toolbar() {
    let mut state = sample_state();
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    state.inspector.detection_open = true;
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
    assert!(runtime.find("inspector-detection-report").is_some());
    runtime.update(|_, tx| tx.scroll_to_bottom_instant("inspector-body"));
    runtime.frame(0.5);
    runtime.click("inspector-detection-report");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(s.report.open);
        assert!(!s.inspector.is_open());
    });
    assert!(runtime.find("library-report-section").is_some());
    assert!(runtime.find("report-close").is_some());

    let installation = runtime
        .state
        .library
        .as_ref()
        .unwrap()
        .installations
        .first()
        .unwrap()
        .id
        .clone();
    runtime.click(&format!("report-evidence-{installation}"));
    runtime.frame(2.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(s.report.evidence.contains(&installation));
    });

    runtime.click("report-close");
    runtime.frame(3.0);
    runtime.update(|s: &mut AppState, _| assert!(!s.report.open));
    assert_eq!(runtime.presented_focus_key(), Some("library-report"));
}

#[test]
fn report_decisions_edit_locally_and_report_missing_context() {
    let mut state = sample_state();
    state.report.open = true;
    state.report.sync(state.library.as_ref().unwrap());
    let installation = state
        .library
        .as_ref()
        .unwrap()
        .installations
        .first()
        .unwrap()
        .clone();
    let targets: Vec<String> = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .filter(|candidate| candidate.installation_id == installation.id)
        .map(|candidate| candidate.id.clone())
        .collect();
    let first = targets.first().unwrap().clone();
    let second = targets.get(1).cloned().unwrap_or_else(|| first.clone());
    state.set_report_preferred(&installation.id, &second);
    assert_eq!(
        state.report.drafts[&installation.id].preferred.as_deref(),
        Some(second.as_str())
    );
    let alternative = state.report.drafts[&installation.id]
        .alternative
        .contains(&first);
    state.toggle_report_alternative(&installation.id, &first);
    assert_eq!(
        state.report.drafts[&installation.id]
            .alternative
            .contains(&first),
        !alternative
    );
    let ignored = state.report.drafts[&installation.id]
        .ignored
        .contains(&first);
    state.toggle_report_ignored(&installation.id, &first);
    assert_eq!(
        state.report.drafts[&installation.id]
            .ignored
            .contains(&first),
        !ignored
    );
    let confirmed = state.report.drafts[&installation.id].confirmed;
    state.toggle_report_confirmed(&installation.id);
    assert_eq!(state.report.drafts[&installation.id].confirmed, !confirmed);

    let draft = state.report.drafts.get_mut(&installation.id).unwrap();
    draft.title = rune::TextEdit::new("Celeste Prime");
    draft.app_id = rune::TextEdit::new("123");
    draft.sgdb_id = rune::TextEdit::new("456");
    draft.sgdb_name = rune::TextEdit::new("Celeste SGDB");
    let edit = state.report_edit(&installation.id).unwrap();
    assert_eq!(edit.title.as_deref(), Some("Celeste Prime"));
    assert_eq!(edit.app_id, Some(123));
    assert_eq!(edit.sgdb_game_id, Some(456));
    assert_eq!(edit.sgdb_name.as_deref(), Some("Celeste SGDB"));
    assert_eq!(
        edit.preferred_target
            .as_ref()
            .map(|target| target.id.as_str()),
        Some(second.as_str())
    );
    assert_eq!(edit.confirmed, !confirmed);

    state.save_report_installation(&installation.id);
    assert!(
        state
            .report
            .error
            .as_ref()
            .is_some_and(|error| error.text.contains("app context"))
    );
    state.validate_report_installation(&installation.id);
    assert!(
        state
            .report
            .error
            .as_ref()
            .is_some_and(|error| error.text.contains("app context"))
    );

    state
        .report
        .drafts
        .get_mut(&installation.id)
        .unwrap()
        .app_id = rune::TextEdit::new("not-a-number");
    state.save_report_installation(&installation.id);
    assert!(
        state
            .report
            .error
            .as_ref()
            .is_some_and(|error| error.text.contains("numeric local App ID"))
    );
}

#[test]
fn report_form_renders_decision_controls_and_toggles_targets() {
    let mut state = sample_state();
    state.report.open = true;
    state.report.sync(state.library.as_ref().unwrap());
    let installation = state
        .library
        .as_ref()
        .unwrap()
        .installations
        .first()
        .unwrap()
        .id
        .clone();
    let target = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.installation_id == installation)
        .unwrap()
        .id
        .clone();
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
    assert!(
        runtime
            .find(&format!("report-decisions-{installation}"))
            .is_some()
    );
    assert!(
        runtime
            .find(&format!("report-title-{installation}"))
            .is_some()
    );
    assert!(
        runtime
            .find(&format!("report-save-{installation}"))
            .is_some()
    );
    assert!(
        runtime
            .find(&format!("report-validate-{installation}"))
            .is_some()
    );
    assert!(
        runtime
            .find(&format!("report-confirmed-{installation}"))
            .is_some()
    );
    let alternative = runtime
        .state
        .report
        .drafts
        .get(&installation)
        .unwrap()
        .alternative
        .contains(&target);
    runtime.click(&format!("report-alternative-{target}"));
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert_eq!(
            s.report.drafts[&installation].alternative.contains(&target),
            !alternative
        );
    });
    runtime.click(&format!("report-save-{installation}"));
    runtime.frame(2.0);
    assert!(
        runtime
            .find(&format!("report-error-{installation}"))
            .is_some()
    );
}

#[test]
fn report_tab_traversal_reaches_target_controls_in_order() {
    let state = sample_state();
    let installation = state
        .library
        .as_ref()
        .unwrap()
        .installations
        .first()
        .unwrap()
        .id
        .clone();
    let targets: Vec<String> = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .filter(|candidate| candidate.installation_id == installation)
        .map(|candidate| candidate.id.clone())
        .collect();
    let first = targets.first().unwrap().clone();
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
    runtime.click("library-report");
    runtime.frame(1.0);
    assert_eq!(runtime.presented_focus_key(), Some("report-close"));
    let tab = |runtime: &mut Runtime<AppState>| {
        runtime.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        runtime.frame(2.0);
    };
    tab(&mut runtime);
    assert_eq!(
        runtime.presented_focus_key(),
        Some(format!("report-preferred-{first}").as_str())
    );
    tab(&mut runtime);
    assert_eq!(
        runtime.presented_focus_key(),
        Some(format!("report-alternative-{first}").as_str())
    );
    tab(&mut runtime);
    assert_eq!(
        runtime.presented_focus_key(),
        Some(format!("report-ignore-{first}").as_str())
    );
    runtime.key(KeyEvent {
        key: Key::Tab,
        mods: Mods {
            shift: true,
            ..Mods::default()
        },
    });
    runtime.frame(2.0);
    assert_eq!(
        runtime.presented_focus_key(),
        Some(format!("report-alternative-{first}").as_str())
    );
}
