//! Anonymous Steam PICS product-info lookups for official artwork metadata.
//!
//! The connection is reused for the lifetime of the process. Resolved paths
//! are cached in the app cache directory; artwork bytes are not downloaded
//! here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use steamwire::handlers::apps::PicsRequest;
use steamwire::kv::KeyValue;
use steamwire::{Config, SteamClient};
use tokio::sync::Mutex;

use crate::storage::steam_pics::{
    CachedSteamArtwork, load_steam_pics_cache, save_steam_pics_cache,
};

use super::StoreError;
use super::assets::{SteamArtworkAssets, validate_library_path, validated_icon_hash};
use super::product::{SteamProductInfo, parse_pics_product};

static CONNECTION: OnceLock<Mutex<Option<SteamClient>>> = OnceLock::new();

pub struct SteamPicsClient {
    cache_path: PathBuf,
}

impl SteamPicsClient {
    pub fn new(cache_path: PathBuf) -> Self {
        Self { cache_path }
    }

    /// Batched lookup: cached apps are not requested again.
    pub async fn fetch_many(
        &self,
        app_ids: &[u64],
    ) -> Result<BTreeMap<u64, SteamArtworkAssets>, StoreError> {
        let mut cache = load_cache(&self.cache_path);
        let mut result = BTreeMap::new();
        let mut missing = Vec::new();

        for app_id in app_ids.iter().copied() {
            let Ok(app_id) = u32::try_from(app_id) else {
                continue;
            };
            if let Some(entry) = cache.get(&app_id) {
                result.insert(u64::from(app_id), entry.assets.clone());
            } else if !missing.contains(&app_id) {
                missing.push(app_id);
            }
        }

        if missing.is_empty() {
            return Ok(result);
        }

        let fetched = fetch_metadata(&missing).await?;
        for (app_id, assets) in fetched {
            cache.insert(app_id, CachedSteamArtwork::new(assets.clone()));
            result.insert(u64::from(app_id), assets);
        }
        if !result.is_empty() {
            let _ = save_steam_pics_cache(&self.cache_path, &cache);
        }
        Ok(result)
    }

    /// Fetches product identity and launch options without caching or applying
    /// launch arguments. This is optional enrichment, not part of a scan.
    pub async fn fetch_product_info(
        &self,
        app_ids: &[u64],
    ) -> Result<BTreeMap<u64, SteamProductInfo>, StoreError> {
        let mut unique = Vec::new();
        for app_id in app_ids.iter().copied() {
            let Ok(app_id) = u32::try_from(app_id) else {
                continue;
            };
            if !unique.contains(&app_id) {
                unique.push(app_id);
            }
        }
        let apps = fetch_apps(&unique).await?;
        Ok(apps
            .into_iter()
            .map(|(app_id, info)| {
                (
                    u64::from(app_id),
                    parse_pics_product(app_id, &info.key_values),
                )
            })
            .collect())
    }

    pub fn invalidate(&self, app_id: u64) -> Result<(), StoreError> {
        let app_id = u32::try_from(app_id).map_err(|_| StoreError::InvalidResponse)?;
        let mut cache = load_cache(&self.cache_path);
        if cache.remove(&app_id).is_none() {
            return Ok(());
        }
        save_steam_pics_cache(&self.cache_path, &cache).map_err(|_| StoreError::Unavailable)
    }
}

fn load_cache(path: &Path) -> BTreeMap<u32, CachedSteamArtwork> {
    load_steam_pics_cache(path).unwrap_or_default()
}

async fn fetch_apps(
    app_ids: &[u32],
) -> Result<BTreeMap<u32, steamwire::handlers::apps::PicsProductInfo>, StoreError> {
    let client = connection().await?;
    let requests: Vec<PicsRequest> = app_ids.iter().copied().map(PicsRequest::from).collect();
    let result = client.pics_get_product_info(&requests, &[]).await;
    let result = match result {
        Ok(result) => result,
        Err(_) => {
            clear_connection().await;
            return Err(StoreError::Unavailable);
        }
    };

    Ok(result
        .apps
        .into_iter()
        .filter(|(_, info)| !info.missing_token)
        .collect())
}

async fn fetch_metadata(app_ids: &[u32]) -> Result<BTreeMap<u32, SteamArtworkAssets>, StoreError> {
    let apps = fetch_apps(app_ids).await?;
    let mut assets = BTreeMap::new();
    for (app_id, info) in apps {
        let value = parse_pics_assets(&info.key_values);
        if !value.is_empty() {
            assets.insert(app_id, value);
        }
    }
    Ok(assets)
}

async fn connection() -> Result<SteamClient, StoreError> {
    let mutex = CONNECTION.get_or_init(|| Mutex::new(None));
    let mut guard = mutex.lock().await;
    if let Some(client) = guard.as_ref()
        && client.is_connected()
        && client.is_logged_on()
    {
        return Ok(client.clone());
    }
    *guard = None;

    let (client, mut events) = SteamClient::connect(Config::default())
        .await
        .map_err(|_| StoreError::Unavailable)?;
    tokio::spawn(async move { while events.recv().await.is_some() {} });
    client
        .log_on_anonymous()
        .await
        .map_err(|_| StoreError::Unavailable)?;
    *guard = Some(client.clone());
    Ok(client)
}

async fn clear_connection() {
    if let Some(mutex) = CONNECTION.get() {
        *mutex.lock().await = None;
    }
}

fn parse_pics_assets(key_values: &KeyValue) -> SteamArtworkAssets {
    let common = &key_values["common"];
    let library = if common["library_assets_full"].children().is_empty() {
        &common["library_assets"]
    } else {
        &common["library_assets_full"]
    };

    SteamArtworkAssets {
        portrait: localized_library_image(library, "library_capsule"),
        landscape: localized_library_image(library, "library_header").or_else(|| {
            localized_value(common.get("header_image").unwrap_or(KeyValue::invalid()))
                .filter(|value| validate_library_path(value))
        }),
        hero: localized_library_image(library, "library_hero"),
        logo: localized_library_image(library, "library_logo"),
        icon: validated_icon_hash(common["icon"].as_str()).map(|hash| format!("{hash}.jpg")),
        icon_ico: validated_icon_hash(common["clienticon"].as_str())
            .map(|hash| format!("{hash}.ico")),
    }
}

fn localized_library_image(library: &KeyValue, name: &str) -> Option<String> {
    let node = library.get(name)?;
    for field in ["image2x", "image"] {
        if let Some(value) = node.get(field).and_then(localized_value)
            && validate_library_path(&value)
        {
            return Some(value);
        }
    }
    None
}

fn localized_value(node: &KeyValue) -> Option<String> {
    let value = node
        .as_str()
        .or_else(|| node.get("english").and_then(KeyValue::as_str))
        .or_else(|| node.children().iter().find_map(KeyValue::as_str))
        .unwrap_or_default();
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

#[cfg(test)]
mod tests;
