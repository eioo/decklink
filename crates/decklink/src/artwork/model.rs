//! SteamGridDB wire types and validation shared by commands and persistence.
//!
//! The webview never supplies a token or an arbitrary image URL. The backend
//! validates every URL again before it is returned or stored.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use url::Url;

pub const MAX_QUERY_LENGTH: usize = 120;
pub const MAX_GAME_NAME_LENGTH: usize = 200;
pub const MAX_CANDIDATE_ID_LENGTH: usize = 4096;
pub const MAX_ASSET_URL_LENGTH: usize = 2048;
pub const MAX_STYLE_LENGTH: usize = 40;
pub const MAX_AUTHOR_LENGTH: usize = 120;
pub const MAX_ARTWORK_DIMENSION: u32 = 20_000;
pub const MAX_ARTWORK_CHOICES: usize = 5;

/// The five artwork categories Steam uses for a non-Steam shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtworkCategory {
    Portrait,
    Landscape,
    Hero,
    Logo,
    Icon,
}

impl ArtworkCategory {
    pub const ALL: [Self; 5] = [
        Self::Portrait,
        Self::Landscape,
        Self::Hero,
        Self::Logo,
        Self::Icon,
    ];

    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Portrait | Self::Landscape => "grids",
            Self::Hero => "heroes",
            Self::Logo => "logos",
            Self::Icon => "icons",
        }
    }

    pub fn dimensions(self) -> Option<&'static str> {
        match self {
            Self::Portrait => Some("600x900"),
            Self::Landscape => Some("920x430,460x215"),
            Self::Hero | Self::Logo | Self::Icon => None,
        }
    }

    /// MIME types SteamGridDB accepts for each endpoint. Logos do not allow
    /// JPEG and icons are served as PNG or ICO; sending an unsupported type
    /// makes the API reject the whole request.
    pub fn mimes(self) -> &'static str {
        match self {
            Self::Portrait | Self::Landscape | Self::Hero => "image/png,image/jpeg,image/webp",
            Self::Logo => "image/png,image/webp",
            Self::Icon => "image/png,image/vnd.microsoft.icon",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Portrait => "Portrait",
            Self::Landscape => "Wide",
            Self::Hero => "Hero",
            Self::Logo => "Logo",
            Self::Icon => "Icon",
        }
    }
}

/// The provider that supplied an artwork selection. IDs and image hosts are
/// scoped to the provider and must never be mixed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtworkProvider {
    #[default]
    #[serde(rename = "steamgriddb")]
    SteamGridDb,
    #[serde(rename = "steam-store")]
    SteamStore,
}

/// Preferred source for the editor's `Use official artwork` action.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfficialArtworkSource {
    #[default]
    #[serde(rename = "steam")]
    Steam,
    #[serde(rename = "steamgriddb")]
    SteamGridDb,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkPreferences {
    pub official_source: OfficialArtworkSource,
}

/// A game search hit. With `SteamGridDb` the ID is a SteamGridDB game ID; with
/// `SteamStore` it is a Steam App ID. Neither is a Steam shortcut ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkGame {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub release_date: Option<i64>,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub verified: bool,
}

/// A validated static image asset returned by the API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkAsset {
    pub id: u64,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub mime: String,
    pub url: String,
    pub thumb_url: String,
    #[serde(default)]
    pub author: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkChoice {
    pub category: ArtworkCategory,
    pub asset: ArtworkAsset,
}

/// Locally saved artwork selection. Nothing here is written to Steam yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateArtwork {
    pub candidate_id: String,
    #[serde(default)]
    pub provider: ArtworkProvider,
    pub game: ArtworkGame,
    pub choices: Vec<ArtworkChoice>,
}

pub fn validate_query(query: &str) -> Result<&str, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Enter a game name to search SteamGridDB.".to_owned());
    }
    if query.chars().count() > MAX_QUERY_LENGTH {
        return Err(format!(
            "Search for a shorter game name (at most {MAX_QUERY_LENGTH} characters)."
        ));
    }
    if query.chars().any(char::is_control) {
        return Err("The search contains unsupported control characters.".to_owned());
    }
    Ok(query)
}

