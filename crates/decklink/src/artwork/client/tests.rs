use super::*;
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn test_client(server: &MockServer) -> SteamGridDbClient {
    SteamGridDbClient::for_test(Url::parse(&format!("{}/api/v2/", server.uri())).expect("base URL"))
}

#[tokio::test]
async fn searches_with_a_bearer_token_and_filters_empty_hits() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
            .and(path("/api/v2/search/autocomplete/Aster"))
            .and(header("authorization", "Bearer test-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "data": [
                    {"id": 42, "name": "Aster", "release_date": 1600000000, "types": ["steam"], "verified": true},
                    {"id": 0, "name": "Broken"}
                ]
            })))
            .mount(&server)
            .await;

    let games = test_client(&server)
        .search_games("test-key", " Aster ")
        .await
        .expect("search");

    assert_eq!(games.len(), 1);
    assert_eq!(games[0].id, 42);
}

#[tokio::test]
async fn maps_rejected_keys_and_rate_limits_to_actionable_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/search/autocomplete/Aster"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let error = test_client(&server)
        .search_games("bad-key", "Aster")
        .await
        .expect_err("401");
    assert!(matches!(error, ArtworkError::InvalidKey));

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/search/autocomplete/Aster"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "30"))
        .mount(&server)
        .await;

    let error = test_client(&server)
        .search_games("test-key", "Aster")
        .await
        .expect_err("429");
    assert!(matches!(
        error,
        ArtworkError::RateLimited {
            retry_after_seconds: Some(30)
        }
    ));
}

#[tokio::test]
async fn rejects_malformed_envelopes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/search/autocomplete/Aster"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;

    let error = test_client(&server)
        .search_games("test-key", "Aster")
        .await
        .expect_err("malformed");
    assert!(matches!(error, ArtworkError::InvalidResponse));
}

#[tokio::test]
async fn lists_static_portrait_assets_and_rejects_unsafe_urls() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/grids/game/42"))
        .and(query_param("dimensions", "600x900"))
        .and(query_param("types", "static"))
        .and(header("authorization", "Bearer test-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": [
                {
                    "id": 2, "score": 10, "style": "alternate",
                    "width": 600, "height": 900, "mime": "image/png",
                    "url": "https://cdn2.steamgriddb.com/grid/two.png",
                    "thumb": "https://cdn2.steamgriddb.com/thumb/two.png",
                    "author": {"name": "Tester"}
                },
                {
                    "id": 1, "score": 20, "style": "material",
                    "width": 600, "height": 900, "mime": "image/webp",
                    "url": "https://s3.amazonaws.com/steamgriddb/grid/one.webp",
                    "thumb": "https://s3.amazonaws.com/steamgriddb/thumb/one.webp"
                },
                {
                    "id": 3, "score": 99, "width": 600, "height": 900,
                    "mime": "image/png",
                    "url": "https://example.com/grid/evil.png",
                    "thumb": "https://example.com/thumb/evil.png"
                },
                {
                    "id": 4, "score": 99, "width": 600, "height": 900,
                    "mime": "image/svg+xml",
                    "url": "https://cdn2.steamgriddb.com/grid/active.svg",
                    "thumb": "https://cdn2.steamgriddb.com/thumb/active.svg"
                }
            ]
        })))
        .mount(&server)
        .await;

    let assets = test_client(&server)
        .list_artwork("test-key", 42, ArtworkCategory::Portrait)
        .await
        .expect("artwork");

    assert_eq!(assets.len(), 2);
    assert_eq!(assets[0].id, 1);
    assert_eq!(assets[1].id, 2);
}

#[tokio::test]
async fn lists_logos_and_icons_with_category_mimes_and_ico_dimensions() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/logos/game/42"))
        .and(query_param("mimes", "image/png,image/webp"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": [{
                "id": 10, "score": 1, "style": "official",
                "width": 806, "height": 343, "mime": "image/png",
                "url": "https://cdn2.steamgriddb.com/logo/example.png",
                "thumb": "https://cdn2.steamgriddb.com/logo_thumb/example.png"
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/icons/game/42"))
        .and(query_param("mimes", "image/png,image/vnd.microsoft.icon"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": [{
                "id": 11, "score": 1, "style": "official",
                "width": 0, "height": 0, "mime": "image/vnd.microsoft.icon",
                "url": "https://cdn2.steamgriddb.com/icon/example.ico",
                "thumb": "https://cdn2.steamgriddb.com/icon/example/32/256x256.png"
            }]
        })))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let logos = client
        .list_artwork("test-key", 42, ArtworkCategory::Logo)
        .await
        .expect("logos");
    assert_eq!(logos.len(), 1);
    assert_eq!(logos[0].id, 10);

    let icons = client
        .list_artwork("test-key", 42, ArtworkCategory::Icon)
        .await
        .expect("icons");
    assert_eq!(icons.len(), 1);
    assert_eq!(icons[0].id, 11);
    assert_eq!(icons[0].width, 256);
    assert_eq!(icons[0].height, 256);
    assert_eq!(icons[0].mime, "image/vnd.microsoft.icon");
    assert_eq!(
        icons[0].thumb_url,
        "https://cdn2.steamgriddb.com/icon/example/32/256x256.png"
    );
}
