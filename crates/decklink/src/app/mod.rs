use std::sync::Arc;

use rune::{Cx, El, Latest, TextEdit, col, row};

use crate::services::context::{AppContext, AppPaths};
use crate::services::discovery::library::LibrarySnapshot;
use crate::services::discovery::scan::{ScanJobState, ScanJobView};
use crate::steam::live::models::SteamLiveStatus;
use crate::storage::scan_roots::ScanRoot;
use crate::ui;
use crate::ui::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Library,
    Settings,
}

pub struct AppState {
    pub screen: Screen,
    pub context: Option<Arc<AppContext>>,
    pub startup_error: Option<String>,

    pub library: Option<LibrarySnapshot>,
    pub library_loading: bool,
    pub library_error: Option<String>,
    library_load: Latest<Result<LibrarySnapshot, String>>,

    pub roots: Option<Vec<ScanRoot>>,
    pub roots_error: Option<String>,
    roots_load: Latest<Result<Vec<ScanRoot>, String>>,

    pub steam: Option<SteamLiveStatus>,
    pub steam_error: Option<String>,
    steam_load: Latest<Result<SteamLiveStatus, String>>,

    pub query: TextEdit,
    pub scan: Option<ScanJobView>,
    pub scan_notice: Option<String>,
    last_scan_poll: f64,
    scan_started: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let (context, startup_error) = match AppPaths::discover().and_then(AppContext::new) {
            Ok(context) => (Some(Arc::new(context)), None),
            Err(error) => (None, Some(error)),
        };
        Self {
            screen: Screen::Library,
            context,
            startup_error,
            library: None,
            library_loading: true,
            library_error: None,
            library_load: Latest::default(),
            roots: None,
            roots_error: None,
            roots_load: Latest::default(),
            steam: None,
            steam_error: None,
            steam_load: Latest::default(),
            query: TextEdit::default(),
            scan: None,
            scan_notice: None,
            last_scan_poll: 0.0,
            scan_started: false,
        }
    }
}

