//! Binary cache of the prepared catalog index.
//!
//! Rebuilding the index normalizes every Steam title and derives several lookup
//! keys. That work is deterministic for a verified snapshot, so it is stored
//! next to the snapshot and loaded directly on the next start.

use std::collections::{BTreeSet, HashMap};

use sha2::{Digest, Sha256};

use super::{CatalogIndex, ENTRY_SCHEMA, Entry};
use crate::catalog::format::{CATALOG_GAME_SCHEMA, CatalogFormatError, MAX_GAMES};

const MAGIC: &[u8; 8] = b"DLKIDX01";
const VERSION: u32 = 2;
const SCHEMA_BYTES: usize = 32;
const CHECKSUM_BYTES: usize = 32;
const MAX_METADATA_ITEMS: usize = 1024;
const SCHEMA_OFFSET: usize = MAGIC.len() + 4 + 4 + 8;
const HEADER_BYTES: usize = SCHEMA_OFFSET + SCHEMA_BYTES + CHECKSUM_BYTES;

const LOOKUP_SCHEMA: &[(&str, &str)] = &[
    ("raw", "String"),
    ("strict", "String"),
    ("compact", "String"),
    ("relaxed_compact", "String"),
    ("values", "Vec<usize>"),
];

const INDEX_SCHEMA: &[(&str, &[(&str, &str)])] = &[
    ("CatalogGame", CATALOG_GAME_SCHEMA),
    ("Entry", ENTRY_SCHEMA),
    ("Lookup", LOOKUP_SCHEMA),
];

/// Hash of the fields the binary payload actually serializes. It is generated
/// from the field declarations rather than maintained by hand, so adding or
/// changing a field rejects every cache written by the previous schema.
fn schema_fingerprint() -> [u8; SCHEMA_BYTES] {
    schema_fingerprint_for(INDEX_SCHEMA)
}

fn schema_fingerprint_for(sections: &[(&str, &[(&str, &str)])]) -> [u8; SCHEMA_BYTES] {
    let mut hasher = Sha256::new();
    hasher.update(b"decklink-prepared-index\0schema\0");
    for (section, fields) in sections {
        hasher.update((section.len() as u32).to_le_bytes());
        hasher.update(section.as_bytes());
        hasher.update((fields.len() as u32).to_le_bytes());
        for (name, ty) in *fields {
            hasher.update((name.len() as u32).to_le_bytes());
            hasher.update(name.as_bytes());
            hasher.update((ty.len() as u32).to_le_bytes());
            hasher.update(ty.as_bytes());
        }
    }
    let digest = hasher.finalize();
    let mut fingerprint = [0u8; SCHEMA_BYTES];
    fingerprint.copy_from_slice(&digest);
    fingerprint
}

pub fn encode(index: &CatalogIndex) -> Vec<u8> {
    let mut payload = Vec::new();
    put_u32(&mut payload, index.games.len() as u32);

    for game in &index.games {
        put_u32(&mut payload, game.app_id);
        put_str(&mut payload, &game.name);
    }
    for entry in &index.entries {
        put_u32(&mut payload, entry.app_id);
        put_str(&mut payload, &entry.name);
        put_str(&mut payload, &entry.strict);
        put_str(&mut payload, &entry.compact);
        put_str(&mut payload, &entry.relaxed);
        put_str(&mut payload, &entry.relaxed_compact);
        put_u32(&mut payload, entry.digits.len() as u32);
        for digits in &entry.digits {
            put_str(&mut payload, digits);
        }
        put_u32(&mut payload, entry.qualifiers.len() as u32);
        for qualifier in &entry.qualifiers {
            put_str(&mut payload, qualifier);
        }
    }
    encode_map(&mut payload, &index.raw);
    encode_map(&mut payload, &index.strict);
    encode_map(&mut payload, &index.compact);
    encode_map(&mut payload, &index.relaxed_compact);

    let checksum = Sha256::digest(&payload);
    let mut output = Vec::with_capacity(HEADER_BYTES + payload.len());
    output.extend_from_slice(MAGIC);
    put_u32(&mut output, VERSION);
    put_u32(&mut output, index.games.len() as u32);
    put_u64(&mut output, payload.len() as u64);
    output.extend_from_slice(&schema_fingerprint());
    output.extend_from_slice(&checksum);
    output.extend_from_slice(&payload);
    output
}

