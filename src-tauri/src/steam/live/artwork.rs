//! Download, validate and apply saved artwork to a live non-Steam shortcut.
//!
//! Steam owns the write path: images are sent as base64 through
//! `SetCustomArtworkForApp` after the shortcut exists. The icon is converted to
//! PNG, written to DeckLink's app data directory and attached with
//! `SetShortcutIcon`.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use futures_util::stream::{self, StreamExt};
use image::{ImageFormat, ImageReader, Limits};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use url::Url;

use crate::artwork::model::{ArtworkCategory, CandidateArtwork, validate_asset_for_provider};
use crate::storage::atomic::write_atomic;

use super::connection;
use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::models::{LiveArtworkFailure, LiveArtworkResult};
use super::protocol::js_string;
use super::shortcuts;

const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 20_000;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(25);
const APPLY_TIMEOUT: Duration = Duration::from_secs(35);
const VERIFY_TIMEOUT: Duration = Duration::from_secs(10);
const VERIFY_ATTEMPTS: usize = 12;
const VERIFY_DELAY: Duration = Duration::from_millis(250);
const ARTWORK_DOWNLOAD_CONCURRENCY: usize = 4;

#[derive(Debug)]
struct PreparedImage {
    bytes: Vec<u8>,
    image_type: &'static str,
}

#[derive(Debug)]
struct ImageFailure {
    message: String,
    not_found: bool,
}

