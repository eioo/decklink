//! Write saved artwork into a closed Steam account's `config/grid` folder.
//!
//! Steam stores non-Steam artwork as files named from the unsigned shortcut
//! AppID. The writer uses the same validated downloader as the live path,
//! writes each slot atomically, and points the shortcut icon at the generated
//! file. It must only run while Steam is closed.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::artwork::model::{ArtworkCategory, CandidateArtwork, validate_asset_for_provider};
use crate::steam::artwork_image::{
    ARTWORK_DOWNLOAD_CONCURRENCY, ImageFailure, PreparedImage, download_and_prepare,
    prefetch_ordered,
};
use crate::steam::live::models::LiveArtworkFailure;
use crate::storage::atomic::write_atomic;

const GRID_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "ico"];
const DEFAULT_LOGO_POSITION: &str = r#"{
	"nVersion": 1,
	"logoPosition": {
		"pinnedPosition": "BottomLeft",
		"nWidthPct": 50,
		"nHeightPct": 50,
		"nVersion": 1
	}
}"#;

#[derive(Debug)]
pub struct PreparedChoice {
    pub category: ArtworkCategory,
    pub image: PreparedImage,
}

#[derive(Debug, Default)]
pub struct PreparedOfflineArtwork {
    pub choices: Vec<PreparedChoice>,
    pub failed: Vec<LiveArtworkFailure>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineArtworkOutcome {
    pub app_id: u32,
    pub applied: Vec<String>,
    pub failed: Vec<LiveArtworkFailure>,
    pub verified: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Default)]
pub struct WrittenArtwork {
    pub outcome: Option<OfflineArtworkOutcome>,
    pub icon_path: Option<String>,
}

/// Downloads and validates every selected image before any Steam file changes.
pub async fn prepare(
    client: &reqwest::Client,
    artwork: &CandidateArtwork,
    cache_dir: &Path,
) -> PreparedOfflineArtwork {
    let mut prepared = PreparedOfflineArtwork::default();
    let mut downloadable = Vec::new();
    for (index, choice) in artwork.choices.iter().enumerate() {
        match validate_asset_for_provider(&choice.asset, artwork.provider) {
            Ok(()) => downloadable.push(index),
            Err(message) => prepared.failed.push(failure(choice.category, message)),
        }
    }

    let downloaded = prefetch_ordered(
        artwork.choices.len(),
        &downloadable,
        ARTWORK_DOWNLOAD_CONCURRENCY,
        |index| {
            let choice = &artwork.choices[index];
            download_and_prepare(
                client,
                &choice.asset.url,
                choice.category == ArtworkCategory::Icon,
                cache_dir,
            )
        },
    )
    .await;

    for (choice, image) in artwork.choices.iter().zip(downloaded) {
        match image {
            Some(Ok(image)) => prepared.choices.push(PreparedChoice {
                category: choice.category,
                image,
            }),
            Some(Err(error)) => prepared
                .failed
                .push(prepare_failure(choice.category, error)),
            None => {}
        }
    }
    prepared
}

/// Writes the prepared slots for one shortcut into the account's grid folder.
/// Existing files for the same slot and another extension are removed only
/// after the replacement has been written and verified.
pub fn write(grid_dir: &Path, app_id: u32, prepared: PreparedOfflineArtwork) -> WrittenArtwork {
    if app_id == 0 {
        return WrittenArtwork::default();
    }
    if let Err(error) = fs::create_dir_all(grid_dir) {
        let failure = failure(
            ArtworkCategory::Portrait,
            format!("Could not create the Steam artwork folder: {error}"),
        );
        return WrittenArtwork {
            outcome: Some(OfflineArtworkOutcome {
                app_id,
                applied: Vec::new(),
                failed: vec![failure],
                verified: false,
                warnings: prepared.warnings,
            }),
            icon_path: None,
        };
    }

    let expected = prepared.choices.len() + prepared.failed.len();
    let mut applied = Vec::new();
    let mut failed = prepared.failed;
    let mut warnings = prepared.warnings;
    let mut icon_path = None;

    for choice in prepared.choices {
        let stem = file_stem(app_id, choice.category);
        let extension = choice.image.image_type;
        let target = grid_dir.join(format!("{stem}.{extension}"));
        if let Err(error) = write_atomic(&target, &choice.image.bytes) {
            failed.push(failure(
                choice.category,
                format!("Could not write the artwork file: {error}"),
            ));
            continue;
        }
        if !file_has_content(&target) {
            failed.push(failure(
                choice.category,
                "The written artwork file failed verification.",
            ));
            continue;
        }

        remove_other_extensions(grid_dir, &stem, extension);
        if choice.category == ArtworkCategory::Logo {
            ensure_default_logo_position(grid_dir, app_id, &mut warnings);
        }
        if choice.category == ArtworkCategory::Icon {
            icon_path = Some(target.to_string_lossy().into_owned());
        }
        applied.push(choice.category.label().to_owned());
    }

    let verified = expected > 0 && failed.is_empty() && applied.len() == expected;
    WrittenArtwork {
        outcome: Some(OfflineArtworkOutcome {
            app_id,
            applied,
            failed,
            verified,
            warnings,
        }),
        icon_path,
    }
}

pub fn grid_directory(shortcuts_path: &Path) -> Option<PathBuf> {
    shortcuts_path.parent().map(|config| config.join("grid"))
}