impl AppState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.library_load.set_waker(waker.clone());
        self.roots_load.set_waker(waker.clone());
        self.steam_load.set_waker(waker);
    }

    pub fn begin_startup(&mut self) {
        let Some(ctx) = self.context.clone() else {
            self.library_loading = false;
            return;
        };
        self.library_loading = true;
        self.library_load.request(ctx.clone(), |ctx| ctx.library());
        self.roots_load.request(ctx.clone(), |ctx| ctx.scan_roots());
        self.steam_load.request(ctx, |ctx| ctx.steam_live_status());
    }

    pub fn poll(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let mut changed = false;

        if let Some(result) = self.library_load.take() {
            self.library_loading = false;
            match result {
                Ok(library) => {
                    self.library = Some(library);
                    self.library_error = None;
                }
                Err(error) => self.library_error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.roots_load.take() {
            match result {
                Ok(roots) => {
                    self.roots = Some(roots);
                    self.roots_error = None;
                }
                Err(error) => self.roots_error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.steam_load.take() {
            match result {
                Ok(status) => {
                    self.steam = Some(status);
                    self.steam_error = None;
                }
                Err(error) => self.steam_error = Some(error),
            }
            changed = true;
        }

        self.maybe_start_scan();
        if self.scan.is_some() && now - self.last_scan_poll >= 0.5 {
            self.last_scan_poll = now;
            changed |= self.poll_scan();
        }

        if changed {
            tx.instant();
        }
        changed
    }

    fn maybe_start_scan(&mut self) {
        if self.scan_started || self.scan.is_some() {
            return;
        }
        let Some(ctx) = self.context.clone() else {
            return;
        };
        let Some(roots) = self.roots.as_ref() else {
            return;
        };
        if roots.is_empty() {
            return;
        }
        self.scan_started = true;
        match ctx.start_scan() {
            Ok(job) => {
                self.scan_notice = Some("Scanning approved folders".to_owned());
                self.scan = Some(job);
            }
            Err(error) => self.scan_notice = Some(error),
        }
    }

    fn poll_scan(&mut self) -> bool {
        let Some(ctx) = self.context.clone() else {
            return false;
        };
        let Some(job_id) = self.scan.as_ref().map(|job| job.job_id.clone()) else {
            return false;
        };
        let Ok(job) = ctx.scan_status(job_id) else {
            return false;
        };
        let done = job.state != ScanJobState::Running;
        self.scan = Some(job);
        if done {
            self.scan = None;
            self.scan_notice = None;
            self.library_load.request(ctx, |ctx| ctx.library());
            self.library_loading = true;
        }
        true
    }

    pub fn refresh_library(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        self.library_loading = true;
        self.library_load.request(ctx, |ctx| ctx.library());
    }

    pub fn rescan(&mut self) {
        if self.scan.is_some() {
            return;
        }
        self.scan_started = false;
        self.scan_notice = None;
        self.maybe_start_scan();
    }

    pub fn cancel_scan(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        let Some(job_id) = self.scan.as_ref().map(|job| job.job_id.clone()) else {
            return;
        };
        let _ = ctx.cancel_scan(job_id);
        self.scan_notice = Some("Cancelling scan".to_owned());
    }

    pub fn search_text(&self) -> String {
        self.query.text.clone()
    }

    pub fn filtered_candidates(&self) -> Vec<&crate::discovery::candidate::ScanCandidate> {
        let Some(library) = &self.library else {
            return Vec::new();
        };
        let needle = self.query.text.trim().to_lowercase();
        library
            .candidates
            .iter()
            .filter(|candidate| {
                needle.is_empty()
                    || candidate.title.to_lowercase().contains(&needle)
                    || candidate.executable.to_lowercase().contains(&needle)
            })
            .collect()
    }
}

pub fn sample_roots() -> Vec<ScanRoot> {
    ["/home/player/Games", "/home/player/Library"]
        .into_iter()
        .map(|path| ScanRoot {
            id: path.to_owned(),
            path: path.to_owned(),
        })
        .collect()
}

pub fn sample_library() -> LibrarySnapshot {
    use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Confidence, Engine, ExecutableRole};
    use crate::services::discovery::library::{LibrarySnapshot, LibraryTarget};

    const TITLES: [(&str, CandidateStatus, Engine); 12] = [
        ("Hollow Knight", CandidateStatus::InSteam, Engine::Unity),
        ("Celeste", CandidateStatus::Discovered, Engine::Native),
        ("Hades", CandidateStatus::InSteam, Engine::Unity),
        ("Outer Wilds", CandidateStatus::Discovered, Engine::Unreal),
        ("Signalis", CandidateStatus::Conflict, Engine::Unity),
        ("Tunic", CandidateStatus::Discovered, Engine::Unity),
        ("Animal Well", CandidateStatus::Discovered, Engine::Native),
        ("Dredge", CandidateStatus::InSteam, Engine::Unity),
        ("Cocoon", CandidateStatus::Discovered, Engine::Unreal),
        ("Inscryption", CandidateStatus::Unavailable, Engine::Unity),
        ("Pentiment", CandidateStatus::Discovered, Engine::Unity),
        (
            "Chants of Sennaar",
            CandidateStatus::Discovered,
            Engine::Unity,
        ),
    ];

    let candidates = TITLES
        .into_iter()
        .enumerate()
        .map(|(index, (title, status, engine))| {
            let slug = title.to_lowercase().replace(' ', "-");
            let root = if index % 2 == 0 {
                "/home/player/Games"
            } else {
                "/home/player/Library"
            };
            ScanCandidate {
                id: format!("{root}/{slug}/{slug}.exe"),
                root_id: root.to_owned(),
                installation_id: format!("{root}/{slug}"),
                installation_root: format!("{root}/{slug}"),
                title: title.to_owned(),
                executable: format!("{root}/{slug}/{slug}.exe"),
                working_directory: format!("{root}/{slug}"),
                relative_path: format!("{slug}/{slug}.exe"),
                kind: ExecutableKind::WindowsPe,
                role: ExecutableRole::GameBinary,
                engine,
                recommended: index != 9,
                auxiliary: false,
                ignored: false,
                root_confidence: Confidence::High,
                selection_confidence: Confidence::High,
                identity_confidence: if index == 4 {
                    Confidence::Low
                } else {
                    Confidence::Medium
                },
                launch_confidence: Confidence::Medium,
                evidence: Vec::new(),
                metadata: ExecutableMetadata::default(),
                reasons: Vec::new(),
                status,
                launch_options: String::new(),
                compatibility_tool: None,
                manual: false,
            }
        })
        .collect();

    LibrarySnapshot {
        target: LibraryTarget {
            installation_id: "local".to_owned(),
            account_id: "local".to_owned(),
            label: "Local folders".to_owned(),
            confirmed: false,
        },
        candidates,
        installations: Vec::new(),
        shortcuts: Vec::new(),
        shortcut_matches: Vec::new(),
        scanned_at: Some("Today".to_owned()),
        warnings: Vec::new(),
    }
}

pub fn sample_steam_status() -> SteamLiveStatus {
    use crate::steam::live::models::{SteamIntegrationMode, SteamLiveStatus};

    SteamLiveStatus {
        mode: SteamIntegrationMode::Offline,
        steam_running: false,
        debugging_enabled: false,
        endpoint: None,
        target_title: None,
        capabilities: None,
        warnings: Vec::new(),
        message: "Steam is closed. Offline imports are available.".to_owned(),
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = Theme::dark();
    let (width, _) = cx.window_size();
    let compact = width < 768.0;

    let body = match s.screen {
        Screen::Library => ui::library::view(s, &t),
        Screen::Settings => ui::settings::placeholder(&t),
    };

    col()
        .key("app")
        .w_full()
        .h_full()
        .radius(12.0)
        .clip_rounded(12.0)
        .fill(t.window)
        .child(ui::header::view(s, cx, &t, compact))
        .child(if compact {
            ui::nav::mobile(s, &t)
        } else {
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(ui::nav::rail(s, &t))
                .child(ui::content(body))
        })
}