pub fn decode(bytes: &[u8]) -> Result<CatalogIndex, CatalogFormatError> {
    if bytes.len() < HEADER_BYTES || &bytes[..MAGIC.len()] != MAGIC {
        return Err(invalid("The prepared catalog cache is not recognized."));
    }

    let header = &bytes[MAGIC.len()..HEADER_BYTES];
    let mut header = Reader::new(header);
    if header.u32()? != VERSION {
        return Err(invalid(
            "The prepared catalog cache uses an unsupported version.",
        ));
    }
    let count = header.u32()? as usize;
    if count == 0 || count > MAX_GAMES {
        return Err(invalid(
            "The prepared catalog cache declares an invalid count.",
        ));
    }
    let payload_len = header.u64()? as usize;
    let schema = header.bytes(SCHEMA_BYTES)?;
    if schema != schema_fingerprint().as_slice() {
        return Err(invalid(
            "The prepared catalog cache uses an incompatible schema.",
        ));
    }
    let checksum = header.bytes(CHECKSUM_BYTES)?;
    if payload_len != bytes.len().saturating_sub(HEADER_BYTES) {
        return Err(invalid("The prepared catalog cache is incomplete."));
    }
    let payload = &bytes[HEADER_BYTES..];
    if Sha256::digest(payload).as_slice() != checksum {
        return Err(invalid(
            "The prepared catalog cache checksum does not match.",
        ));
    }

    let mut reader = Reader::new(payload);
    let game_count = reader.u32()? as usize;
    if game_count != count {
        return Err(invalid(
            "The prepared catalog cache has an inconsistent count.",
        ));
    }

    let mut games = Vec::with_capacity(count);
    for _ in 0..count {
        games.push(crate::catalog::format::CatalogGame {
            app_id: reader.u32()?,
            name: reader.string()?,
        });
    }

    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let app_id = reader.u32()?;
        let name = reader.string()?;
        let strict = reader.string()?;
        let compact = reader.string()?;
        let relaxed = reader.string()?;
        let relaxed_compact = reader.string()?;
        let digit_count = reader.u32()? as usize;
        if digit_count > MAX_METADATA_ITEMS {
            return Err(invalid(
                "The prepared catalog cache has invalid digit metadata.",
            ));
        }
        let mut digits = Vec::with_capacity(digit_count);
        for _ in 0..digit_count {
            digits.push(reader.string()?);
        }
        let qualifier_count = reader.u32()? as usize;
        if qualifier_count > MAX_METADATA_ITEMS {
            return Err(invalid(
                "The prepared catalog cache has invalid qualifier metadata.",
            ));
        }
        let mut qualifiers = BTreeSet::new();
        for _ in 0..qualifier_count {
            qualifiers.insert(reader.string()?);
        }
        entries.push(Entry {
            app_id,
            name,
            strict,
            compact,
            relaxed,
            relaxed_compact,
            digits,
            qualifiers,
        });
    }

    let raw = decode_map(&mut reader, count)?;
    let strict = decode_map(&mut reader, count)?;
    let compact = decode_map(&mut reader, count)?;
    let relaxed_compact = decode_map(&mut reader, count)?;
    if !reader.is_empty() {
        return Err(invalid("The prepared catalog cache has trailing data."));
    }

    let mut app_ids = HashMap::with_capacity(count);
    for (index, entry) in entries.iter().enumerate() {
        app_ids.entry(entry.app_id).or_insert(index);
    }

    Ok(CatalogIndex {
        games,
        entries,
        app_ids,
        raw,
        strict,
        compact,
        relaxed_compact,
    })
}

fn encode_map(output: &mut Vec<u8>, map: &HashMap<String, Vec<usize>>) {
    put_u32(output, map.len() as u32);
    for (key, values) in map {
        put_str(output, key);
        put_u32(output, values.len() as u32);
        for value in values {
            put_u32(output, *value as u32);
        }
    }
}

fn decode_map(
    reader: &mut Reader<'_>,
    max_indices: usize,
) -> Result<HashMap<String, Vec<usize>>, CatalogFormatError> {
    let key_count = reader.u32()? as usize;
    if key_count > max_indices {
        return Err(invalid(
            "The prepared catalog cache has an invalid lookup table.",
        ));
    }
    let mut map = HashMap::with_capacity(key_count);
    for _ in 0..key_count {
        let key = reader.string()?;
        let index_count = reader.u32()? as usize;
        if index_count > max_indices {
            return Err(invalid(
                "The prepared catalog cache has an invalid lookup entry.",
            ));
        }
        let mut indices = Vec::with_capacity(index_count);
        for _ in 0..index_count {
            let index = reader.u32()? as usize;
            if index >= max_indices {
                return Err(invalid(
                    "The prepared catalog cache points outside the catalog.",
                ));
            }
            indices.push(index);
        }
        map.insert(key, indices);
    }
    Ok(map)
}

fn invalid(message: &'static str) -> CatalogFormatError {
    CatalogFormatError::Invalid(message)
}