fn file_stem(app_id: u32, category: ArtworkCategory) -> String {
    match category {
        ArtworkCategory::Portrait => format!("{app_id}p"),
        ArtworkCategory::Landscape => app_id.to_string(),
        ArtworkCategory::Hero => format!("{app_id}_hero"),
        ArtworkCategory::Logo => format!("{app_id}_logo"),
        ArtworkCategory::Icon => format!("{app_id}_icon"),
    }
}

fn remove_other_extensions(grid_dir: &Path, stem: &str, keep: &str) {
    for extension in GRID_EXTENSIONS {
        if extension != keep {
            let _ = fs::remove_file(grid_dir.join(format!("{stem}.{extension}")));
        }
    }
}

fn ensure_default_logo_position(grid_dir: &Path, app_id: u32, warnings: &mut Vec<String>) {
    let path = grid_dir.join(format!("{app_id}.json"));
    if path.exists() {
        return;
    }
    if let Err(error) = write_atomic(&path, DEFAULT_LOGO_POSITION.as_bytes()) {
        warnings.push(format!(
            "The logo position settings could not be written: {error}"
        ));
    }
}

fn file_has_content(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.len() > 0)
        .unwrap_or(false)
}

fn failure(category: ArtworkCategory, message: impl Into<String>) -> LiveArtworkFailure {
    LiveArtworkFailure {
        category: category.label().to_owned(),
        message: message.into(),
    }
}

fn prepare_failure(category: ArtworkCategory, error: ImageFailure) -> LiveArtworkFailure {
    failure(category, error.message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::model::{ArtworkAsset, ArtworkChoice, ArtworkGame, ArtworkProvider};

    fn prepared(category: ArtworkCategory, image_type: &'static str) -> PreparedChoice {
        PreparedChoice {
            category,
            image: PreparedImage {
                bytes: b"image".to_vec(),
                image_type,
            },
        }
    }

    #[test]
    fn writes_expected_grid_names_and_icon_path() {
        let dir = tempfile::TempDir::new().expect("grid");
        let app_id = 3_281_481_563;
        let written = write(
            dir.path(),
            app_id,
            PreparedOfflineArtwork {
                choices: vec![
                    prepared(ArtworkCategory::Portrait, "png"),
                    prepared(ArtworkCategory::Landscape, "jpg"),
                    prepared(ArtworkCategory::Hero, "png"),
                    prepared(ArtworkCategory::Logo, "png"),
                    prepared(ArtworkCategory::Icon, "png"),
                ],
                failed: Vec::new(),
                warnings: Vec::new(),
            },
        );

        assert!(written.outcome.expect("outcome").verified);
        for name in [
            format!("{app_id}p.png"),
            format!("{app_id}.jpg"),
            format!("{app_id}_hero.png"),
            format!("{app_id}_logo.png"),
            format!("{app_id}_icon.png"),
            format!("{app_id}.json"),
        ] {
            assert!(dir.path().join(name).is_file());
        }
        assert_eq!(
            written.icon_path,
            Some(
                dir.path()
                    .join(format!("{app_id}_icon.png"))
                    .to_string_lossy()
                    .into_owned()
            )
        );
    }

    #[test]
    fn replaces_another_extension_for_the_same_slot() {
        let dir = tempfile::TempDir::new().expect("grid");
        let app_id = 42;
        fs::write(dir.path().join("42p.jpg"), b"old").expect("old artwork");

        write(
            dir.path(),
            app_id,
            PreparedOfflineArtwork {
                choices: vec![prepared(ArtworkCategory::Portrait, "png")],
                failed: Vec::new(),
                warnings: Vec::new(),
            },
        );

        assert!(dir.path().join("42p.png").is_file());
        assert!(!dir.path().join("42p.jpg").exists());
    }

    fn choice(category: ArtworkCategory) -> ArtworkChoice {
        ArtworkChoice {
            category,
            asset: ArtworkAsset {
                id: 1,
                score: 0,
                style: String::new(),
                width: 600,
                height: 900,
                mime: "image/png".to_owned(),
                url: "https://cdn2.steamgriddb.com/grid/1.png".to_owned(),
                thumb_url: "https://cdn2.steamgriddb.com/grid/1.png".to_owned(),
                author: None,
            },
        }
    }

    #[test]
    fn rejection_happens_before_any_file_is_written() {
        let dir = tempfile::TempDir::new().expect("grid");
        let artwork = CandidateArtwork {
            candidate_id: "candidate-1".to_owned(),
            provider: ArtworkProvider::SteamGridDb,
            game: ArtworkGame {
                id: 1,
                name: "Game".to_owned(),
                release_date: None,
                types: Vec::new(),
                verified: false,
            },
            choices: vec![choice(ArtworkCategory::Portrait)],
        };
        let mut bad = artwork;
        bad.provider = ArtworkProvider::SteamStore;
        bad.choices[0].asset.url = "https://example.com/not-steamgriddb.png".to_owned();

        let client = reqwest::Client::new();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let prepared = runtime.block_on(prepare(&client, &bad, dir.path()));
        let written = write(dir.path(), 42, prepared);

        assert_eq!(written.outcome.expect("outcome").applied.len(), 0);
        assert!(!dir.path().join("42p.png").exists());
    }
}