impl ImageFailure {
    fn message(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            not_found: false,
        }
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ArtworkUrls {
    #[serde(default)]
    available: bool,
    #[serde(default)]
    portrait: Vec<String>,
    #[serde(default)]
    landscape: Vec<String>,
    #[serde(default)]
    hero: Vec<String>,
    #[serde(default)]
    logo: Vec<String>,
}

pub async fn apply(
    target: &CdpTarget,
    app_id: u32,
    artwork: &CandidateArtwork,
    icon_dir: &Path,
    cache_dir: &Path,
) -> Result<LiveArtworkResult, LiveError> {
    if app_id == 0 {
        return Err(LiveError::invalid_request("Choose a non-Steam shortcut."));
    }
    shortcuts::read_one(target, app_id).await?.ok_or_else(|| {
        LiveError::new(
            "steam_shortcut_missing",
            "That non-Steam shortcut is no longer in Steam. Refresh the live list.",
            true,
        )
    })?;

    let client = reqwest::Client::builder()
        .user_agent(format!("DeckLink/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(6))
        .timeout(DOWNLOAD_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
        .build()
        .map_err(|_| {
            LiveError::new(
                "steam_artwork_download_unavailable",
                "Could not prepare the artwork downloader.",
                true,
            )
        })?;

    let mut applied = Vec::new();
    let mut failed = Vec::new();
    let mut warnings = Vec::new();
    let mut expected = 0_usize;
    let mut applied_choices = 0_usize;
    let mut stale_metadata = false;

    // Independent downloads are prefetched together, but the Steam writes and
    // verification below stay in the original serial choice order.
    let mut downloadable = Vec::new();
    for (index, choice) in artwork.choices.iter().enumerate() {
        expected += 1;
        if let Err(message) = validate_asset_for_provider(&choice.asset, artwork.provider) {
            failed.push(failure(choice.category, message));
            continue;
        }
        downloadable.push(index);
    }

    let prefetched = prefetch_ordered(
        artwork.choices.len(),
        &downloadable,
        ARTWORK_DOWNLOAD_CONCURRENCY,
        |index| {
            let choice = &artwork.choices[index];
            download_and_prepare(
                &client,
                &choice.asset.url,
                choice.category == ArtworkCategory::Icon,
                cache_dir,
            )
        },
    )
    .await;

    for (choice, prepared) in artwork.choices.iter().zip(prefetched) {
        let Some(prepared) = prepared else {
            continue;
        };

        if choice.category == ArtworkCategory::Icon {
            match prepared {
                Ok(image) => match set_icon(target, app_id, &image.bytes, icon_dir).await {
                    Ok(()) => {
                        applied.push(choice.category.label().to_owned());
                        applied_choices += 1;
                        warnings.push(
                            "Steam may need a library refresh or restart to show the new icon."
                                .to_owned(),
                        );
                    }
                    Err(message) => failed.push(failure(choice.category, message)),
                },
                Err(error) => {
                    stale_metadata |= error.not_found;
                    failed.push(failure(choice.category, error.message));
                }
            }
            continue;
        }

        let prepared = match prepared {
            Ok(image) => image,
            Err(error) => {
                stale_metadata |= error.not_found;
                failed.push(failure(choice.category, error.message));
                continue;
            }
        };

        if let Err(message) = apply_slot(target, app_id, choice.category, &prepared).await {
            failed.push(failure(choice.category, message));
            continue;
        }

        match verify_slot(target, app_id, choice.category).await {
            Ok(Some(true)) => {
                applied.push(choice.category.label().to_owned());
                applied_choices += 1;
            }
            Ok(Some(false)) => failed.push(failure(
                choice.category,
                "Steam accepted the image but did not report it back.",
            )),
            Ok(None) => {
                applied.push(choice.category.label().to_owned());
                applied_choices += 1;
                warnings.push(
                    "This Steam client does not expose custom-artwork read-back; the image may appear after a refresh."
                        .to_owned(),
                );
            }
            Err(error) => {
                applied.push(choice.category.label().to_owned());
                applied_choices += 1;
                warnings.push(error.message);
            }
        }
    }

    let verified = expected > 0 && failed.is_empty() && applied_choices == expected;

    Ok(LiveArtworkResult {
        app_id,
        applied,
        failed,
        verified,
        stale_metadata,
        warnings,
    })
}

fn failure(category: ArtworkCategory, message: impl Into<String>) -> LiveArtworkFailure {
    LiveArtworkFailure {
        category: category.label().to_owned(),
        message: message.into(),
    }
}

/// Runs `fetch` for the selected indexes with bounded concurrency and returns
/// results in index order. Completion order never affects the output.
async fn prefetch_ordered<T, F, Fut>(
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

async fn download_and_prepare(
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

fn prepared_cache_path(cache_dir: &Path, url: &str, force_png: bool) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hasher.update([u8::from(force_png)]);
    cache_dir.join(format!("{}.img", hex::encode(hasher.finalize())))
}

fn prepare_image(bytes: Vec<u8>, force_png: bool) -> Result<PreparedImage, String> {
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

async fn apply_slot(
    target: &CdpTarget,
    app_id: u32,
    category: ArtworkCategory,
    image: &PreparedImage,
) -> Result<(), String> {
    let asset_type = match category {
        ArtworkCategory::Portrait => 0,
        ArtworkCategory::Hero => 1,
        ArtworkCategory::Logo => 2,
        ArtworkCategory::Landscape => 3,
        ArtworkCategory::Icon => return Err("The icon is not a library-art slot.".to_owned()),
    };
    let base64 = base64::engine::general_purpose::STANDARD.encode(&image.bytes);

    let mut script = format!(
        "(async () => {{\n  const appId = {app_id};\n  const assetType = {asset_type};\n  const imageType = "
    );
    script.push_str(&js_string(image.image_type).map_err(|error| error.message)?);
    script.push_str(";\n  const data = ");
    script.push_str(&js_string(&base64).map_err(|error| error.message)?);
    script.push_str(APPLY_SLOT_BODY);
    let value = connection::evaluate(target, &script, APPLY_TIMEOUT)
        .await
        .map_err(|error| error.message)?;
    if value.as_bool() != Some(true) {
        return Err("Steam did not confirm the artwork write.".to_owned());
    }
    Ok(())
}

async fn set_icon(
    target: &CdpTarget,
    app_id: u32,
    bytes: &[u8],
    icon_dir: &Path,
) -> Result<(), String> {
    let path = icon_dir.join(format!("{app_id}.png"));
    write_atomic(&path, bytes)
        .map_err(|error| format!("Could not save the shortcut icon: {error}"))?;
    let path = path
        .to_str()
        .ok_or_else(|| "The shortcut icon path is not valid UTF-8.".to_owned())?;
    let mut script = format!("(async () => {{\n  const appId = {app_id};\n  const iconPath = ");
    script.push_str(&js_string(path).map_err(|error| error.message)?);
    script
        .push_str(";\n  SteamClient.Apps.SetShortcutIcon(appId, iconPath);\n  return true;\n})()");
    let value = connection::evaluate(target, &script, APPLY_TIMEOUT)
        .await
        .map_err(|error| error.message)?;
    if value.as_bool() != Some(true) {
        return Err("Steam did not confirm the icon write.".to_owned());
    }
    Ok(())
}

async fn verify_slot(
    target: &CdpTarget,
    app_id: u32,
    category: ArtworkCategory,
) -> Result<Option<bool>, LiveError> {
    let script = format!(
        r#"(async () => {{
  const appId = {app_id};
  const overview = appStore.GetAppOverviewByAppID(appId);
  if (!overview) return {{ available: false }};
  const read = (name) => {{
    try {{
      const fn = appStore[name];
      if (typeof fn !== "function") return null;
      const values = fn.call(appStore, overview);
      return Array.isArray(values) ? values.filter((value) => typeof value === "string" && value.length > 0) : [];
    }} catch (_) {{
      return null;
    }}
  }};
  const portrait = read("GetCustomVerticalCapsuleURLs");
  const landscape = read("GetCustomLandcapeImageURLs");
  const hero = read("GetCustomHeroImageURLs");
  const logo = read("GetCustomLogoImageURLs");
  return {{
    available: portrait !== null || landscape !== null || hero !== null || logo !== null,
    portrait: portrait ?? [],
    landscape: landscape ?? [],
    hero: hero ?? [],
    logo: logo ?? []
  }};
}})()"#
    );

    let mut session = connection::Session::open(target).await?;
    for attempt in 0..VERIFY_ATTEMPTS {
        if attempt > 0 {
            tokio::time::sleep(VERIFY_DELAY).await;
        }
        let value = session.evaluate(&script, VERIFY_TIMEOUT).await?;
        let last: ArtworkUrls = serde_json::from_value(value).map_err(|error| {
            LiveError::invalid_response(format!(
                "Steam returned an unexpected artwork response: {error}"
            ))
        })?;
        if !last.available {
            return Ok(None);
        }
        let urls = match category {
            ArtworkCategory::Portrait => &last.portrait,
            ArtworkCategory::Landscape => &last.landscape,
            ArtworkCategory::Hero => &last.hero,
            ArtworkCategory::Logo => &last.logo,
            ArtworkCategory::Icon => return Ok(None),
        };
        if !urls.is_empty() {
            return Ok(Some(true));
        }
    }

    Ok(Some(false))
}

const APPLY_SLOT_BODY: &str = r#";
  await SteamClient.Apps.ClearCustomArtworkForApp(appId, assetType);
  await new Promise((resolve) => setTimeout(resolve, 500));
  await SteamClient.Apps.SetCustomArtworkForApp(appId, data, imageType, assetType);
  if (assetType === 2) {
    try {
      const overview = appStore.GetAppOverviewByAppID(appId);
      const details = window.appDetailsStore;
      if (overview && details?.GetCustomLogoPosition && details?.SaveCustomLogoPosition) {
        if (!details.GetCustomLogoPosition(overview)) {
          details.SaveCustomLogoPosition(overview, {
            pinnedPosition: "BottomLeft",
            nWidthPct: 50,
            nHeightPct: 50
          });
        }
      }
    } catch (_) {}
  }
  return true;
})()"#;

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[tokio::test]
    async fn prefetch_preserves_index_order_and_bounds_concurrency() {
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let results = prefetch_ordered(5, &[4, 0, 3, 1], 2, |index| {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            async move {
                let running = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(running, Ordering::SeqCst);
                // Earlier indexes finish first, so the output order cannot be
                // explained by completion order alone.
                tokio::time::sleep(Duration::from_millis(10 * (5 - index) as u64)).await;
                active.fetch_sub(1, Ordering::SeqCst);
                format!("value-{index}")
            }
        })
        .await;

        assert_eq!(peak.load(Ordering::SeqCst), 2);
        assert_eq!(results[0].as_deref(), Some("value-0"));
        assert_eq!(results[1].as_deref(), Some("value-1"));
        assert!(results[2].is_none());
        assert_eq!(results[3].as_deref(), Some("value-3"));
        assert_eq!(results[4].as_deref(), Some("value-4"));
    }