pub fn validate_candidate_artwork(value: &CandidateArtwork) -> Result<(), String> {
    validate_candidate_id(&value.candidate_id)?;
    validate_game(&value.game)?;

    if value.choices.is_empty() {
        return Err("Choose at least one artwork image, or clear the artwork instead.".to_owned());
    }
    if value.choices.len() > MAX_ARTWORK_CHOICES {
        return Err("Too many artwork selections were supplied.".to_owned());
    }

    let mut categories = HashSet::new();
    for choice in &value.choices {
        if !categories.insert(choice.category) {
            return Err(format!(
                "Only one {} image can be selected.",
                choice.category.label()
            ));
        }
        validate_asset_for_provider(&choice.asset, value.provider)?;
    }

    Ok(())
}

pub fn validate_candidate_id(candidate_id: &str) -> Result<(), String> {
    if candidate_id.is_empty() || candidate_id.chars().count() > MAX_CANDIDATE_ID_LENGTH {
        return Err("The selected game identifier is invalid.".to_owned());
    }
    if candidate_id.chars().any(char::is_control) {
        return Err("The selected game identifier contains unsupported characters.".to_owned());
    }
    Ok(())
}

pub fn validate_game(game: &ArtworkGame) -> Result<(), String> {
    if game.id == 0 {
        return Err("Choose a game match before saving artwork.".to_owned());
    }
    let name = game.name.trim();
    if name.is_empty() || name.chars().count() > MAX_GAME_NAME_LENGTH {
        return Err("The game match has an invalid name.".to_owned());
    }
    if name.chars().any(char::is_control) {
        return Err("The game match contains unsupported characters.".to_owned());
    }
    if game.types.len() > 16 || game.types.iter().any(|value| value.len() > 40) {
        return Err("The game match has invalid platform metadata.".to_owned());
    }
    Ok(())
}

pub fn validate_asset(asset: &ArtworkAsset) -> Result<(), String> {
    validate_asset_for_provider(asset, ArtworkProvider::SteamGridDb)
}

pub fn validate_asset_for_provider(
    asset: &ArtworkAsset,
    provider: ArtworkProvider,
) -> Result<(), String> {
    if asset.id == 0 {
        return Err("The selected artwork has an invalid identifier.".to_owned());
    }
    if asset.width == 0
        || asset.height == 0
        || asset.width > MAX_ARTWORK_DIMENSION
        || asset.height > MAX_ARTWORK_DIMENSION
    {
        return Err("The selected artwork has invalid dimensions.".to_owned());
    }
    if !is_supported_mime(&asset.mime) {
        return Err("The selected artwork is not a supported PNG, JPEG or WebP image.".to_owned());
    }
    if asset.style.chars().count() > MAX_STYLE_LENGTH || asset.style.chars().any(char::is_control) {
        return Err("The selected artwork has invalid style metadata.".to_owned());
    }
    if asset.author.as_deref().is_some_and(|author| {
        author.chars().count() > MAX_AUTHOR_LENGTH || author.chars().any(char::is_control)
    }) {
        return Err("The selected artwork has invalid author metadata.".to_owned());
    }

    match provider {
        ArtworkProvider::SteamGridDb => {
            validate_artwork_url(&asset.url)?;
            validate_artwork_url(&asset.thumb_url)?;
        }
        ArtworkProvider::SteamStore => {
            validate_steam_store_url(&asset.url)?;
            validate_steam_store_url(&asset.thumb_url)?;
        }
    }
    Ok(())
}

pub fn is_supported_mime(mime: &str) -> bool {
    matches!(
        mime.trim().to_ascii_lowercase().as_str(),
        "image/png" | "image/jpeg" | "image/webp" | "image/x-icon" | "image/vnd.microsoft.icon"
    )
}

/// Accepts only HTTPS images from SteamGridDB-controlled hosts. The legacy S3
/// bucket path is retained because older API responses still use it.
pub fn validate_artwork_url(input: &str) -> Result<(), String> {
    if input.len() > MAX_ASSET_URL_LENGTH {
        return Err("The selected artwork URL is too long.".to_owned());
    }

    let url = Url::parse(input).map_err(|_| "The selected artwork URL is not valid.".to_owned())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|port| port != 443)
    {
        return Err("The selected artwork must use a secure SteamGridDB image URL.".to_owned());
    }

    let host = url
        .host_str()
        .ok_or_else(|| "The selected artwork URL has no host.".to_owned())?;
    let grid_host = host == "steamgriddb.com" || host.ends_with(".steamgriddb.com");
    let legacy_s3 = (host == "s3.amazonaws.com" && url.path().starts_with("/steamgriddb/"))
        || host == "steamgriddb.s3.amazonaws.com";

    if !(grid_host || legacy_s3) {
        return Err("The selected artwork does not come from SteamGridDB.".to_owned());
    }

    if url.path().is_empty() || url.path() == "/" {
        return Err("The selected artwork URL has no image path.".to_owned());
    }

    Ok(())
}

