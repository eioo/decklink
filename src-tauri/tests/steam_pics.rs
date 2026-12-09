//! Opt-in checks against Steam's anonymous PICS service and artwork CDNs.
//!
//! ```sh
//! cargo test --test steam_pics -- --ignored --nocapture
//! ```

use std::time::Duration;

use decklink_lib::artwork::model::validate_candidate_artwork;
use decklink_lib::artwork::steam_store::{
    OfficialArtworkClient, SteamStoreMatch, official_artwork,
};
use decklink_lib::storage::steam_pics::STEAM_PICS_CACHE_FILE_NAME;
use tempfile::TempDir;

#[tokio::test]
#[ignore = "requires live Steam network access"]
async fn resolves_legacy_and_hashed_artwork_and_fetches_every_cdn_image() {
    let directory = TempDir::new().expect("temp directory");
    let cache_path = directory.path().join(STEAM_PICS_CACHE_FILE_NAME);
    let client = OfficialArtworkClient::production(cache_path.clone()).expect("client");
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("HTTP client");

    for (app_id, name, expect_hashed) in [
        (913740, "WORLD OF HORROR", false),
        (5275590, "Dirt Town", true),
    ] {
        let assets = client
            .fetch_artwork_assets(app_id)
            .await
            .expect("PICS artwork");
        println!("{name}: {assets:?}");
        assert!(assets.portrait.is_some());
        assert!(assets.landscape.is_some());
        assert!(assets.hero.is_some());
        assert!(assets.logo.is_some());
        assert!(assets.icon.is_some());

        let hashed = [
            assets.portrait.as_deref(),
            assets.landscape.as_deref(),
            assets.hero.as_deref(),
            assets.logo.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|path| path.contains('/'));
        assert_eq!(hashed, expect_hashed, "{name} asset path shape");

        let artwork = official_artwork(
            name,
            &SteamStoreMatch {
                app_id,
                name: name.to_owned(),
            },
            &assets,
        );
        validate_candidate_artwork(&artwork).expect("valid official artwork");
        assert_eq!(artwork.choices.len(), 5);

        for choice in &artwork.choices {
            let response = http
                .get(&choice.asset.url)
                .send()
                .await
                .expect("CDN response");
            assert!(
                response.status().is_success(),
                "{} returned {}",
                choice.asset.url,
                response.status()
            );
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_owned();
            assert!(
                content_type.starts_with("image/"),
                "{} had {content_type}",
                choice.asset.url
            );
            let bytes = response.bytes().await.expect("CDN body");
            assert!(!bytes.is_empty());
        }
    }

    let cached = client
        .fetch_artwork_assets(913740)
        .await
        .expect("cached artwork");
    assert!(cached.icon.is_some());
    assert!(cache_path.exists());
}
