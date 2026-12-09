//! Bounded download and verification of the published catalog snapshot.

use std::time::Duration;

use reqwest::{StatusCode, redirect};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

use super::format::{
    CatalogFormatError, CatalogGame, MAX_DELTA_BYTES, MAX_GAMES, decompress_bounded, parse_delta,
};

pub const CATALOG_BASE_URL: &str = "https://eioo.github.io/decklink/";
const MANIFEST_FILE: &str = "manifest.json";
const SNAPSHOT_FILE: &str = "games.delta.txt.br";
const SCHEMA_VERSION: u32 = 1;
const FORMAT: &str = "steam-appid-delta-text-v1";
const COMPRESSION: &str = "brotli";
const MAX_MANIFEST_BYTES: usize = 32 * 1024;
const MAX_COMPRESSED_BYTES: u64 = 16 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub schema_version: u32,
    pub format: String,
    pub compression: String,
    pub generated_at: String,
    pub count: usize,
    pub file: String,
    pub compressed_bytes: u64,
    pub delta_bytes: usize,
    pub compressed_sha256: String,
    pub delta_sha256: String,
}

impl Manifest {
    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.schema_version != SCHEMA_VERSION
            || self.format != FORMAT
            || self.compression != COMPRESSION
            || self.file != SNAPSHOT_FILE
        {
            return Err(CatalogError::Invalid(
                "The catalog manifest uses an unsupported format.",
            ));
        }
        if self.generated_at.is_empty()
            || self.generated_at.chars().count() > 64
            || self.generated_at.chars().any(char::is_control)
        {
            return Err(CatalogError::Invalid(
                "The catalog manifest has an invalid generation time.",
            ));
        }
        if self.count == 0 || self.count > MAX_GAMES {
            return Err(CatalogError::Invalid(
                "The catalog manifest declares an invalid game count.",
            ));
        }
        if self.compressed_bytes == 0
            || self.compressed_bytes > MAX_COMPRESSED_BYTES
            || self.delta_bytes == 0
            || self.delta_bytes > MAX_DELTA_BYTES
        {
            return Err(CatalogError::Invalid(
                "The catalog manifest declares an invalid snapshot size.",
            ));
        }
        if !is_sha256(&self.compressed_sha256) || !is_sha256(&self.delta_sha256) {
            return Err(CatalogError::Invalid(
                "The catalog manifest has an invalid checksum.",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum CatalogError {
    Network,
    Invalid(&'static str),
    Format(CatalogFormatError),
    Io(String),
}

impl std::fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network => write!(
                formatter,
                "Could not reach the Steam catalog. Check your network connection and retry."
            ),
            Self::Invalid(message) => formatter.write_str(message),
            Self::Format(error) => write!(formatter, "{error}"),
            Self::Io(message) => write!(formatter, "Local catalog storage failed: {message}"),
        }
    }
}

impl std::error::Error for CatalogError {}

impl From<CatalogFormatError> for CatalogError {
    fn from(value: CatalogFormatError) -> Self {
        Self::Format(value)
    }
}

pub struct CatalogClient {
    http: reqwest::Client,
    base: Url,
}

impl CatalogClient {
    pub fn production() -> Result<Self, CatalogError> {
        let base = Url::parse(CATALOG_BASE_URL)
            .map_err(|_| CatalogError::Invalid("The catalog base URL is invalid."))?;
        Self::build(base, true)
    }

    #[cfg(test)]
    pub fn for_test(base: Url) -> Self {
        Self::build(base, false).expect("test HTTP client")
    }

    fn build(base: Url, https_only: bool) -> Result<Self, CatalogError> {
        let http = reqwest::Client::builder()
            .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(redirect::Policy::none())
            .https_only(https_only)
            .build()
            .map_err(|_| CatalogError::Network)?;
        Ok(Self { http, base })
    }

    pub async fn fetch_manifest(&self) -> Result<(Manifest, Vec<u8>), CatalogError> {
        let url = self
            .base
            .join(MANIFEST_FILE)
            .map_err(|_| CatalogError::Invalid("The catalog manifest URL is invalid."))?;
        let response = self
            .http
            .get(url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|_| CatalogError::Network)?;
        let status = response.status();
        reject_encoded_transport(&response)?;
        let body = read_limited_body(response, MAX_MANIFEST_BYTES).await?;
        if status != StatusCode::OK {
            return Err(CatalogError::Invalid(
                "The catalog manifest is not available yet.",
            ));
        }
        let manifest: Manifest = serde_json::from_slice(&body)
            .map_err(|_| CatalogError::Invalid("The catalog manifest is malformed."))?;
        manifest.validate()?;
        Ok((manifest, body))
    }

    pub async fn fetch_snapshot<F>(
        &self,
        manifest: &Manifest,
        mut progress: F,
    ) -> Result<Vec<u8>, CatalogError>
    where
        F: FnMut(u64, Option<u64>) + Send,
    {
        let mut url = self
            .base
            .join(&manifest.file)
            .map_err(|_| CatalogError::Invalid("The catalog snapshot URL is invalid."))?;
        url.query_pairs_mut()
            .append_pair("v", &manifest.delta_sha256);
        let response = self
            .http
            .get(url)
            .header(reqwest::header::ACCEPT_ENCODING, "identity")
            .send()
            .await
            .map_err(|_| CatalogError::Network)?;
        let status = response.status();
        reject_encoded_transport(&response)?;
        if status != StatusCode::OK {
            return Err(CatalogError::Invalid(
                "The catalog snapshot is not available yet.",
            ));
        }
        progress(0, Some(manifest.compressed_bytes));
        let bytes = read_limited_stream(
            response,
            manifest.compressed_bytes,
            MAX_COMPRESSED_BYTES,
            &mut progress,
        )
        .await?;
        if bytes.len() as u64 != manifest.compressed_bytes {
            return Err(CatalogError::Invalid(
                "The catalog snapshot has an unexpected size.",
            ));
        }
        progress(bytes.len() as u64, Some(manifest.compressed_bytes));
        Ok(bytes)
    }
}

pub fn verify_snapshot(
    manifest: &Manifest,
    compressed: &[u8],
) -> Result<Vec<CatalogGame>, CatalogError> {
    manifest.validate()?;
    if compressed.len() as u64 != manifest.compressed_bytes {
        return Err(CatalogError::Invalid(
            "The catalog snapshot has an unexpected size.",
        ));
    }
    if sha256_hex(compressed) != manifest.compressed_sha256 {
        return Err(CatalogError::Invalid(
            "The catalog snapshot checksum does not match the manifest.",
        ));
    }
    let delta = decompress_bounded(compressed, manifest.delta_bytes)?;
    if sha256_hex(&delta) != manifest.delta_sha256 {
        return Err(CatalogError::Invalid(
            "The decompressed catalog checksum does not match the manifest.",
        ));
    }
    Ok(parse_delta(&delta, manifest.count)?)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn reject_encoded_transport(response: &reqwest::Response) -> Result<(), CatalogError> {
    if response
        .headers()
        .get(reqwest::header::CONTENT_ENCODING)
        .is_some_and(|value| value.as_bytes() != b"identity")
    {
        return Err(CatalogError::Invalid(
            "The catalog server applied an unexpected transport encoding.",
        ));
    }
    Ok(())
}

async fn read_limited_body(
    mut response: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, CatalogError> {
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(CatalogError::Invalid(
            "The catalog response exceeds the size limit.",
        ));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| CatalogError::Network)? {
        if body.len() + chunk.len() > max_bytes {
            return Err(CatalogError::Invalid(
                "The catalog response exceeds the size limit.",
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

async fn read_limited_stream<F>(
    mut response: reqwest::Response,
    declared_bytes: u64,
    max_bytes: u64,
    progress: &mut F,
) -> Result<Vec<u8>, CatalogError>
where
    F: FnMut(u64, Option<u64>),
{
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes)
    {
        return Err(CatalogError::Invalid(
            "The catalog snapshot exceeds the size limit.",
        ));
    }
    let mut body = Vec::with_capacity(declared_bytes.min(max_bytes) as usize);
    while let Some(chunk) = response.chunk().await.map_err(|_| CatalogError::Network)? {
        if body.len() as u64 + chunk.len() as u64 > max_bytes {
            return Err(CatalogError::Invalid(
                "The catalog snapshot exceeds the size limit.",
            ));
        }
        body.extend_from_slice(&chunk);
        progress(body.len() as u64, Some(declared_bytes));
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn compressed(delta: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut output = Vec::new();
        {
            let mut writer = brotli::CompressorWriter::new(&mut output, 4096, 5, 22);
            writer.write_all(delta).expect("compress");
        }
        output
    }

    fn manifest_for(delta: &[u8], compressed: &[u8]) -> Manifest {
        Manifest {
            schema_version: 1,
            format: FORMAT.to_owned(),
            compression: COMPRESSION.to_owned(),
            generated_at: "2026-12-09T03:23:00Z".to_owned(),
            count: 2,
            file: SNAPSHOT_FILE.to_owned(),
            compressed_bytes: compressed.len() as u64,
            delta_bytes: delta.len(),
            compressed_sha256: sha256_hex(compressed),
            delta_sha256: sha256_hex(delta),
        }
    }

    #[test]
    fn verifies_hashes_sizes_and_delta_rows() {
        let delta = b"10:Ember-Ridge\n10:Sunken Bastion Classic\n";
        let compressed = compressed(delta);
        let manifest = manifest_for(delta, &compressed);
        let games = verify_snapshot(&manifest, &compressed).expect("valid snapshot");
        assert_eq!(games.len(), 2);
        assert_eq!(games[1].app_id, 20);

        let mut corrupt = compressed.clone();
        corrupt[0] ^= 1;
        assert!(verify_snapshot(&manifest, &corrupt).is_err());
    }

    #[tokio::test]
    #[ignore = "requires the published GitHub Pages catalog"]
    async fn downloads_the_published_catalog() {
        let client = CatalogClient::production().expect("production client");
        let (manifest, _) = client.fetch_manifest().await.expect("manifest");
        let compressed = client
            .fetch_snapshot(&manifest, |_, _| {})
            .await
            .expect("snapshot");
        let games = verify_snapshot(&manifest, &compressed).expect("verified catalog");
        assert_eq!(games.len(), manifest.count);
        assert!(games.len() > 100_000);

        let index = super::super::matcher::CatalogIndex::new(games);
        assert!(matches!(
            index.resolve("Aster"),
            super::super::matcher::SteamResolution::Matched { .. }
        ));
    }

    #[tokio::test]
    async fn downloads_with_a_bounded_stream_and_reports_progress() {
        let delta = b"1:Game\n";
        let compressed = compressed(delta);
        let manifest = manifest_for(delta, &compressed);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/manifest.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "schemaVersion": 1,
                "format": FORMAT,
                "compression": COMPRESSION,
                "generatedAt": "2026-12-09T03:23:00Z",
                "count": 1,
                "file": SNAPSHOT_FILE,
                "compressedBytes": compressed.len(),
                "deltaBytes": delta.len(),
                "compressedSha256": sha256_hex(&compressed),
                "deltaSha256": sha256_hex(delta)
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/{SNAPSHOT_FILE}")))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(compressed.clone()))
            .mount(&server)
            .await;
        let client =
            CatalogClient::for_test(Url::parse(&format!("{}/", server.uri())).expect("base URL"));

        let (downloaded_manifest, _) = client.fetch_manifest().await.expect("manifest");
        let mut progress = Vec::new();
        let body = client
            .fetch_snapshot(&downloaded_manifest, |received, total| {
                progress.push((received, total));
            })
            .await
            .expect("snapshot");
        assert_eq!(body, compressed);
        assert!(progress.len() >= 2);
        assert!(
            verify_snapshot(&downloaded_manifest, &body)
                .expect("verified")
                .len()
                == 1
        );
        assert!(manifest.compressed_bytes > 0);
    }
}
