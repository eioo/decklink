//! Strict parsing of the published Steam catalog snapshot.
//!
//! The wire format is canonical UTF-8 text with LF line endings. The delta
//! variant stores the positive App ID difference from the previous row.

use std::io::Read;

use serde::Serialize;

pub const MAX_DELTA_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_GAMES: usize = 1_000_000;

macro_rules! catalog_game_fields {
    ($( $field:ident : $type:ty ),* $(,)?) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct CatalogGame {
            $( pub $field: $type, )*
        }

        /// Canonical field schema used by the prepared-catalog cache header.
        /// Generated from the same declaration as `CatalogGame`.
        pub(crate) const CATALOG_GAME_SCHEMA: &[(&str, &str)] =
            &[ $( (stringify!($field), stringify!($type)), )* ];
    };
}

catalog_game_fields! {
    app_id: u32,
    name: String,
}

#[derive(Debug)]
pub enum CatalogFormatError {
    Invalid(&'static str),
}

impl std::fmt::Display for CatalogFormatError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for CatalogFormatError {}

pub fn decompress_bounded(input: &[u8], expected: usize) -> Result<Vec<u8>, CatalogFormatError> {
    if expected == 0 || expected > MAX_DELTA_BYTES {
        return Err(CatalogFormatError::Invalid(
            "The catalog declares an invalid decompressed size.",
        ));
    }

    let reader = brotli::Decompressor::new(input, 4096);
    let mut output = Vec::with_capacity(expected.min(MAX_DELTA_BYTES));
    reader
        .take(expected as u64 + 1)
        .read_to_end(&mut output)
        .map_err(|_| CatalogFormatError::Invalid("The catalog could not be decompressed."))?;

    if output.len() != expected {
        return Err(CatalogFormatError::Invalid(
            "The catalog decompressed to an unexpected size.",
        ));
    }
    Ok(output)
}

pub fn parse_delta(
    bytes: &[u8],
    expected_count: usize,
) -> Result<Vec<CatalogGame>, CatalogFormatError> {
    if expected_count == 0 || expected_count > MAX_GAMES {
        return Err(CatalogFormatError::Invalid(
            "The catalog declares an invalid game count.",
        ));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| CatalogFormatError::Invalid("The catalog is not valid UTF-8."))?;
    if !text.ends_with('\n') || text.contains('\r') || text.contains('\0') {
        return Err(CatalogFormatError::Invalid(
            "The catalog has invalid line endings or control characters.",
        ));
    }

    let mut previous = 0u32;
    let mut games = Vec::with_capacity(expected_count);
    for line in text[..text.len() - 1].split('\n') {
        let (delta, name) = line.split_once(':').ok_or(CatalogFormatError::Invalid(
            "A catalog row has no separator.",
        ))?;
        if delta.is_empty()
            || delta.starts_with('0')
            || !delta.bytes().all(|byte| byte.is_ascii_digit())
            || name.trim().is_empty()
            || name.chars().any(char::is_control)
        {
            return Err(CatalogFormatError::Invalid("A catalog row is invalid."));
        }
        let delta: u32 = delta
            .parse()
            .map_err(|_| CatalogFormatError::Invalid("A catalog delta is invalid."))?;
        let app_id = previous
            .checked_add(delta)
            .ok_or(CatalogFormatError::Invalid("A catalog App ID overflowed."))?;
        previous = app_id;
        games.push(CatalogGame {
            app_id,
            name: name.to_owned(),
        });
        if games.len() > expected_count {
            return Err(CatalogFormatError::Invalid(
                "The catalog has more rows than declared.",
            ));
        }
    }

    if games.len() != expected_count {
        return Err(CatalogFormatError::Invalid(
            "The catalog row count does not match the manifest.",
        ));
    }
    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deltas_preserving_names_and_colons() {
        let games = parse_delta(
            b"10:Ember-Ridge\n10:Sunken Bastion Classic\n200:Star-Drift 2\n",
            3,
        )
        .expect("valid catalog");

        assert_eq!(games[0].app_id, 10);
        assert_eq!(games[2].app_id, 220);
        assert_eq!(games[2].name, "Star-Drift 2");

        let games = parse_delta("1:Game: Subtitle ✨\n".as_bytes(), 1).expect("unicode and colon");
        assert_eq!(games[0].name, "Game: Subtitle ✨");
    }

    #[test]
    fn rejects_unsafe_or_inconsistent_rows() {
        for value in [
            b"0:Game\n".as_slice(),
            b"1:\n".as_slice(),
            b"1:Game".as_slice(),
            b"1:Game\r\n".as_slice(),
            b"1:Game\n2:Second\n".as_slice(),
            b"-1:Game\n".as_slice(),
        ] {
            assert!(parse_delta(value, 1).is_err(), "{value:?}");
        }
        assert!(parse_delta(b"1:Game\n", 2).is_err());
    }
}
