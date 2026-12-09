//! Keyless Steam Store search and official artwork URLs.
//!
//! Only the Steam Store search host is contacted. Image URLs are constructed
//! from a validated numeric App ID and a fixed set of Steam CDN filenames; the
//! webview never supplies an arbitrary URL or App ID.

use std::time::Duration;

use reqwest::{StatusCode, redirect};
use serde::Deserialize;
use url::Url;

use super::model::{
    ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider, CandidateArtwork,
};

const SEARCH_BASE: &str = "https://store.steampowered.com/api/storesearch/";
const IMAGE_BASE: &str = "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_QUERY_LENGTH: usize = 120;
const MAX_MATCHES: usize = 20;

#[derive(Debug)]
pub enum StoreError {
    Network,
    InvalidResponse,
    NoExactMatch,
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
}

impl SteamStoreClient {
    pub fn production() -> Result<Self, StoreError> {
        let search_base = Url::parse(SEARCH_BASE).map_err(|_| StoreError::InvalidResponse)?;
        Self::build(search_base, true)
    }

    #[cfg(test)]
    fn for_test(search_base: Url) -> Self {
        Self::build(search_base, false).expect("test HTTP client")
    }

    fn build(search_base: Url, https_only: bool) -> Result<Self, StoreError> {
        let http = reqwest::Client::builder()
            .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(redirect::Policy::none())
            .https_only(https_only)
            .build()
            .map_err(|_| StoreError::Network)?;

        Ok(Self { http, search_base })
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
}

pub fn official_artwork(candidate_id: &str, matched: &SteamStoreMatch) -> CandidateArtwork {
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
        choices: official_choices(matched.app_id),
    }
}

fn official_choices(app_id: u64) -> Vec<ArtworkChoice> {
    [
        (
            ArtworkCategory::Portrait,
            "library_600x900.jpg",
            600,
            900,
            "image/jpeg",
        ),
        (
            ArtworkCategory::Landscape,
            "header.jpg",
            460,
            215,
            "image/jpeg",
        ),
        (
            ArtworkCategory::Hero,
            "library_hero.jpg",
            1920,
            620,
            "image/jpeg",
        ),
        (ArtworkCategory::Logo, "logo.png", 640, 360, "image/png"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (category, file, width, height, mime))| {
        let url = asset_url(app_id, file);
        ArtworkChoice {
            category,
            asset: ArtworkAsset {
                id: app_id.saturating_mul(10).saturating_add(index as u64 + 1),
                score: 100,
                style: "official".to_owned(),
                width,
                height,
                mime: mime.to_owned(),
                url: url.clone(),
                thumb_url: url,
                author: None,
            },
        }
    })
    .collect()
}

fn asset_url(app_id: u64, file: &str) -> String {
    format!("{IMAGE_BASE}{app_id}/{file}")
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
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn test_client(server: &MockServer) -> SteamStoreClient {
        SteamStoreClient::for_test(
            Url::parse(&format!("{}/api/storesearch/", server.uri())).expect("base URL"),
        )
    }

    #[tokio::test]
    async fn finds_only_an_exact_app_match() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/storesearch/"))
            .and(query_param("term", "Aster"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "total": 3,
                "items": [
                    {"type": "app", "id": 1145350, "name": "Aster II"},
                    {"type": "app", "id": 1145360, "name": "Aster"},
                    {"type": "app", "id": 1206340, "name": "Aster Original Soundtrack"}
                ]
            })))
            .mount(&server)
            .await;

        let matched = test_client(&server)
            .find_exact_match(" Aster ")
            .await
            .expect("exact match");

        assert_eq!(matched.app_id, 1145360);
        assert_eq!(matched.name, "Aster");
    }

    #[tokio::test]
    async fn rejects_a_search_without_an_exact_title() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/storesearch/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{"type": "app", "id": 1, "name": "Aster II"}]
            })))
            .mount(&server)
            .await;

        let error = test_client(&server)
            .find_exact_match("Aster")
            .await
            .expect_err("no exact match");
        assert!(matches!(error, StoreError::NoExactMatch));
    }

    #[tokio::test]
    async fn maps_rate_limits_and_malformed_responses() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/storesearch/"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&server)
            .await;
        let error = test_client(&server)
            .find_exact_match("Aster")
            .await
            .expect_err("rate limited");
        assert!(matches!(error, StoreError::RateLimited));

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/storesearch/"))
            .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
            .mount(&server)
            .await;
        let error = test_client(&server)
            .find_exact_match("Aster")
            .await
            .expect_err("malformed");
        assert!(matches!(error, StoreError::InvalidResponse));
    }

    #[test]
    fn builds_the_standard_official_artwork_set() {
        let artwork = official_artwork(
            "/games/Aster/Aster.exe",
            &SteamStoreMatch {
                app_id: 1145360,
                name: "Aster".to_owned(),
            },
        );

        assert_eq!(artwork.provider, ArtworkProvider::SteamStore);
        assert_eq!(artwork.game.id, 1145360);
        assert_eq!(artwork.choices.len(), 4);
        assert!(artwork.choices.iter().any(|choice| {
            choice.category == ArtworkCategory::Portrait
                && choice.asset.url
                    == "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1145360/library_600x900.jpg"
        }));
        assert!(
            artwork
                .choices
                .iter()
                .all(|choice| choice.asset.style == "official")
        );
    }
}