/// Accepts only the Steam Store artwork CDN paths DeckLink constructs itself.
pub fn validate_steam_store_url(input: &str) -> Result<(), String> {
    if input.len() > MAX_ASSET_URL_LENGTH {
        return Err("The official artwork URL is too long.".to_owned());
    }

    let url = Url::parse(input).map_err(|_| "The official artwork URL is not valid.".to_owned())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|port| port != 443)
    {
        return Err("The official artwork must use a secure Steam image URL.".to_owned());
    }

    if url.host_str() != Some("shared.fastly.steamstatic.com")
        && url.host_str() != Some("cdn.cloudflare.steamstatic.com")
    {
        return Err("The official artwork does not come from the Steam Store.".to_owned());
    }

    let segments: Vec<&str> = url
        .path_segments()
        .map(|segments| segments.collect())
        .unwrap_or_default();
    if url.host_str() == Some("cdn.cloudflare.steamstatic.com") {
        return match segments.as_slice() {
            ["steamcommunity", "public", "images", "apps", app_id, file] => {
                validate_community_icon_file(app_id, file)
            }
            _ => {
                Err("The official artwork path is not a supported Steam community icon.".to_owned())
            }
        };
    }

    if url.host_str() == Some("shared.fastly.steamstatic.com")
        && segments.first() == Some(&"community_assets")
    {
        return match segments.as_slice() {
            ["community_assets", "images", "apps", app_id, file] => {
                validate_community_icon_file(app_id, file)
            }
            _ => {
                Err("The official artwork path is not a supported Steam community icon.".to_owned())
            }
        };
    }

    if url.host_str() != Some("shared.fastly.steamstatic.com") {
        return Err("The official artwork does not come from the Steam Store.".to_owned());
    }

    let file = match segments.as_slice() {
        ["store_item_assets", "steam", "apps", app_id, file] => {
            if !app_id.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(
                    "The official artwork path is not a supported Steam Store image.".to_owned(),
                );
            }
            *file
        }
        ["store_item_assets", "steam", "apps", app_id, hash, file] => {
            if !app_id.bytes().all(|byte| byte.is_ascii_digit())
                || hash.len() != 40
                || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(
                    "The official artwork path is not a supported Steam Store image.".to_owned(),
                );
            }
            *file
        }
        _ => {
            return Err(
                "The official artwork path is not a supported Steam Store image.".to_owned(),
            );
        }
    };
    let supported = [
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
    if !supported.contains(&file) && !is_localized_steam_file(file, &supported) {
        return Err("The official artwork path is not a supported Steam Store image.".to_owned());
    }

    Ok(())
}

