use super::*;
use crate::artwork::model::ArtworkCategory;
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn test_client(server: &MockServer) -> SteamStoreClient {
    SteamStoreClient::for_test(
        Url::parse(&format!("{}/api/storesearch/", server.uri())).expect("search URL"),
        Url::parse(&format!("{}/api/browse/", server.uri())).expect("browse URL"),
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

#[tokio::test]
async fn fetches_hashed_artwork_assets_for_new_games() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/browse/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": {
                "store_items": [{
                    "success": 1,
                    "appid": 5275590,
                    "assets": {
                        "library_capsule": "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule.jpg",
                        "library_capsule_2x": "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule_2x.jpg",
                        "header": "d94a07a1f6798bd0dfda188926617b9156889f25/header.jpg",
                        "header_2x": "d94a07a1f6798bd0dfda188926617b9156889f25/header_2x.jpg",
                        "library_hero": "f70f90b96b8078c8041fdd1b34750ad273c4c2da/library_hero.jpg",
                        "community_icon": "7ef4f0905efea97c102038cc73274b8903b80f73"
                    }
                }]
            }
        })))
        .mount(&server)
        .await;

    let assets = test_client(&server)
        .fetch_artwork_assets(5275590)
        .await
        .expect("assets");
    assert_eq!(
        assets.portrait.as_deref(),
        Some("6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule_2x.jpg")
    );
    assert_eq!(
        assets.landscape.as_deref(),
        Some("d94a07a1f6798bd0dfda188926617b9156889f25/header_2x.jpg")
    );
    assert_eq!(assets.logo, None);
    assert_eq!(
        assets.icon.as_deref(),
        Some("7ef4f0905efea97c102038cc73274b8903b80f73.jpg")
    );

    let artwork = official_artwork(
        "dirt-town",
        &SteamStoreMatch {
            app_id: 5275590,
            name: "Dirt Town".to_owned(),
        },
        &assets,
    );
    assert_eq!(artwork.choices.len(), 4);
    assert!(artwork.choices.iter().any(|choice| {
        choice.category == ArtworkCategory::Portrait
            && choice.asset.url == "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/5275590/6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule_2x.jpg"
    }));
    assert!(artwork.choices.iter().any(|choice| {
        choice.category == ArtworkCategory::Icon
            && choice.asset.url == "https://shared.fastly.steamstatic.com/community_assets/images/apps/5275590/7ef4f0905efea97c102038cc73274b8903b80f73.jpg"
            && choice.asset.width == 32
            && choice.asset.height == 32
            && choice.asset.mime == "image/jpeg"
    }));
    assert!(
        artwork
            .choices
            .iter()
            .all(|choice| choice.asset.style == "official")
    );
}

#[test]
fn builds_an_icon_choice_from_the_client_icon_fallback() {
    let assets = SteamArtworkAssets {
        icon_ico: Some("84582b301272987d22803909b9fbcf790617543f.ico".to_owned()),
        ..Default::default()
    };
    let artwork = official_artwork(
        "world-of-horror",
        &SteamStoreMatch {
            app_id: 913740,
            name: "WORLD OF HORROR".to_owned(),
        },
        &assets,
    );

    assert_eq!(artwork.choices.len(), 1);
    let choice = &artwork.choices[0];
    assert_eq!(choice.category, ArtworkCategory::Icon);
    assert_eq!(
        choice.asset.url,
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/913740/84582b301272987d22803909b9fbcf790617543f.ico"
    );
    assert_eq!(choice.asset.width, 256);
    assert_eq!(choice.asset.height, 256);
    assert_eq!(choice.asset.mime, "image/x-icon");
    crate::artwork::model::validate_candidate_artwork(&artwork).expect("valid icon artwork");
}

#[tokio::test]
async fn keeps_the_legacy_logo_for_unhashed_assets() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/browse/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": {
                "store_items": [{
                    "success": 1,
                    "appid": 1145360,
                    "assets": {
                        "library_capsule": "library_600x900.jpg",
                        "header": "header.jpg",
                        "library_hero": "library_hero.jpg",
                        "community_icon": "8a3fca36a00883e8066263ad35dd15d77a1f9abc"
                    }
                }]
            }
        })))
        .mount(&server)
        .await;

    let assets = test_client(&server)
        .fetch_artwork_assets(1145360)
        .await
        .expect("assets");
    assert_eq!(assets.logo.as_deref(), Some("logo.png"));
    assert_eq!(
        assets.icon.as_deref(),
        Some("8a3fca36a00883e8066263ad35dd15d77a1f9abc.jpg")
    );

    let artwork = official_artwork(
        "/games/Aster/Aster.exe",
        &SteamStoreMatch {
            app_id: 1145360,
            name: "Aster".to_owned(),
        },
        &assets,
    );
    assert_eq!(artwork.choices.len(), 5);
    assert!(artwork.choices.iter().any(|choice| {
        choice.category == ArtworkCategory::Portrait
            && choice.asset.url
                == "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1145360/library_600x900.jpg"
    }));
}

#[tokio::test]
#[ignore = "requires the live Steam Store API"]
async fn fetches_live_hashed_assets_for_dirt_town() {
    let assets = SteamStoreClient::production()
        .expect("client")
        .fetch_artwork_assets(5275590)
        .await
        .expect("live assets");
    assert!(
        assets
            .portrait
            .as_deref()
            .is_some_and(|path| path.contains('/') && path.ends_with("library_capsule_2x.jpg"))
    );
    assert!(
        assets
            .landscape
            .as_deref()
            .is_some_and(|path| path.contains('/') && path.ends_with("header_2x.jpg"))
    );
    assert!(
        assets
            .hero
            .as_deref()
            .is_some_and(|path| path.ends_with("library_hero.jpg"))
    );

    let artwork = official_artwork(
        "dirt-town",
        &SteamStoreMatch {
            app_id: 5275590,
            name: "Dirt Town".to_owned(),
        },
        &assets,
    );
    assert_eq!(artwork.choices.len(), 3);
    crate::artwork::model::validate_candidate_artwork(&artwork).expect("valid artwork");
}

#[tokio::test]
async fn rejects_assets_without_a_supported_image() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/browse/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": {
                "store_items": [{
                    "success": 1,
                    "appid": 5275590,
                    "assets": {
                        "library_capsule": "../library_capsule.jpg",
                        "header": "header.gif",
                        "library_hero": "hash/library_hero.jpg"
                    }
                }]
            }
        })))
        .mount(&server)
        .await;

    let error = test_client(&server)
        .fetch_artwork_assets(5275590)
        .await
        .expect_err("unsupported assets");
    assert!(matches!(error, StoreError::NoOfficialArtwork));
}