fn put_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn put_u64(output: &mut Vec<u8>, value: u64) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn put_str(output: &mut Vec<u8>, value: &str) {
    put_u32(output, value.len() as u32);
    output.extend_from_slice(value.as_bytes());
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }

    fn bytes(&mut self, length: usize) -> Result<&'a [u8], CatalogFormatError> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or_else(|| invalid("The prepared catalog cache is too large."))?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| invalid("The prepared catalog cache is truncated."))?;
        self.offset = end;
        Ok(value)
    }

    fn u32(&mut self) -> Result<u32, CatalogFormatError> {
        let bytes = self.bytes(4)?;
        Ok(u32::from_le_bytes(
            bytes.try_into().map_err(|_| invalid("Invalid integer."))?,
        ))
    }

    fn u64(&mut self) -> Result<u64, CatalogFormatError> {
        let bytes = self.bytes(8)?;
        Ok(u64::from_le_bytes(
            bytes.try_into().map_err(|_| invalid("Invalid integer."))?,
        ))
    }

    fn string(&mut self) -> Result<String, CatalogFormatError> {
        let length = self.u32()? as usize;
        let bytes = self.bytes(length)?;
        let value = std::str::from_utf8(bytes)
            .map_err(|_| invalid("The prepared catalog cache has invalid text."))?;
        Ok(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::format::CatalogGame;
    use crate::catalog::matcher::SteamResolution;

    fn fixture() -> CatalogIndex {
        CatalogIndex::new(vec![
            CatalogGame {
                app_id: 10,
                name: "Ember-Ridge".to_owned(),
            },
            CatalogGame {
                app_id: 220,
                name: "Star-Drift 2".to_owned(),
            },
            CatalogGame {
                app_id: 400,
                name: "Portal".to_owned(),
            },
            CatalogGame {
                app_id: 900001,
                name: "Same Title".to_owned(),
            },
            CatalogGame {
                app_id: 900002,
                name: "Same Title".to_owned(),
            },
            CatalogGame {
                app_id: 1086940,
                name: "Ashur's Gate III".to_owned(),
            },
        ])
    }

    #[test]
    fn round_trips_the_prepared_index() {
        let index = fixture();
        let decoded = decode(&encode(&index)).expect("decode");
        assert_eq!(decoded.len(), index.len());
        assert!(matches!(
            decoded.resolve("counter strike"),
            SteamResolution::Matched { candidate, .. } if candidate.app_id == 10
        ));
        assert!(matches!(
            decoded.resolve("Ashurs Gate 3"),
            SteamResolution::Matched { candidate, .. } if candidate.app_id == 1086940
        ));
        assert!(matches!(
            decoded.resolve("Same Title"),
            SteamResolution::Ambiguous { candidates } if candidates.len() == 2
        ));
    }

    #[test]
    fn round_trips_metadata_on_a_small_catalog() {
        let index = CatalogIndex::new(vec![CatalogGame {
            app_id: 77,
            name: "Game 2 Deluxe".to_owned(),
        }]);
        let decoded = decode(&encode(&index)).expect("decode");
        assert!(matches!(
            decoded.resolve("Game 2 Deluxe"),
            SteamResolution::Matched { candidate, .. } if candidate.app_id == 77
        ));
    }

    #[test]
    fn rejects_a_mismatched_schema() {
        let mut bytes = encode(&fixture());
        bytes[SCHEMA_OFFSET] ^= 1;
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn schema_fingerprint_changes_with_the_serialized_fields() {
        let baseline = schema_fingerprint_for(INDEX_SCHEMA);

        let mut extended = ENTRY_SCHEMA.to_vec();
        extended.push(("release_year", "u16"));
        let added = schema_fingerprint_for(&[
            ("CatalogGame", CATALOG_GAME_SCHEMA),
            ("Entry", &extended),
            ("Lookup", LOOKUP_SCHEMA),
        ]);
        assert_ne!(baseline, added);

        let mut retyped = ENTRY_SCHEMA.to_vec();
        retyped[0] = ("app_id", "u64");
        let changed = schema_fingerprint_for(&[
            ("CatalogGame", CATALOG_GAME_SCHEMA),
            ("Entry", &retyped),
            ("Lookup", LOOKUP_SCHEMA),
        ]);
        assert_ne!(baseline, changed);
        assert_ne!(added, changed);
    }

    #[test]
    fn rejects_a_corrupt_payload() {
        let mut bytes = encode(&fixture());
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn rejects_truncated_or_unknown_data() {
        let bytes = encode(&fixture());
        assert!(decode(&bytes[..HEADER_BYTES - 1]).is_err());
        assert!(decode(b"not a prepared cache").is_err());
        assert!(decode(&bytes[..bytes.len() - 1]).is_err());
    }
}