fn validate_community_icon_file(app_id: &str, file: &str) -> Result<(), String> {
    if app_id.bytes().all(|byte| byte.is_ascii_digit())
        && file
            .strip_suffix(".jpg")
            .or_else(|| file.strip_suffix(".ico"))
            .is_some_and(|hash| {
                hash.len() == 40 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    {
        Ok(())
    } else {
        Err("The official artwork path is not a supported Steam community icon.".to_owned())
    }
}

fn is_localized_steam_file(file: &str, supported: &[&str]) -> bool {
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
    supported.contains(&normalized.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(url: &str) -> ArtworkAsset {
        ArtworkAsset {
            id: 1,
            score: 2,
            style: "alternate".to_owned(),
            width: 600,
            height: 900,
            mime: "image/png".to_owned(),
            url: url.to_owned(),
            thumb_url: url.to_owned(),
            author: Some("Tester".to_owned()),
        }
    }

    #[test]
    fn accepts_steamgriddb_and_legacy_s3_image_hosts() {
        assert!(validate_artwork_url("https://cdn2.steamgriddb.com/grid/example.png").is_ok());
        assert!(
            validate_artwork_url("https://s3.amazonaws.com/steamgriddb/grid/example.png").is_ok()
        );
        assert!(
            validate_artwork_url("https://steamgriddb.s3.amazonaws.com/grid/example.png").is_ok()
        );
        assert!(
            validate_artwork_url("https://steamgriddb.s3.amazonaws.com/steamgriddb/thumb/a.webp")
                .is_ok()
        );
    }

    #[test]
    fn accepts_only_constructed_steam_store_artwork_paths() {
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1145360/library_600x900.jpg"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/5275590/6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule.jpg"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/5275590/4e00f8495264281a3d326af1feab9941cc18224b/logo_2x.png"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/2358720/6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_600x900_schinese_2x.jpg"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/913740/38a4a25b031840886ae0066ffe9a1fca39c743c2.jpg"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/community_assets/images/apps/5275590/7ef4f0905efea97c102038cc73274b8903b80f73.jpg"
            )
            .is_ok()
        );
        assert!(
            validate_steam_store_url(
                "https://shared.fastly.steamstatic.com/community_assets/images/apps/913740/84582b301272987d22803909b9fbcf790617543f.ico"
            )
            .is_ok()
        );
        for url in [
            "http://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1/header.jpg",
            "https://example.com/store_item_assets/steam/apps/1/header.jpg",
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/abc/header.jpg",
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1/other.jpg",
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1/../header.jpg",
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1/not-a-hash/header.jpg",
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1/0000000000000000000000000000000000000000/other.jpg",
            "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/913740/not-a-hash.jpg",
            "https://shared.fastly.steamstatic.com/community_assets/images/apps/5275590/not-a-hash.jpg",
            "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/913740/38a4a25b031840886ae0066ffe9a1fca39c743c2.png",
            "https://example.com/steamcommunity/public/images/apps/913740/38a4a25b031840886ae0066ffe9a1fca39c743c2.jpg",
            "https://cdn.cloudflare.steamstatic.com/store_item_assets/steam/apps/913740/header.jpg",
            "https://cdn.cloudflare.steamstatic.com/community_assets/images/apps/913740/38a4a25b031840886ae0066ffe9a1fca39c743c2.jpg",
        ] {
            assert!(
                validate_steam_store_url(url).is_err(),
                "{url} should be rejected"
            );
        }
    }

    #[test]
    fn rejects_untrusted_or_insecure_image_urls() {
        for url in [
            "http://cdn2.steamgriddb.com/grid/example.png",
            "https://example.com/grid/example.png",
            "https://cdn2.steamgriddb.com.evil.example/grid/example.png",
            "https://user:pass@cdn2.steamgriddb.com/grid/example.png",
            "https://cdn2.steamgriddb.com:8443/grid/example.png",
            "https://s3.amazonaws.com/other/example.png",
        ] {
            assert!(
                validate_artwork_url(url).is_err(),
                "{url} should be rejected"
            );
        }
    }

    #[test]
    fn validates_asset_dimensions_mime_and_urls() {
        validate_asset(&asset("https://cdn2.steamgriddb.com/grid/example.png"))
            .expect("valid asset");

        let mut invalid = asset("https://cdn2.steamgriddb.com/grid/example.svg");
        invalid.mime = "image/svg+xml".to_owned();
        assert!(validate_asset(&invalid).is_err());

        let mut invalid = asset("https://cdn2.steamgriddb.com/grid/example.png");
        invalid.width = 0;
        assert!(validate_asset(&invalid).is_err());

        let mut icon = asset("https://cdn2.steamgriddb.com/icon/example.ico");
        icon.mime = "image/vnd.microsoft.icon".to_owned();
        validate_asset(&icon).expect("ICO icon asset");
    }

    #[test]
    fn validates_candidate_artwork_uniqueness_and_identity() {
        let game = ArtworkGame {
            id: 42,
            name: "Aster".to_owned(),
            release_date: Some(1_600_000_000),
            types: vec!["steam".to_owned()],
            verified: true,
        };
        let value = CandidateArtwork {
            candidate_id: "/games/Aster/Aster.exe".to_owned(),
            provider: ArtworkProvider::SteamGridDb,
            game,
            choices: vec![ArtworkChoice {
                category: ArtworkCategory::Portrait,
                asset: asset("https://cdn2.steamgriddb.com/grid/example.png"),
            }],
        };

        validate_candidate_artwork(&value).expect("valid artwork");

        let mut duplicate = value.clone();
        duplicate.choices.push(duplicate.choices[0].clone());
        assert!(validate_candidate_artwork(&duplicate).is_err());

        let mut empty = value;
        empty.choices.clear();
        assert!(validate_candidate_artwork(&empty).is_err());
    }
}
