//! Read-only parser for Steam's binary KeyValues files.
//!
//! The parser keeps unknown keys, duplicate keys and their order so a future
//! writer can preserve fields DeckLink does not understand. It never writes
//! and never follows paths.

use std::fmt;

const OBJECT_BEGIN: u8 = 0x00;
const STRING: u8 = 0x01;
const INT32: u8 = 0x02;
const OBJECT_END: u8 = 0x08;

const MAX_DEPTH: usize = 32;
const MAX_ENTRIES: usize = 100_000;
const MAX_STRING_BYTES: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfValue {
    Object(VdfObject),
    String(String),
    Integer(i32),
}

impl VdfValue {
    pub fn as_object(&self) -> Option<&VdfObject> {
        match self {
            Self::Object(object) => Some(object),
            _ => None,
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut VdfObject> {
        match self {
            Self::Object(object) => Some(object),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i32> {
        match self {
            Self::Integer(value) => Some(*value),
            _ => None,
        }
    }
}

/// An object's entries in file order. Duplicate keys are intentionally kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VdfObject {
    entries: Vec<(String, VdfValue)>,
}

impl VdfObject {
    pub fn entries(&self) -> &[(String, VdfValue)] {
        &self.entries
    }

    /// Appends a field while retaining file order. Duplicate keys are allowed.
    pub fn push(&mut self, key: impl Into<String>, value: VdfValue) {
        self.entries.push((key.into(), value));
    }

    /// Returns the first entry with an exact key match.
    pub fn get(&self, key: &str) -> Option<&VdfValue> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    /// Returns the first entry with an exact key match for in-place updates.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut VdfValue> {
        self.entries
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    /// Returns the first entry whose key matches ASCII case-insensitively.
    pub fn get_ignore_ascii_case(&self, key: &str) -> Option<&VdfValue> {
        self.entries
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    /// Returns the first entry whose key matches ASCII case-insensitively for
    /// in-place updates.
    pub fn get_ignore_ascii_case_mut(&mut self, key: &str) -> Option<&mut VdfValue> {
        self.entries
            .iter_mut()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    pub fn get_object(&self, key: &str) -> Option<&VdfObject> {
        self.get(key)?.as_object()
    }

    pub fn get_object_ignore_ascii_case(&self, key: &str) -> Option<&VdfObject> {
        self.get_ignore_ascii_case(key)?.as_object()
    }

    pub fn get_string(&self, key: &str) -> Option<&str> {
        self.get(key)?.as_string()
    }

    pub fn get_integer(&self, key: &str) -> Option<i32> {
        self.get(key)?.as_integer()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdfDocument {
    pub root_key: String,
    pub root: VdfObject,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfError {
    Empty,
    UnexpectedEof { offset: usize },
    InvalidUtf8 { offset: usize },
    StringTooLong { offset: usize },
    NulInString { offset: usize },
    UnsupportedType { offset: usize, token: u8 },
    DepthLimit { offset: usize },
    EntryLimit { offset: usize },
    TrailingData { offset: usize },
}

impl fmt::Display for VdfError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "the VDF file is empty"),
            Self::UnexpectedEof { offset } => {
                write!(formatter, "unexpected end of VDF data at byte {offset}")
            }
            Self::InvalidUtf8 { offset } => {
                write!(formatter, "invalid UTF-8 in VDF string at byte {offset}")
            }
            Self::StringTooLong { offset } => {
                write!(formatter, "VDF string at byte {offset} is too long")
            }
            Self::NulInString { offset } => {
                write!(formatter, "VDF string at byte {offset} contains a NUL byte")
            }
            Self::UnsupportedType { offset, token } => write!(
                formatter,
                "unsupported VDF value type 0x{token:02x} at byte {offset}"
            ),
            Self::DepthLimit { offset } => {
                write!(formatter, "VDF nesting is too deep at byte {offset}")
            }
            Self::EntryLimit { offset } => {
                write!(
                    formatter,
                    "VDF object has too many entries at byte {offset}"
                )
            }
            Self::TrailingData { offset } => {
                write!(
                    formatter,
                    "unexpected data after the VDF root at byte {offset}"
                )
            }
        }
    }
}

impl std::error::Error for VdfError {}

/// Parses a complete binary KeyValues document, such as `shortcuts.vdf`.
pub fn parse_document(bytes: &[u8]) -> Result<VdfDocument, VdfError> {
    if bytes.is_empty() {
        return Err(VdfError::Empty);
    }

    let mut parser = Parser { bytes, position: 0 };
    let token = parser.read_u8()?;
    if token != OBJECT_BEGIN {
        return Err(VdfError::UnsupportedType { offset: 0, token });
    }

    let root_key = parser.read_cstring()?;
    let root = parser.parse_object_body(1)?;
    parser.skip_end_padding()?;

    Ok(VdfDocument { root_key, root })
}

/// Serialises a complete binary KeyValues document. Existing field order and
/// duplicate keys are preserved. One extra end marker is appended after the
/// root, matching the padding observed in Steam-generated shortcut files.
pub fn serialize_document(document: &VdfDocument) -> Result<Vec<u8>, VdfError> {
    let mut bytes = Vec::new();
    bytes.push(OBJECT_BEGIN);
    write_cstring(&mut bytes, &document.root_key)?;
    write_object_body(&mut bytes, &document.root, 1)?;
    bytes.push(OBJECT_END);
    bytes.push(OBJECT_END);
    Ok(bytes)
}

fn write_object_body(
    bytes: &mut Vec<u8>,
    object: &VdfObject,
    depth: usize,
) -> Result<(), VdfError> {
    if depth > MAX_DEPTH {
        return Err(VdfError::DepthLimit {
            offset: bytes.len(),
        });
    }
    if object.entries.len() > MAX_ENTRIES {
        return Err(VdfError::EntryLimit {
            offset: bytes.len(),
        });
    }

    for (key, value) in &object.entries {
        match value {
            VdfValue::Object(child) => {
                bytes.push(OBJECT_BEGIN);
                write_cstring(bytes, key)?;
                write_object_body(bytes, child, depth + 1)?;
                bytes.push(OBJECT_END);
            }
            VdfValue::String(text) => {
                bytes.push(STRING);
                write_cstring(bytes, key)?;
                write_cstring(bytes, text)?;
            }
            VdfValue::Integer(number) => {
                bytes.push(INT32);
                write_cstring(bytes, key)?;
                bytes.extend_from_slice(&number.to_le_bytes());
            }
        }
    }
    Ok(())
}

fn write_cstring(bytes: &mut Vec<u8>, value: &str) -> Result<(), VdfError> {
    if value.len() > MAX_STRING_BYTES {
        return Err(VdfError::StringTooLong {
            offset: bytes.len(),
        });
    }
    if value.as_bytes().contains(&0) {
        return Err(VdfError::NulInString {
            offset: bytes.len(),
        });
    }
    bytes.extend_from_slice(value.as_bytes());
    bytes.push(0);
    Ok(())
}

struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Parser<'_> {
    fn parse_object_body(&mut self, depth: usize) -> Result<VdfObject, VdfError> {
        if depth > MAX_DEPTH {
            return Err(VdfError::DepthLimit {
                offset: self.position,
            });
        }

        let mut object = VdfObject::default();

        loop {
            let offset = self.position;
            let Some(token) = self.bytes.get(self.position).copied() else {
                return Err(VdfError::UnexpectedEof { offset });
            };
            self.position += 1;

            if token == OBJECT_END {
                return Ok(object);
            }
            if object.entries.len() >= MAX_ENTRIES {
                return Err(VdfError::EntryLimit { offset });
            }

            let key = self.read_cstring()?;
            let value = match token {
                OBJECT_BEGIN => VdfValue::Object(self.parse_object_body(depth + 1)?),
                STRING => VdfValue::String(self.read_cstring()?),
                INT32 => VdfValue::Integer(self.read_i32()?),
                other => {
                    return Err(VdfError::UnsupportedType {
                        offset,
                        token: other,
                    });
                }
            };
            object.entries.push((key, value));
        }
    }

    fn skip_end_padding(&mut self) -> Result<(), VdfError> {
        while let Some(byte) = self.bytes.get(self.position).copied() {
            if byte != OBJECT_END {
                return Err(VdfError::TrailingData {
                    offset: self.position,
                });
            }
            self.position += 1;
        }
        Ok(())
    }

    fn read_u8(&mut self) -> Result<u8, VdfError> {
        let offset = self.position;
        let value = self
            .bytes
            .get(self.position)
            .copied()
            .ok_or(VdfError::UnexpectedEof { offset })?;
        self.position += 1;
        Ok(value)
    }

    fn read_cstring(&mut self) -> Result<String, VdfError> {
        let start = self.position;
        let relative_end = self.bytes[start..]
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(VdfError::UnexpectedEof { offset: start })?;
        let end = start + relative_end;

        if end - start > MAX_STRING_BYTES {
            return Err(VdfError::StringTooLong { offset: start });
        }

        let value = std::str::from_utf8(&self.bytes[start..end])
            .map_err(|_| VdfError::InvalidUtf8 { offset: start })?
            .to_owned();
        self.position = end + 1;
        Ok(value)
    }

    fn read_i32(&mut self) -> Result<i32, VdfError> {
        let start = self.position;
        let end = start + 4;
        let bytes = self
            .bytes
            .get(start..end)
            .ok_or(VdfError::UnexpectedEof { offset: start })?;
        let value = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        self.position = end;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/steam/shortcuts.vdf");

    #[test]
    fn parses_the_sanitised_fixture() {
        let document = parse_document(FIXTURE).expect("fixture should parse");

        assert_eq!(document.root_key, "shortcuts");
        assert_eq!(document.root.entries().len(), 3);
        assert_eq!(
            document
                .root
                .get_object("0")
                .and_then(|shortcut| shortcut.get_string("AppName")),
            Some("Synthetic Linux Game")
        );
    }

    #[test]
    fn serialises_the_fixture_byte_for_byte() {
        let document = parse_document(FIXTURE).expect("fixture should parse");
        assert_eq!(serialize_document(&document).expect("serialize"), FIXTURE);
    }

    #[test]
    fn round_trips_duplicate_keys_and_unknown_fields() {
        let bytes = b"\x00root\x00\x00object\x00\x01key\x00one\x00\x01key\x00two\x00\x08\x08\x08";
        let document = parse_document(bytes).expect("duplicates should parse");
        assert_eq!(serialize_document(&document).expect("serialize"), bytes);
    }

    #[test]
    fn rejects_nul_bytes_when_serialising() {
        let mut document = VdfDocument {
            root_key: "root".to_owned(),
            root: VdfObject::default(),
        };
        document
            .root
            .push("key", VdfValue::String("bad\0value".to_owned()));

        assert!(matches!(
            serialize_document(&document),
            Err(VdfError::NulInString { .. })
        ));
    }

    #[test]
    fn preserves_unknown_fields_and_duplicate_keys() {
        let document = parse_document(FIXTURE).expect("fixture should parse");
        let shortcut = document.root.get_object("0").expect("first shortcut");

        assert_eq!(
            shortcut.get_string("DeckLinkFixtureUnknown"),
            Some("preserve me")
        );
        assert!(
            shortcut
                .entries()
                .iter()
                .any(|(key, _)| key == "DeckLinkFixtureUnknown")
        );

        let duplicate =
            b"\x00root\x00\x00object\x00\x01key\x00one\x00\x01key\x00two\x00\x08\x08\x08";
        let document = parse_document(duplicate).expect("duplicates should parse");
        let object = document.root.get_object("object").expect("nested object");
        assert_eq!(object.entries().len(), 2);
        assert_eq!(object.get_string("key"), Some("one"));
    }

    #[test]
    fn rejects_malformed_input_without_panicking() {
        assert_eq!(parse_document(b""), Err(VdfError::Empty));
        assert_eq!(
            parse_document(b"\x00shortcuts\x00"),
            Err(VdfError::UnexpectedEof { offset: 11 })
        );
        assert_eq!(
            parse_document(b"\x00\xff\x00"),
            Err(VdfError::InvalidUtf8 { offset: 1 })
        );
        assert_eq!(
            parse_document(b"\x00shortcuts\x00\x07key\x00"),
            Err(VdfError::UnsupportedType {
                offset: 11,
                token: 0x07
            })
        );
        assert_eq!(
            parse_document(b"\x00shortcuts\x00\x02appid\x00\x01"),
            Err(VdfError::UnexpectedEof { offset: 18 })
        );
    }

    #[test]
    fn rejects_data_after_the_root() {
        let mut bytes = FIXTURE.to_vec();
        bytes.push(b'x');

        assert_eq!(
            parse_document(&bytes),
            Err(VdfError::TrailingData {
                offset: bytes.len() - 1
            })
        );
    }

    #[test]
    fn stops_at_the_depth_limit() {
        let mut bytes = b"\x00root\x00".to_vec();
        for index in 0..=MAX_DEPTH {
            bytes.push(OBJECT_BEGIN);
            bytes.extend_from_slice(format!("level{index}").as_bytes());
            bytes.push(0);
        }
        bytes.extend(std::iter::repeat_n(OBJECT_END, MAX_DEPTH + 2));

        assert!(matches!(
            parse_document(&bytes),
            Err(VdfError::DepthLimit { .. })
        ));
    }
}