    #[tokio::test]
    async fn prefetch_treats_a_zero_limit_as_one() {
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let _ = prefetch_ordered(2, &[0, 1], 0, |index| {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            async move {
                let running = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(running, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(5)).await;
                active.fetch_sub(1, Ordering::SeqCst);
                index
            }
        })
        .await;

        assert_eq!(peak.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn rejects_non_image_bytes() {
        let error = prepare_image(b"not an image".to_vec(), false).expect_err("invalid image");
        assert!(error.contains("format"));
    }

    #[test]
    fn keeps_png_bytes_and_detects_the_image_type() {
        let mut bytes = Vec::new();
        {
            let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
            image
                .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
                .expect("png");
        }

        let prepared = prepare_image(bytes.clone(), false).expect("prepared");
        assert_eq!(prepared.image_type, "png");
        assert_eq!(prepared.bytes, bytes);
    }

    #[test]
    fn caches_prepared_images_by_url_and_conversion() {
        let directory = tempfile::TempDir::new().expect("temp directory");
        let original = prepared_cache_path(directory.path(), "https://example.test/a.jpg", false);
        let converted = prepared_cache_path(directory.path(), "https://example.test/a.jpg", true);
        let other = prepared_cache_path(directory.path(), "https://example.test/b.jpg", false);

        assert_ne!(original, converted);
        assert_ne!(original, other);
        assert_eq!(original.parent(), Some(directory.path()));
    }

    #[test]
    fn forces_icons_to_png() {
        let mut bytes = Vec::new();
        {
            let image = image::RgbImage::from_pixel(2, 2, image::Rgb([10, 20, 30]));
            image
                .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
                .expect("jpeg");
        }

        let prepared = prepare_image(bytes, true).expect("prepared");
        assert_eq!(prepared.image_type, "png");
        assert!(prepared.bytes.starts_with(b"\x89PNG"));
    }
}
