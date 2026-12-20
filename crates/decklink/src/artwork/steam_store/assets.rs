//! Steam artwork asset paths and choice construction.
//!
//! Newer Store and PICS items place each image under an opaque hashed
//! directory, so the paths must come from Steam rather than being assembled
//! from fixed filenames.

use serde::{Deserialize, Serialize};

use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider, CandidateArtwork,
};

use super::{COMMUNITY_IMAGE_BASE, IMAGE_BASE, MAX_ASSET_PATH_LENGTH, StoreError};

/// Steam's current asset paths. Newer apps store each asset under a hashed
/// directory, so fixed filenames such as `header.jpg` are no longer reliable.
///
/// `icon` is the community-icon filename from Steam; `icon_ico` is the legacy
/// `clienticon` `.ico` fallback. Neither is library art.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SteamArtworkAssets {
    pub portrait: Option<String>,
    pub landscape: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    pub icon: Option<String>,
    pub icon_ico: Option<String>,
}

impl SteamArtworkAssets {
    pub fn is_empty(&self) -> bool {
        self.portrait.is_none()
            && self.landscape.is_none()
            && self.hero.is_none()
            && self.logo.is_none()
            && self.icon.is_none()
            && self.icon_ico.is_none()
    }

    pub fn has_missing_categories(&self) -> bool {
        self.portrait.is_none()
            || self.landscape.is_none()
            || self.hero.is_none()
            || self.logo.is_none()
            || (self.icon.is_none() && self.icon_ico.is_none())
    }

    pub fn fill_missing_from(&mut self, other: &Self) {
        self.portrait = self.portrait.take().or_else(|| other.portrait.clone());
        self.landscape = self.landscape.take().or_else(|| other.landscape.clone());
        self.hero = self.hero.take().or_else(|| other.hero.clone());
        self.logo = self.logo.take().or_else(|| other.logo.clone());
        self.icon = self.icon.take().or_else(|| other.icon.clone());
        self.icon_ico = self.icon_ico.take().or_else(|| other.icon_ico.clone());
    }

    /// Whether every stored path or icon hash is one DeckLink accepts.
    pub fn is_valid(&self) -> bool {
        [
            self.portrait.as_deref(),
            self.landscape.as_deref(),
            self.hero.as_deref(),
            self.logo.as_deref(),
        ]
        .into_iter()
        .all(|value| value.is_none_or(validate_library_path))
            && self
                .icon
                .as_deref()
                .is_none_or(|value| validate_icon_file(value).is_some())
            && self
                .icon_ico
                .as_deref()
                .is_none_or(|value| validate_icon_file(value).is_some())
    }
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
    #[serde(default)]
    community_icon: Option<String>,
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
    let icon =
        validated_icon_hash(assets.community_icon.as_deref()).map(|hash| format!("{hash}.jpg"));

    let value = SteamArtworkAssets {
        portrait,
        landscape,
        hero,
        logo,
        icon,
        icon_ico: None,
    };
    if value.is_empty() {
        return Err(StoreError::NoOfficialArtwork);
    }
    Ok(value)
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
    if !allowed_files.contains(&file) && !is_localized_variant(file, allowed_files) {
        return None;
    }
    if let Some(hash) = hash
        && !(hash.len() == 40 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return None;
    }

    Some(value.to_owned())
}

fn is_localized_variant(file: &str, allowed_files: &[&str]) -> bool {
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return false;
    };
    let (stem, high_resolution) = match stem.strip_suffix("_2x") {
        Some(stem) => (stem, true),
        None => (stem, false),
    };
    let Some((stem, locale)) = stem.rsplit_once('_') else {
        return false;
    };
    if locale.len() < 2
        || locale.len() > 24
        || !locale
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return false;
    }
    let normalized = format!(
        "{stem}{}.{extension}",
        if high_resolution { "_2x" } else { "" }
    );
    allowed_files.contains(&normalized.as_str())
}

