use std::any::Any;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;

use crate::catalog::CatalogState;
use crate::services::artwork::ArtworkState;
use crate::services::discovery::DiscoveryState;
use crate::services::discovery::library::LibrarySnapshot;
use crate::services::discovery::scan::ScanJobView;
use crate::services::offline_import::OfflineImportState;
use crate::steam::live::models::SteamLiveStatus;
use crate::steam::targets::SteamOverview;
use crate::storage::scan_roots::ScanRoot;

pub const APP_ID: &str = "com.eioo.decklink";

/// Filesystem roots the old desktop shell asked its host for. Resolving them once keeps
/// existing user data: Tauri used `<config>/<identifier>`, `<data>/<identifier>` and
/// `<cache>/<identifier>` on Linux.
#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, String> {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .ok_or_else(|| "Could not resolve the home directory.".to_owned())?;

        let config_root = env_dir("XDG_CONFIG_HOME", &home, ".config");
        let data_root = env_dir("XDG_DATA_HOME", &home, ".local/share");
        let cache_root = env_dir("XDG_CACHE_HOME", &home, ".cache");

        let paths = Self {
            config: config_root.join(APP_ID),
            data: data_root.join(APP_ID),
            cache: cache_root.join(APP_ID),
        };
        for directory in [&paths.config, &paths.data, &paths.cache] {
            std::fs::create_dir_all(directory).map_err(|error| {
                format!(
                    "Could not create the app directory {}: {error}",
                    directory.display()
                )
            })?;
        }
        Ok(paths)
    }
}

fn env_dir(variable: &str, home: &std::path::Path, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(fallback))
}

/// The backend's owned state, shared with background workers.
pub struct AppContext {
    pub paths: AppPaths,
    pub discovery: DiscoveryState,
    pub artwork: ArtworkState,
    pub catalog: CatalogState,
    pub offline_import: OfflineImportState,
    runtime: tokio::runtime::Runtime,
}

impl AppContext {
    pub fn new(paths: AppPaths) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("Could not start the background runtime: {error}"))?;
        Ok(Self {
            paths,
            discovery: DiscoveryState::default(),
            artwork: ArtworkState::default(),
            catalog: CatalogState::default(),
            offline_import: OfflineImportState::default(),
            runtime,
        })
    }

    pub fn path(&self) -> PathResolver<'_> {
        PathResolver(&self.paths)
    }

    pub fn library(self: &Arc<Self>) -> Result<LibrarySnapshot, String> {
        crate::services::discovery::library::list_library(self.clone(), self.state())
    }

    pub fn scan_roots(self: &Arc<Self>) -> Result<Vec<ScanRoot>, String> {
        crate::services::discovery::roots::list_scan_roots(self.clone(), self.state())
    }

    pub fn start_scan(self: &Arc<Self>) -> Result<ScanJobView, String> {
        crate::services::discovery::scan::start_scan(self.clone(), self.state(), None)
    }

    pub fn scan_status(self: &Arc<Self>, job_id: String) -> Result<ScanJobView, String> {
        crate::services::discovery::scan::get_scan_status(self.state(), job_id)
    }

    pub fn cancel_scan(self: &Arc<Self>, job_id: String) -> Result<(), String> {
        crate::services::discovery::scan::cancel_scan(self.state(), job_id)
    }

    pub fn steam_live_status(self: &Arc<Self>) -> Result<SteamLiveStatus, String> {
        self.runtime
            .block_on(crate::services::steam::get_steam_live_status())
            .map_err(|error| error.message)
    }

    pub fn steam_targets(self: &Arc<Self>) -> Result<SteamOverview, String> {
        crate::services::steam::list_steam_targets(self.clone())
    }

    pub fn catalog_status(self: &Arc<Self>) -> crate::catalog::CatalogStatus {
        self.runtime
            .block_on(crate::services::catalog::steam_catalog_status(self.clone()))
    }
}

pub struct PathResolver<'a>(&'a AppPaths);

impl PathResolver<'_> {
    pub fn app_config_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.config.clone())
    }

    pub fn app_data_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.data.clone())
    }

    pub fn app_cache_dir(&self) -> Result<PathBuf, String> {
        Ok(self.0.cache.clone())
    }
}

pub type AppHandle = Arc<AppContext>;

/// The old command boundary took managed state separately. The native app owns it in
/// `AppContext`; this shim keeps the service bodies unchanged while the boundary is removed.
pub trait Manager {
    fn state<T: 'static>(&self) -> State<'_, T>;
}

impl Manager for AppContext {
    fn state<T: 'static>(&self) -> State<'_, T> {
        if let Some(value) = (&self.discovery as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.artwork as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.catalog as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        if let Some(value) = (&self.offline_import as &dyn Any).downcast_ref::<T>() {
            return State(value);
        }
        panic!(
            "managed state {} is not part of AppContext",
            std::any::type_name::<T>()
        );
    }
}

pub struct State<'a, T>(&'a T);

impl<T> State<'_, T> {
    pub fn inner(&self) -> &T {
        self.0
    }
}

impl<T> Deref for State<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<T> Clone for State<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for State<'_, T> {}
