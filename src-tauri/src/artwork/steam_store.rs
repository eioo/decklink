//! Keyless Steam Store search and official artwork URLs.
//!
//! Only Steam Store search and store-browse hosts are contacted. Image URLs are
//! built from a validated numeric App ID and asset paths returned by Steam; the
//! webview never supplies an arbitrary URL or App ID.

use std::time::Duration;

use reqwest::{StatusCode, redirect};
use serde::Deserialize;
use url::Url;

mod assets;
mod official;
mod pics;
mod product;
pub use pics::SteamPicsClient;

use assets::parse_artwork_assets;
pub use assets::{SteamArtworkAssets, official_artwork};
pub use official::OfficialArtworkClient;
pub use product::{SteamLaunchOption, SteamProductInfo, normalize_launch_path, parse_pics_product};

const SEARCH_BASE: &str = "https://store.steampowered.com/api/storesearch/";
const BROWSE_BASE: &str = "https://api.steampowered.com/IStoreBrowseService/GetItems/v1/";
const IMAGE_BASE: &str = "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/";
const COMMUNITY_IMAGE_BASE: &str =
    "https://shared.fastly.steamstatic.com/community_assets/images/apps/";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_QUERY_LENGTH: usize = 120;
const MAX_MATCHES: usize = 20;
const MAX_ASSET_PATH_LENGTH: usize = 512;

#[derive(Debug)]
pub enum StoreError {
    Network,
    InvalidResponse,
    NoExactMatch,
    NoOfficialArtwork,
    RateLimited,
    Unavailable,
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network => write!(
                formatter,
                "Could not reach the Steam Store. Check your network connection and try again."
            ),
            Self::InvalidResponse => {
                write!(
                    formatter,
                    "The Steam Store returned an unexpected response."
                )
            }
            Self::NoExactMatch => write!(
                formatter,
                "The Steam Store did not find an exact match for this title. Use Choose artwork to search manually."
            ),
            Self::NoOfficialArtwork => write!(
                formatter,
                "Steam did not provide official artwork for this game. Use Choose artwork to search manually."
            ),
            Self::RateLimited => write!(
                formatter,
                "The Steam Store is rate-limiting requests. Try again shortly."
            ),
            Self::Unavailable => {
                write!(formatter, "The Steam Store is temporarily unavailable.")
            }
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamStoreMatch {
    pub app_id: u64,
    pub name: String,
}

pub struct SteamStoreClient {
    http: reqwest::Client,
    search_base: Url,
    browse_base: Url,
}

impl SteamStoreClient {
    pub fn production() -> Result<Self, StoreError> {
        let search_base = Url::parse(SEARCH_BASE).map_err(|_| StoreError::InvalidResponse)?;
        let browse_base = Url::parse(BROWSE_BASE).map_err(|_| StoreError::InvalidResponse)?;
        Self::build(search_base, browse_base, true)
    }

    #[cfg(test)]
    fn for_test(search_base: Url, browse_base: Url) -> Self {
        Self::build(search_base, browse_base, false).expect("test HTTP client")
    }

    fn build(search_base: Url, browse_base: Url, https_only: bool) -> Result<Self, StoreError> {
        let http = reqwest::Client::builder()
            .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(redirect::Policy::none())
            .https_only(https_only)
            .build()
            .map_err(|_| StoreError::Network)?;

        Ok(Self {
            http,
            search_base,
            browse_base,
        })
    }

    pub async fn find_exact_match(&self, query: &str) -> Result<SteamStoreMatch, StoreError> {
        let query = validate_query(query)?;
        let response = self
            .http
            .get(self.search_base.clone())
            .header(reqwest::header::ACCEPT, "application/json")
            .query(&[("term", query), ("l", "english"), ("cc", "US")])
            .send()
            .await
            .map_err(|_| StoreError::Network)?;

        let status = response.status();
        let body = read_limited_body(response).await?;
        match status {
            StatusCode::OK => {
                let results: StoreSearch =
                    serde_json::from_slice(&body).map_err(|_| StoreError::InvalidResponse)?;
                select_exact_match(query, results.items)
            }
            StatusCode::TOO_MANY_REQUESTS => Err(StoreError::RateLimited),
            StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => Err(StoreError::Unavailable),
            _ => Err(StoreError::InvalidResponse),
        }
    }

    pub async fn fetch_artwork_assets(
        &self,
        app_id: u64,
    ) -> Result<SteamArtworkAssets, StoreError> {
        if app_id == 0 {
            return Err(StoreError::InvalidResponse);
        }

        let input = serde_json::json!({
            "ids": [{ "appid": app_id }],
            "context": {
                "language": "english",
                "country_code": "US",
            },
            "data_request": {
                "include_assets": true,
            },
        });
        let response = self
            .http
            .get(self.browse_base.clone())
            .header(reqwest::header::ACCEPT, "application/json")
            .query(&[("input_json", input.to_string())])
            .send()
            .await
            .map_err(|_| StoreError::Network)?;

        let status = response.status();
        let body = read_limited_body(response).await?;
        match status {
            StatusCode::OK => parse_artwork_assets(app_id, &body),
            StatusCode::TOO_MANY_REQUESTS => Err(StoreError::RateLimited),
            StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => Err(StoreError::Unavailable),
            _ => Err(StoreError::InvalidResponse),
        }
    }
}

fn validate_query(value: &str) -> Result<&str, StoreError> {
    let value = value.trim();
    if value.is_empty()
        || value.chars().count() > MAX_QUERY_LENGTH
        || value.chars().any(char::is_control)
    {
        return Err(StoreError::InvalidResponse);
    }
    Ok(value)
}

fn select_exact_match(query: &str, items: Vec<StoreItem>) -> Result<SteamStoreMatch, StoreError> {
    let normalized_query = normalize(query);
    if normalized_query.is_empty() {
        return Err(StoreError::NoExactMatch);
    }

    let mut exact: Vec<SteamStoreMatch> = items
        .into_iter()
        .filter(|item| item.kind.is_empty() || item.kind.eq_ignore_ascii_case("app"))
        .filter_map(|item| item.into_match())
        .filter(|item| normalize(&item.name) == normalized_query)
        .take(MAX_MATCHES)
        .collect();

    exact.sort_by(|left, right| {
        left.name
            .len()
            .cmp(&right.name.len())
            .then_with(|| left.app_id.cmp(&right.app_id))
    });
    exact.into_iter().next().ok_or(StoreError::NoExactMatch)
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[derive(Debug, Deserialize)]
struct StoreSearch {
    #[serde(default)]
    items: Vec<StoreItem>,
}

#[derive(Debug, Deserialize)]
struct StoreItem {
    id: u64,
    name: String,
    #[serde(default, rename = "type")]
    kind: String,
}

impl StoreItem {
    fn into_match(self) -> Option<SteamStoreMatch> {
        let name = self.name.trim().to_owned();
        if self.id == 0
            || name.is_empty()
            || name.chars().count() > 200
            || name.chars().any(char::is_control)
        {
            return None;
        }
        Some(SteamStoreMatch {
            app_id: self.id,
            name,
        })
    }
}

async fn read_limited_body(mut response: reqwest::Response) -> Result<Vec<u8>, StoreError> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(StoreError::InvalidResponse);
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| StoreError::Network)? {
        if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
            return Err(StoreError::InvalidResponse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests;
