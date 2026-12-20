use crate::app::*;

use super::support::*;

#[test]
fn import_review_fits_both_target_sizes_and_reports_missing_context() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut runtime = Runtime::new(
            import_state(),
            view,
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("import-dialog").is_some());
        assert!(runtime.find("import-status").is_some());
        assert!(runtime.find("import-review-row").is_some());
        assert!(runtime.find("import-run").is_some());
        assert!(runtime.find("import-cancel").is_some());

        runtime.click("import-run");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(
                s.import
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("app context"))
            );
        });
    }
}
