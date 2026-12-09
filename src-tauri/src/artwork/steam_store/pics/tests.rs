use steamwire::kv::KeyValue;

use super::*;

const HASHED: &str = r#"
"appinfo"
{
    "appid" "5275590"
    "common"
    {
        "name" "Dirt Town"
        "icon" "7ef4f0905efea97c102038cc73274b8903b80f73"
        "header_image"
        {
            "english" "d94a07a1f6798bd0dfda188926617b9156889f25/header.jpg"
        }
        "library_assets_full"
        {
            "library_capsule"
            {
                "image"
                {
                    "english" "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule.jpg"
                }
                "image2x"
                {
                    "english" "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule_2x.jpg"
                }
            }
            "library_hero"
            {
                "image2x"
                {
                    "english" "f70f90b96b8078c8041fdd1b34750ad273c4c2da/library_hero_2x.jpg"
                }
            }
            "library_logo"
            {
                "image2x"
                {
                    "english" "4e00f8495264281a3d326af1feab9941cc18224b/logo_2x.png"
                }
            }
            "library_header"
            {
                "image2x"
                {
                    "english" "d94a07a1f6798bd0dfda188926617b9156889f25/library_header_2x.jpg"
                }
            }
        }
    }
}
"#;

#[test]
fn prefers_hashed_high_resolution_pics_assets() {
    let key_values = KeyValue::parse_text(HASHED).expect("key values");
    let assets = parse_pics_assets(&key_values);

    assert_eq!(
        assets.portrait.as_deref(),
        Some("6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_capsule_2x.jpg")
    );
    assert_eq!(
        assets.landscape.as_deref(),
        Some("d94a07a1f6798bd0dfda188926617b9156889f25/library_header_2x.jpg")
    );
    assert_eq!(
        assets.hero.as_deref(),
        Some("f70f90b96b8078c8041fdd1b34750ad273c4c2da/library_hero_2x.jpg")
    );
    assert_eq!(
        assets.logo.as_deref(),
        Some("4e00f8495264281a3d326af1feab9941cc18224b/logo_2x.png")
    );
    assert_eq!(
        assets.icon.as_deref(),
        Some("7ef4f0905efea97c102038cc73274b8903b80f73.jpg")
    );
}

#[test]
fn falls_back_to_header_image_and_english_locale() {
    let key_values = KeyValue::parse_text(
        r#"
"appinfo"
{
    "common"
    {
        "icon" "38a4a25b031840886ae0066ffe9a1fca39c743c2"
        "header_image"
        {
            "schinese" "header_schinese.jpg"
            "english" "header.jpg"
        }
        "library_assets_full"
        {
            "library_capsule"
            {
                "image"
                {
                    "schinese" "library_600x900_schinese.jpg"
                    "english" "library_600x900.jpg"
                }
            }
        }
    }
}
"#,
    )
    .expect("key values");
    let assets = parse_pics_assets(&key_values);

    assert_eq!(assets.portrait.as_deref(), Some("library_600x900.jpg"));
    assert_eq!(assets.landscape.as_deref(), Some("header.jpg"));
    assert_eq!(assets.hero, None);
    assert_eq!(assets.logo, None);
    assert!(assets.icon.is_some());
}

#[test]
fn accepts_localized_2x_names_and_first_locale_fallback() {
    let key_values = KeyValue::parse_text(
        r#"
"appinfo"
{
    "common"
    {
        "library_assets_full"
        {
            "library_capsule"
            {
                "image2x"
                {
                    "schinese" "6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_600x900_schinese_2x.jpg"
                }
            }
            "library_header"
            {
                "image2x"
                {
                    "schinese" "d94a07a1f6798bd0dfda188926617b9156889f25/library_header_schinese_2x.jpg"
                }
            }
        }
    }
}
"#,
    )
    .expect("key values");
    let assets = parse_pics_assets(&key_values);

    assert_eq!(
        assets.portrait.as_deref(),
        Some("6ce1124c96cfa948c053162ce696a2e89cb3a71d/library_600x900_schinese_2x.jpg")
    );
    assert_eq!(
        assets.landscape.as_deref(),
        Some("d94a07a1f6798bd0dfda188926617b9156889f25/library_header_schinese_2x.jpg")
    );
}

#[test]
fn uses_the_client_icon_when_the_community_icon_is_missing() {
    let key_values = KeyValue::parse_text(
        r#"
"appinfo"
{
    "common"
    {
        "clienticon" "84582b301272987d22803909b9fbcf790617543f"
    }
}
"#,
    )
    .expect("key values");
    let assets = parse_pics_assets(&key_values);

    assert_eq!(assets.icon, None);
    assert_eq!(
        assets.icon_ico.as_deref(),
        Some("84582b301272987d22803909b9fbcf790617543f.ico")
    );
}

#[test]
fn accepts_a_legacy_string_header_image() {
    let key_values = KeyValue::parse_text(
        r#"
"appinfo"
{
    "common"
    {
        "header_image" "header.jpg"
    }
}
"#,
    )
    .expect("key values");

    assert_eq!(
        parse_pics_assets(&key_values).landscape.as_deref(),
        Some("header.jpg")
    );
}

#[test]
fn rejects_untrusted_pics_paths_and_icon_hashes() {
    let key_values = KeyValue::parse_text(
        r#"
"appinfo"
{
    "common"
    {
        "icon" "../icon"
        "header_image"
        {
            "english" "../header.jpg"
        }
        "library_assets_full"
        {
            "library_capsule"
            {
                "image"
                {
                    "english" "not-a-hash/library_600x900.jpg"
                }
            }
            "library_hero"
            {
                "image"
                {
                    "english" "f70f90b96b8078c8041fdd1b34750ad273c4c2da/library_hero.gif"
                }
            }
        }
    }
}
"#,
    )
    .expect("key values");
    let assets = parse_pics_assets(&key_values);

    assert!(assets.is_empty());
}
