//! Shared artwork download and validation.
//!
//! Both the live CDP path and the closed-Steam grid writer use the same
//! HTTPS-only downloader, byte and dimension limits, and image conversion so
//! artwork cannot bypass the live path's validation.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use image::{ImageFormat, ImageReader, Limits};
use sha2::{Digest, Sha256};
use url::Url;

use crate::storage::atomic::write_atomic;

pub const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 20_000;
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(25);
pub const ARTWORK_DOWNLOAD_CONCURRENCY: usize = 4;

#[derive(Debug)]
pub struct PreparedImage {
    pub bytes: Vec<u8>,
    pub image_type: &'static str,
}

#[derive(Debug)]
pub struct ImageFailure {
    pub message: String,
    pub not_found: bool,
}

impl ImageFailure {
    pub fn message(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            not_found: false,
        }
    }
}

/// Builds the shared artwork downloader.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(6))
        .timeout(DOWNLOAD_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
        .build()
        .map_err(|_| "Could not prepare the artwork downloader.".to_owned())
}

/// Runs `fetch` for the selected indexes with bounded concurrency and returns
/// results in index order. Completion order never affects the output.
pub async fn prefetch_ordered<T, F, Fut>(
    count: usize,
    indices: &[usize],
    limit: usize,
    fetch: F,
) -> Vec<Option<T>>
where
    F: Fn(usize) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let mut results: Vec<Option<T>> = (0..count).map(|_| None).collect();
    let downloads = stream::iter(indices.iter().copied())
        .map(|index| {
            let future = fetch(index);
            async move { (index, future.await) }
        })
        .buffer_unordered(limit.max(1));

    futures_util::pin_mut!(downloads);
    while let Some((index, value)) = downloads.next().await {
        results[index] = Some(value);
    }
    results
}

/// Downloads an artwork URL into the cache and validates it. Cached bytes are
/// revalidated, so a corrupt cache entry falls back to a fresh download.
pub async fn download_and_prepare(
    client: &reqwest::Client,
    url: &str,
    force_png: bool,
    cache_dir: &Path,
) -> Result<PreparedImage, ImageFailure> {
    let cache_path = prepared_cache_path(cache_dir, url, force_png);
    if let Ok(bytes) = std::fs::read(&cache_path)
        && let Ok(prepared) = prepare_image(bytes, force_png)
    {
        return Ok(prepared);
    }

    let parsed =
        Url::parse(url).map_err(|_| ImageFailure::message("The artwork URL is not valid."))?;
    if parsed.scheme() != "https" {
        return Err(ImageFailure::message("The artwork must use HTTPS."));
    }

    let response = client
        .get(parsed)
        .send()
        .await
        .map_err(|_| ImageFailure::message("Could not download the artwork image."))?;
    if !response.status().is_success() {
        return Err(ImageFailure {
            message: format!(
                "The artwork download failed with status {}.",
                response.status().as_u16()
            ),
            not_found: response.status() == reqwest::StatusCode::NOT_FOUND,
        });
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_IMAGE_BYTES)
    {
        return Err(ImageFailure::message(
            "The artwork image is larger than DeckLink accepts.",
        ));
    }

    let mut bytes = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| ImageFailure::message("Could not read the artwork image."))?
    {
        if bytes.len() + chunk.len() > MAX_IMAGE_BYTES as usize {
            return Err(ImageFailure::message(
                "The artwork image is larger than DeckLink accepts.",
            ));
        }
        bytes.extend_from_slice(&chunk);
    }

    let prepared = prepare_image(bytes, force_png).map_err(ImageFailure::message)?;
    let _ = write_atomic(&cache_path, &prepared.bytes);
    Ok(prepared)
}

pub fn prepared_cache_path(cache_dir: &Path, url: &str, force_png: bool) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hasher.update([u8::from(force_png)]);
    cache_dir.join(format!("{}.img", hex::encode(hasher.finalize())))
}

/// Decodes and re-encodes artwork with the same dimension limits as the live
/// path. Icons and any WebP/ICO input are converted to PNG.
pub fn prepare_image(bytes: Vec<u8>, force_png: bool) -> Result<PreparedImage, String> {
    let mut reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|_| "The artwork image format could not be read.".to_owned())?;
    let format = reader
        .format()
        .ok_or_else(|| "The artwork image format is not supported.".to_owned())?;

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);

    let image = reader
        .decode()
        .map_err(|_| "The artwork image is corrupt or too large.".to_owned())?;
    if image.width() == 0
        || image.height() == 0
        || image.width() > MAX_IMAGE_DIMENSION
        || image.height() > MAX_IMAGE_DIMENSION
    {
        return Err("The artwork image has invalid dimensions.".to_owned());
    }

    match format {
        ImageFormat::Png if !force_png => Ok(PreparedImage {
            bytes,
            image_type: "png",
        }),
        ImageFormat::Jpeg if !force_png => Ok(PreparedImage {
            bytes,
            image_type: "jpg",
        }),
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Ico => {
            let mut output = Cursor::new(Vec::new());
            image
                .write_to(&mut output, ImageFormat::Png)
                .map_err(|_| "The artwork image could not be converted.".to_owned())?;
            let converted = output.into_inner();
            if converted.len() > MAX_IMAGE_BYTES as usize {
                return Err(
                    "The converted artwork image is larger than DeckLink accepts.".to_owned(),
                );
            }
            Ok(PreparedImage {
                bytes: converted,
                image_type: "png",
            })
        }
        _ => Err("The artwork image format is not supported.".to_owned()),
    }
}