pub(super) fn validate_library_path(value: &str) -> bool {
    validate_asset_path(value, SUPPORTED_LIBRARY_FILES).is_some()
}

fn validate_icon_hash(value: &str) -> Option<String> {
    let value = value.trim();
    if value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(value.to_owned())
    } else {
        None
    }
}

pub(super) fn validated_icon_hash(value: Option<&str>) -> Option<String> {
    value.and_then(validate_icon_hash)
}

fn validate_icon_file(value: &str) -> Option<String> {
    let value = value.trim();
    let hash = value
        .strip_suffix(".jpg")
        .or_else(|| value.strip_suffix(".ico"))?;
    validate_icon_hash(hash)
}

const SUPPORTED_LIBRARY_FILES: &[&str] = &[
    "library_600x900.jpg",
    "library_600x900_2x.jpg",
    "library_capsule.jpg",
    "library_capsule_2x.jpg",
    "header.jpg",
    "header_2x.jpg",
    "library_header.jpg",
    "library_header_2x.jpg",
    "library_hero.jpg",
    "library_hero_2x.jpg",
    "hero_capsule.jpg",
    "capsule_616x353.jpg",
    "logo.png",
    "logo_2x.png",
];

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
        (
            ArtworkCategory::Icon,
            assets.icon.as_deref().or(assets.icon_ico.as_deref()),
        ),
    ]
    .into_iter()
    .filter_map(|(category, value)| {
        let value = value?;
        let url = match category {
            ArtworkCategory::Icon => community_icon_url(app_id, value),
            _ => asset_url(app_id, value),
        };
        let (width, height, mime) = dimensions(value, category);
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

fn dimensions(value: &str, category: ArtworkCategory) -> (u32, u32, &'static str) {
    if category == ArtworkCategory::Icon {
        return if value.ends_with(".ico") {
            (256, 256, "image/x-icon")
        } else {
            (32, 32, "image/jpeg")
        };
    }

    let file = value.rsplit('/').next().unwrap_or(value);
    let file = normalized_file_name(file);
    match file.as_str() {
        "library_600x900.jpg" => (600, 900, "image/jpeg"),
        "library_capsule.jpg" => (300, 450, "image/jpeg"),
        "library_capsule_2x.jpg" => (600, 900, "image/jpeg"),
        "library_600x900_2x.jpg" => (1200, 1800, "image/jpeg"),
        "header.jpg" => (460, 215, "image/jpeg"),
        "header_2x.jpg" => (920, 430, "image/jpeg"),
        "library_header.jpg" => (460, 215, "image/jpeg"),
        "library_header_2x.jpg" => (920, 430, "image/jpeg"),
        "library_hero.jpg" => (1920, 620, "image/jpeg"),
        "library_hero_2x.jpg" => (3840, 1240, "image/jpeg"),
        "logo.png" => (640, 360, "image/png"),
        "logo_2x.png" => (1280, 360, "image/png"),
        _ => (640, 360, "image/png"),
    }
}

fn normalized_file_name(file: &str) -> String {
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return file.to_owned();
    };
    let (stem, high_resolution) = match stem.strip_suffix("_2x") {
        Some(stem) => (stem, true),
        None => (stem, false),
    };
    let suffix = if high_resolution { "_2x" } else { "" };
    let exact = format!("{stem}{suffix}.{extension}");
    if SUPPORTED_LIBRARY_FILES.contains(&exact.as_str()) {
        return exact;
    }
    if let Some((stem, locale)) = stem.rsplit_once('_')
        && locale.len() >= 2
        && locale.len() <= 24
        && locale
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        let localized = format!("{stem}{suffix}.{extension}");
        if SUPPORTED_LIBRARY_FILES.contains(&localized.as_str()) {
            return localized;
        }
    }
    exact
}

fn asset_url(app_id: u64, file: &str) -> String {
    format!("{IMAGE_BASE}{app_id}/{file}")
}

fn community_icon_url(app_id: u64, file: &str) -> String {
    format!("{COMMUNITY_IMAGE_BASE}{app_id}/{file}")
}
