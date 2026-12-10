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
                    record_prepare_failure(
                        choice.category,
                        error,
                        &mut stale_metadata,
                        &mut failed,
                    );
                }
            }
            continue;
        }

        let prepared = match prepared {
            Ok(image) => image,
            Err(error) => {
                record_prepare_failure(choice.category, error, &mut stale_metadata, &mut failed);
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

    let verified = verification_summary(expected, applied_choices, &failed);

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

/// Records a failed download or preparation, including the 404 signal the
/// caller uses to refresh stale Steam Store metadata and retry once.
fn record_prepare_failure(
    category: ArtworkCategory,
    error: ImageFailure,
    stale_metadata: &mut bool,
    failed: &mut Vec<LiveArtworkFailure>,
) {
    *stale_metadata |= error.not_found;
    failed.push(failure(category, error.message));
}

/// Artwork is verified only when every requested category was applied and no
/// suspicious metadata, write or read-back failure was reported.
fn verification_summary(
    expected: usize,
    applied_choices: usize,
    failed: &[LiveArtworkFailure],
) -> bool {
    expected > 0 && failed.is_empty() && applied_choices == expected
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
    use std::collections::VecDeque;
    use std::fs;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Mutex, PoisonError};

    use serde_json::{Value, json};

    use super::*;
    use crate::artwork::model::{ArtworkAsset, ArtworkChoice, ArtworkGame, ArtworkProvider};
    use crate::steam::live::test_support::{next_request_id, respond_value, target_with_server};

    fn asset(url: &str) -> ArtworkAsset {
        ArtworkAsset {
            id: 1,
            score: 0,
            style: String::new(),
            width: 600,
            height: 900,
            mime: "image/png".to_owned(),
            url: url.to_owned(),
            thumb_url: url.to_owned(),
            author: None,
        }
    }

    fn choice(category: ArtworkCategory, url: &str) -> ArtworkChoice {
        ArtworkChoice {
            category,
            asset: asset(url),
        }
    }

    fn candidate(choices: Vec<ArtworkChoice>) -> CandidateArtwork {
        CandidateArtwork {
            candidate_id: "candidate-1".to_owned(),
            provider: ArtworkProvider::SteamGridDb,
            game: ArtworkGame {
                id: 1,
                name: "Game".to_owned(),
                release_date: None,
                types: Vec::new(),
                verified: false,
            },
            choices,
        }
    }

    fn png_bytes() -> Vec<u8> {
        let mut bytes = Vec::new();
        image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("png");
        bytes
    }

    fn cache_png(cache_dir: &Path, url: &str, force_png: bool) {
        fs::write(prepared_cache_path(cache_dir, url, force_png), png_bytes())
            .expect("cached image");
    }

    fn read_one_payload() -> Value {
        json!({
            "found": true,
            "appName": "Game",
            "exe": "\"/games/game\"",
            "startDir": "/games",
            "launchOptions": "",
            "shortcutPath": ""
        })
    }

    fn verify_payload(category: ArtworkCategory, url: &str) -> Value {
        let mut value = json!({
            "available": true,
            "portrait": [],
            "landscape": [],
            "hero": [],
            "logo": []
        });
        let key = match category {
            ArtworkCategory::Portrait => "portrait",
            ArtworkCategory::Landscape => "landscape",
            ArtworkCategory::Hero => "hero",
            ArtworkCategory::Logo => "logo",
            ArtworkCategory::Icon => "portrait",
        };
        value[key] = json!([url]);
        value
    }

    fn verify_empty_payload() -> Value {
        json!({
            "available": true,
            "portrait": [],
            "landscape": [],
            "hero": [],
            "logo": []
        })
    }

    async fn serve_sequence(
        values: Vec<Value>,
    ) -> (CdpTarget, tokio::task::JoinHandle<()>, Arc<AtomicUsize>) {
        let queue = Arc::new(Mutex::new(VecDeque::from(values)));
        let calls = Arc::new(AtomicUsize::new(0));
        let (target, join) = target_with_server({
            let queue = Arc::clone(&queue);
            let calls = Arc::clone(&calls);
            move |mut socket| {
                let queue = Arc::clone(&queue);
                let calls = Arc::clone(&calls);
                async move {
                    while let Some(id) = next_request_id(&mut socket).await {
                        calls.fetch_add(1, Ordering::SeqCst);
                        let value = queue
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .pop_front()
                            .expect("mock response");
                        respond_value(&mut socket, id, value).await;
                    }
                }
            }
        })
        .await;
        (target, join, calls)
    }

    #[tokio::test]
    async fn apply_reports_partial_categories_and_verification_failures() {
        let cache = tempfile::TempDir::new().expect("cache");
        let icons = tempfile::TempDir::new().expect("icons");
        let portrait = "https://cdn2.steamgriddb.com/grid/portrait.png";
        let hero = "https://cdn2.steamgriddb.com/hero/hero.png";
        let logo = "https://cdn2.steamgriddb.com/logo/logo.png";
        let icon = "https://cdn2.steamgriddb.com/icon/icon.png";
        for (url, force_png) in [
            (portrait, false),
            (hero, false),
            (logo, false),
            (icon, true),
        ] {
            cache_png(cache.path(), url, force_png);
        }
        let artwork = candidate(vec![
            choice(ArtworkCategory::Portrait, portrait),
            choice(ArtworkCategory::Hero, hero),
            choice(ArtworkCategory::Logo, logo),
            choice(ArtworkCategory::Icon, icon),
        ]);
        let (target, join, _calls) = serve_sequence(vec![
            read_one_payload(),
            json!(true),
            verify_payload(ArtworkCategory::Portrait, portrait),
            json!(false),
            json!(true),
            json!({"available": false}),
            json!(true),
        ])
        .await;

        let result = apply(&target, 7, &artwork, icons.path(), cache.path())
            .await
            .expect("apply");

        assert_eq!(result.applied, vec!["Portrait", "Logo", "Icon"]);
        assert_eq!(result.failed.len(), 1);
        assert_eq!(result.failed[0].category, "Hero");
        assert_eq!(
            result.failed[0].message,
            "Steam did not confirm the artwork write."
        );
        assert!(!result.verified);
        assert!(!result.stale_metadata);
        assert_eq!(result.warnings.len(), 2);
        join.abort();
    }

    #[tokio::test]
    async fn apply_fails_when_a_category_never_reads_back() {
        let cache = tempfile::TempDir::new().expect("cache");
        let icons = tempfile::TempDir::new().expect("icons");
        let portrait = "https://cdn2.steamgriddb.com/grid/portrait.png";
        cache_png(cache.path(), portrait, false);
        let artwork = candidate(vec![choice(ArtworkCategory::Portrait, portrait)]);
        let mut values = vec![read_one_payload(), json!(true)];
        values.extend((0..12).map(|_| verify_empty_payload()));
        let (target, join, calls) = serve_sequence(values).await;

        let result = apply(&target, 7, &artwork, icons.path(), cache.path())
            .await
            .expect("apply");

        assert!(result.applied.is_empty());
        assert_eq!(result.failed.len(), 1);
        assert_eq!(
            result.failed[0].message,
            "Steam accepted the image but did not report it back."
        );
        assert!(!result.verified);
        assert_eq!(calls.load(Ordering::SeqCst), 14);
        join.abort();
    }

    #[test]
    fn records_a_missing_image_as_stale_metadata() {
        let mut stale_metadata = false;
        let mut failed = Vec::new();
        record_prepare_failure(
            ArtworkCategory::Hero,
            ImageFailure {
                message: "The artwork download failed with status 404.".to_owned(),
                not_found: true,
            },
            &mut stale_metadata,
            &mut failed,
        );
        assert!(stale_metadata);
        assert_eq!(failed[0].category, "Hero");

        let mut stale_metadata = false;
        let mut failed = Vec::new();
        record_prepare_failure(
            ArtworkCategory::Logo,
            ImageFailure::message("The artwork image is corrupt."),
            &mut stale_metadata,
            &mut failed,
        );
        assert!(!stale_metadata);
        assert_eq!(failed[0].category, "Logo");
    }

    #[test]
    fn verification_requires_every_expected_category() {
        let failure = LiveArtworkFailure {
            category: "Hero".to_owned(),
            message: "missing".to_owned(),
        };

        assert!(verification_summary(2, 2, &[]));
        assert!(!verification_summary(0, 0, &[]));
        assert!(!verification_summary(3, 2, &[]));
        assert!(!verification_summary(1, 1, &[failure]));
    }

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
