//! Narrow HTTPS client for the SteamGridDB v2 API.
//!
//! Only the API host is contacted with the bearer token. Image URLs returned by
//! the API are validated before they reach the webview, and no token is ever
//! attached to an image request.

use std::collections::HashSet;
use std::time::Duration;

use reqwest::{Response, StatusCode, redirect};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use url::Url;

use super::model::{ArtworkAsset, ArtworkCategory, ArtworkGame, is_supported_mime, validate_asset};

pub const API_BASE: &str = "https://www.steamgriddb.com/api/v2/";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_SEARCH_RESULTS: usize = 20;
const MAX_ARTWORK_RESULTS: usize = 60;

#[derive(Debug)]
pub enum ArtworkError {
    MissingKey,
    InvalidKey,
    RateLimited { retry_after_seconds: Option<u64> },
    NotFound,
    Api(String),
    Network,
    InvalidResponse,
    InvalidRequest(String),
}

impl std::fmt::Display for ArtworkError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingKey => {
                write!(formatter, "Add a SteamGridDB API key in Settings first.")
            }
            Self::InvalidKey => write!(
                formatter,
                "SteamGridDB rejected the API key. Check or replace it in Settings."
            ),
            Self::RateLimited {
                retry_after_seconds: Some(seconds),
            } => write!(
                formatter,
                "SteamGridDB is rate-limiting requests. Try again in {seconds} seconds."
            ),
            Self::RateLimited { .. } => {
                write!(
                    formatter,
                    "SteamGridDB is rate-limiting requests. Try again shortly."
                )
            }
            Self::NotFound => write!(formatter, "SteamGridDB did not find that game."),
            Self::Api(message) => write!(formatter, "SteamGridDB returned an error: {message}"),
            Self::Network => write!(
                formatter,
                "Could not reach SteamGridDB. Check your network connection and try again."
            ),
            Self::InvalidResponse => {
                write!(formatter, "SteamGridDB returned an unexpected response.")
            }
            Self::InvalidRequest(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ArtworkError {}

pub struct SteamGridDbClient {
    http: reqwest::Client,
    base: Url,
}

impl SteamGridDbClient {
    pub fn production() -> Result<Self, ArtworkError> {
        let base = Url::parse(API_BASE)
            .map_err(|_| ArtworkError::InvalidRequest("The API base URL is invalid.".to_owned()))?;
        Self::build(base, true)
    }

    #[cfg(test)]
    fn for_test(base: Url) -> Self {
        Self::build(base, false).expect("test HTTP client")
    }

    fn build(base: Url, https_only: bool) -> Result<Self, ArtworkError> {
        let http = reqwest::Client::builder()
            .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(redirect::Policy::none())
            .https_only(https_only)
            .build()
            .map_err(|_| ArtworkError::Network)?;

        Ok(Self { http, base })
    }

    pub async fn search_games(
        &self,
        key: &str,
        query: &str,
    ) -> Result<Vec<ArtworkGame>, ArtworkError> {
        let url = self.endpoint(&["search", "autocomplete", query.trim()])?;
        let games: Vec<ArtworkGame> = self.get(url, key).await?;

        Ok(games
            .into_iter()
            .filter(|game| {
                game.id > 0
                    && !game.name.trim().is_empty()
                    && game.name.chars().count() <= 200
                    && !game.name.chars().any(char::is_control)
                    && game.types.len() <= 16
            })
            .take(MAX_SEARCH_RESULTS)
            .collect())
    }

    pub async fn list_artwork(
        &self,
        key: &str,
        game_id: u64,
        category: ArtworkCategory,
    ) -> Result<Vec<ArtworkAsset>, ArtworkError> {
        if game_id == 0 {
            return Err(ArtworkError::InvalidRequest(
                "Choose a SteamGridDB match before loading artwork.".to_owned(),
            ));
        }

        let url = self.endpoint(&[category.endpoint(), "game", &game_id.to_string()])?;
        let mut query = vec![
            ("types", "static"),
            ("mimes", category.mimes()),
            ("nsfw", "false"),
            ("humor", "false"),
            ("epilepsy", "false"),
        ];
        if let Some(dimensions) = category.dimensions() {
            query.insert(0, ("dimensions", dimensions));
        }

        let raw: Vec<RawArtworkAsset> = self.get_with_query(url, key, &query).await?;
        let mut seen = HashSet::new();
        let mut assets: Vec<ArtworkAsset> = raw
            .into_iter()
            .filter(|asset| !asset.nsfw && !asset.humor && !asset.epilepsy)
            .filter_map(|asset| asset.into_asset(category))
            .filter(|asset| seen.insert(asset.id))
            .collect();

        assets.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.id.cmp(&right.id))
        });
        assets.truncate(MAX_ARTWORK_RESULTS);
        Ok(assets)
    }

    fn endpoint(&self, segments: &[&str]) -> Result<Url, ArtworkError> {
        let mut url = self.base.clone();
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| ArtworkError::InvalidRequest("The API URL is invalid.".to_owned()))?;
            path.pop_if_empty();
            for segment in segments {
                path.push(segment);
            }
        }
        url.set_query(None);
        url.set_fragment(None);
        Ok(url)
    }

    async fn get<T: DeserializeOwned>(&self, url: Url, key: &str) -> Result<T, ArtworkError> {
        self.get_with_query(url, key, &[]).await
    }

    async fn get_with_query<T: DeserializeOwned>(
        &self,
        url: Url,
        key: &str,
        query: &[(&str, &str)],
    ) -> Result<T, ArtworkError> {
        let response = self
            .http
            .get(url)
            .bearer_auth(key)
            .header(reqwest::header::ACCEPT, "application/json")
            .query(query)
            .send()
            .await
            .map_err(|_| ArtworkError::Network)?;

        let status = response.status();
        let retry_after = retry_after_seconds(&response);
        let body = read_limited_body(response).await?;

        match status {
            StatusCode::OK => parse_envelope(&body),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(ArtworkError::InvalidKey),
            StatusCode::NOT_FOUND => Err(ArtworkError::NotFound),
            StatusCode::TOO_MANY_REQUESTS => Err(ArtworkError::RateLimited {
                retry_after_seconds: retry_after,
            }),
            StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => Err(ArtworkError::Api(
                "The service is temporarily unavailable.".to_owned(),
            )),
            _ => Err(ArtworkError::Api(format!(
                "The request failed with status {}.",
                status.as_u16()
            ))),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    success: bool,
    data: Option<T>,
    #[serde(default)]
    errors: Vec<String>,
}

fn parse_envelope<T: DeserializeOwned>(body: &[u8]) -> Result<T, ArtworkError> {
    let envelope: Envelope<T> =
        serde_json::from_slice(body).map_err(|_| ArtworkError::InvalidResponse)?;

    if !envelope.success {
        let message = envelope
            .errors
            .iter()
            .map(|value| sanitize_message(value))
            .find(|value| !value.is_empty())
            .unwrap_or_else(|| "The request was rejected.".to_owned());
        return Err(ArtworkError::Api(message));
    }

    envelope.data.ok_or(ArtworkError::InvalidResponse)
}

fn sanitize_message(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control())
        .take(200)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn retry_after_seconds(response: &Response) -> Option<u64> {
    response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds <= 86_400)
}

