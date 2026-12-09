//! Steam Store artwork asset paths and choice construction.
//!
//! Newer Store items place each image under an opaque hashed directory, so the
//! paths must come from Steam rather than being assembled from fixed filenames.

use serde::Deserialize;

use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider, CandidateArtwork,
};

use super::{IMAGE_BASE, MAX_ASSET_PATH_LENGTH, StoreError};

/// Steam's current asset paths. Newer apps store each asset under a hashed
/// directory, so fixed filenames such as `header.jpg` are no longer reliable.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SteamArtworkAssets {
    pub portrait: Option<String>,
    pub landscape: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BrowseResponse {
    response: BrowseResponseInner,
}

#[derive(Debug, Deserialize)]
struct BrowseResponseInner {
    #[serde(default)]
    store_items: Vec<BrowseItem>,
}

#[derive(Debug, Deserialize)]
struct BrowseItem {
    #[serde(default)]
    success: u32,
    #[serde(default)]
    appid: u64,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    assets: Option<BrowseAssets>,
}

#[derive(Debug, Deserialize)]
struct BrowseAssets {
    #[serde(default)]
    library_capsule: Option<String>,
    #[serde(default)]
    library_capsule_2x: Option<String>,
    #[serde(default)]
    header: Option<String>,
    #[serde(default)]
    header_2x: Option<String>,
    #[serde(default)]
    library_hero: Option<String>,
    #[serde(default)]
    library_hero_2x: Option<String>,
}

pub(super) fn parse_artwork_assets(
    app_id: u64,
    body: &[u8],
) -> Result<SteamArtworkAssets, StoreError> {
    let response: BrowseResponse =
        serde_json::from_slice(body).map_err(|_| StoreError::InvalidResponse)?;
    let item = response
        .response
        .store_items
        .into_iter()
        .find(|item| item.success != 0 && (item.appid == app_id || item.id == app_id))
        .ok_or(StoreError::InvalidResponse)?;
    let assets = item.assets.ok_or(StoreError::NoOfficialArtwork)?;

    let hashed = [
        assets.library_capsule.as_deref(),
        assets.header.as_deref(),
        assets.library_hero.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| value.contains('/'));
    let portrait = if hashed {
        validated_first(
            assets.library_capsule_2x.as_deref(),
            &["library_capsule_2x.jpg"],
        )
        .or_else(|| {
            validated_first(
                assets.library_capsule.as_deref(),
                &["library_capsule.jpg", "library_600x900.jpg"],
            )
        })
    } else {
        validated_first(
            assets.library_capsule.as_deref(),
            &["library_capsule.jpg", "library_600x900.jpg"],
        )
        .or_else(|| {
            validated_first(
                assets.library_capsule_2x.as_deref(),
                &["library_capsule_2x.jpg", "library_600x900_2x.jpg"],
            )
        })
    };
    let landscape = if hashed {
        validated_first(assets.header_2x.as_deref(), &["header_2x.jpg"])
            .or_else(|| validated_first(assets.header.as_deref(), &["header.jpg"]))
    } else {
        validated_first(assets.header.as_deref(), &["header.jpg"])
            .or_else(|| validated_first(assets.header_2x.as_deref(), &["header_2x.jpg"]))
    };
    let hero = validated_first(assets.library_hero.as_deref(), &["library_hero.jpg"])
        .or_else(|| validated_first(assets.library_hero_2x.as_deref(), &["library_hero_2x.jpg"]));
    // The browse service does not expose the transparent Steam logo. Legacy
    // fixed paths still have one; newer hashed-asset games do not.
    let logo = if hashed {
        None
    } else {
        Some("logo.png".to_owned())
    };

    if portrait.is_none() && landscape.is_none() && hero.is_none() {
        return Err(StoreError::NoOfficialArtwork);
    }

    Ok(SteamArtworkAssets {
        portrait,
        landscape,
        hero,
        logo,
    })
}

fn validated_first(value: Option<&str>, allowed_files: &[&str]) -> Option<String> {
    value.and_then(|value| validate_asset_path(value, allowed_files))
}

fn validate_asset_path(value: &str, allowed_files: &[&str]) -> Option<String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > MAX_ASSET_PATH_LENGTH
        || value.chars().any(char::is_control)
    {
        return None;
    }

    let parts: Vec<&str> = value.split('/').collect();
    let (hash, file) = match parts.as_slice() {
        [file] => (None, *file),
        [hash, file] => (Some(*hash), *file),
        _ => return None,
    };
    if !allowed_files.contains(&file) {
        return None;
    }
    if let Some(hash) = hash
        && !(hash.len() == 40 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return None;
    }

    Some(value.to_owned())
}

pub fn official_artwork(
    candidate_id: &str,
    matched: &super::SteamStoreMatch,
    assets: &SteamArtworkAssets,
) -> CandidateArtwork {
    CandidateArtwork {
        candidate_id: candidate_id.to_owned(),
        provider: ArtworkProvider::SteamStore,
        game: ArtworkGame {
            id: matched.app_id,
            name: matched.name.clone(),
            release_date: None,
            types: vec!["steam-store".to_owned()],
            verified: true,
        },
        choices: official_choices(matched.app_id, assets),
    }
}

fn official_choices(app_id: u64, assets: &SteamArtworkAssets) -> Vec<ArtworkChoice> {
    [
        (ArtworkCategory::Portrait, assets.portrait.as_deref()),
        (ArtworkCategory::Landscape, assets.landscape.as_deref()),
        (ArtworkCategory::Hero, assets.hero.as_deref()),
        (ArtworkCategory::Logo, assets.logo.as_deref()),
    ]
    .into_iter()
    .filter_map(|(category, file)| {
        let file = file?;
        let url = asset_url(app_id, file);
        let (width, height, mime) = dimensions(file);
        let category_id = match category {
            ArtworkCategory::Portrait => 1,
            ArtworkCategory::Landscape => 2,
            ArtworkCategory::Hero => 3,
            ArtworkCategory::Logo => 4,
            ArtworkCategory::Icon => 5,
        };
        Some(ArtworkChoice {
            category,
            asset: ArtworkAsset {
                id: app_id.saturating_mul(10).saturating_add(category_id),
                score: 100,
                style: "official".to_owned(),
                width,
                height,
                mime: mime.to_owned(),
                url: url.clone(),
                thumb_url: url,
                author: None,
            },
        })
    })
    .collect()
}

fn dimensions(file: &str) -> (u32, u32, &'static str) {
    match file.rsplit('/').next().unwrap_or(file) {
        "library_600x900.jpg" => (600, 900, "image/jpeg"),
        "library_capsule.jpg" => (300, 450, "image/jpeg"),
        "library_capsule_2x.jpg" => (600, 900, "image/jpeg"),
        "library_600x900_2x.jpg" => (1200, 1800, "image/jpeg"),
        "header.jpg" => (460, 215, "image/jpeg"),
        "header_2x.jpg" => (920, 430, "image/jpeg"),
        "library_hero.jpg" => (1920, 620, "image/jpeg"),
        "library_hero_2x.jpg" => (3840, 1240, "image/jpeg"),
        _ => (640, 360, "image/png"),
    }
}

fn asset_url(app_id: u64, file: &str) -> String {
    format!("{IMAGE_BASE}{app_id}/{file}")
}
