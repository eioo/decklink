//! Unified official artwork metadata: anonymous PICS first, Store browse
//! second, then the legacy fixed CDN filenames.

use std::path::PathBuf;

use super::assets::SteamArtworkAssets;
use super::pics::SteamPicsClient;
use super::{SteamStoreClient, StoreError};

pub struct OfficialArtworkClient {
    pics: SteamPicsClient,
    store: SteamStoreClient,
}

impl OfficialArtworkClient {
    pub fn production(pics_cache_path: PathBuf) -> Result<Self, StoreError> {
        Ok(Self {
            pics: SteamPicsClient::new(pics_cache_path),
            store: SteamStoreClient::production()?,
        })
    }

    /// One lookup per App ID fills every category Steam exposes. Missing
    /// categories fall back to the Store browse response, then to fixed CDN
    /// paths for legacy games.
    pub async fn fetch_artwork_assets(
        &self,
        app_id: u64,
    ) -> Result<SteamArtworkAssets, StoreError> {
        if app_id == 0 {
            return Err(StoreError::InvalidResponse);
        }

        let mut last_error = None;
        let mut assets = match self.pics.fetch_many(&[app_id]).await {
            Ok(mut assets) => assets.remove(&app_id).unwrap_or_default(),
            Err(error) => {
                last_error = Some(error);
                SteamArtworkAssets::default()
            }
        };

        if assets.has_missing_categories() {
            match self.store.fetch_artwork_assets(app_id).await {
                Ok(store_assets) => assets.fill_missing_from(&store_assets),
                Err(error) => last_error = Some(error),
            }
        }

        if assets.has_missing_categories() {
            assets.fill_missing_from(&legacy_assets());
        }

        if assets.is_empty() {
            return Err(last_error.unwrap_or(StoreError::NoOfficialArtwork));
        }
        Ok(assets)
    }

    /// Drop cached PICS paths so a later lookup resolves them again.
    pub fn invalidate(&self, app_id: u64) -> Result<(), StoreError> {
        self.pics.invalidate(app_id)
    }
}

fn legacy_assets() -> SteamArtworkAssets {
    SteamArtworkAssets {
        portrait: Some("library_600x900.jpg".to_owned()),
        landscape: Some("header.jpg".to_owned()),
        hero: Some("library_hero.jpg".to_owned()),
        logo: Some("logo.png".to_owned()),
        icon: None,
        icon_ico: None,
    }
}