async fn read_limited_body(mut response: Response) -> Result<Vec<u8>, ArtworkError> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(ArtworkError::InvalidResponse);
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| ArtworkError::Network)? {
        if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
            return Err(ArtworkError::InvalidResponse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[derive(Debug, Default, Deserialize)]
struct RawAuthor {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawArtworkAsset {
    id: u64,
    #[serde(default)]
    score: i64,
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    mime: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    thumb: Option<String>,
    #[serde(default)]
    author: Option<RawAuthor>,
    #[serde(default)]
    nsfw: bool,
    #[serde(default)]
    humor: bool,
    #[serde(default)]
    epilepsy: bool,
}

impl RawArtworkAsset {
    fn into_asset(self, category: ArtworkCategory) -> Option<ArtworkAsset> {
        let url = self.url?;
        let thumb_url = self.thumb.unwrap_or_else(|| url.clone());
        let mime = self
            .mime
            .filter(|value| is_supported_mime(value))
            .or_else(|| infer_mime(&url))?;
        // SteamGridDB reports ICO icons without dimensions. Treat them as the
        // 256px icon Steam expects instead of dropping every ICO result.
        let fallback_dimension = (category == ArtworkCategory::Icon).then_some(256);
        let width = self
            .width
            .filter(|value| *value > 0)
            .or(fallback_dimension)?;
        let height = self
            .height
            .filter(|value| *value > 0)
            .or(fallback_dimension)?;

        let asset = ArtworkAsset {
            id: self.id,
            score: self.score,
            style: self.style.unwrap_or_default(),
            width,
            height,
            mime,
            url,
            thumb_url,
            author: self
                .author
                .map(|author| author.name.trim().to_owned())
                .filter(|name| !name.is_empty()),
        };
        validate_asset(&asset).ok()?;
        Some(asset)
    }
}

fn infer_mime(url: &str) -> Option<String> {
    let path = Url::parse(url).ok()?.path().to_ascii_lowercase();
    if path.ends_with(".png") {
        Some("image/png".to_owned())
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        Some("image/jpeg".to_owned())
    } else if path.ends_with(".webp") {
        Some("image/webp".to_owned())
    } else if path.ends_with(".ico") {
        Some("image/x-icon".to_owned())
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
