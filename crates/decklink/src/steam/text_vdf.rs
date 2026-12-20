//! Bounded parser for Steam's text KeyValues files.
//!
//! The parser reads account labels from `loginusers.vdf` and compatibility
//! mappings from `config.vdf`. A span-preserving variant lets targeted edits
//! rewrite one value while leaving comments, formatting and unrelated entries
//! intact. It rejects oversized input rather than guessing at truncation.

use std::fmt;

const MAX_DEPTH: usize = 16;
const MAX_ENTRIES: usize = 100_000;
const MAX_TOKEN_BYTES: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextVdfValue {
    String(String),
    Object(TextVdfObject),
}

impl TextVdfValue {
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            Self::Object(_) => None,
        }
    }

    pub fn as_object(&self) -> Option<&TextVdfObject> {
        match self {
            Self::Object(value) => Some(value),
            Self::String(_) => None,
        }
    }
}

/// KeyValues entries in file order. Duplicate keys are preserved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextVdfObject {
    entries: Vec<(String, TextVdfValue)>,
}

impl TextVdfObject {
    pub fn entries(&self) -> &[(String, TextVdfValue)] {
        &self.entries
    }

    pub fn get_ignore_ascii_case(&self, key: &str) -> Option<&TextVdfValue> {
        self.entries
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    pub fn get_object_ignore_ascii_case(&self, key: &str) -> Option<&TextVdfObject> {
        self.get_ignore_ascii_case(key)?.as_object()
    }

    pub fn get_string_ignore_ascii_case(&self, key: &str) -> Option<&str> {
        self.get_ignore_ascii_case(key)?.as_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextVdfError {
    UnexpectedEof,
    UnterminatedString { offset: usize },
    UnexpectedCharacter { offset: usize, character: char },
    DepthLimit { offset: usize },
    EntryLimit { offset: usize },
    TokenTooLong { offset: usize },
}

impl fmt::Display for TextVdfError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => write!(formatter, "unexpected end of text VDF data"),
            Self::UnterminatedString { offset } => {
                write!(formatter, "unterminated string at byte {offset}")
            }
            Self::UnexpectedCharacter { offset, character } => {
                write!(
                    formatter,
                    "unexpected character {character:?} at byte {offset}"
                )
            }
            Self::DepthLimit { offset } => {
                write!(formatter, "text VDF nesting is too deep at byte {offset}")
            }
            Self::EntryLimit { offset } => {
                write!(
                    formatter,
                    "text VDF object has too many entries at byte {offset}"
                )
            }
            Self::TokenTooLong { offset } => {
                write!(formatter, "text VDF token at byte {offset} is too long")
            }
        }
    }
}

impl std::error::Error for TextVdfError {}

/// A parsed value with the byte span it occupied in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextVdfSpanValue {
    String {
        value: String,
        start: usize,
        end: usize,
    },
    Object(TextVdfSpanObject),
}

/// One key/value entry with byte spans in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextVdfSpanEntry {
    pub key: String,
    pub key_start: usize,
    pub key_end: usize,
    pub value: TextVdfSpanValue,
}

/// An object with byte spans, including the positions of its braces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextVdfSpanObject {
    pub start: usize,
    pub end: usize,
    pub entries: Vec<TextVdfSpanEntry>,
}

impl TextVdfSpanObject {
    pub fn get_entry_ignore_ascii_case(&self, key: &str) -> Option<&TextVdfSpanEntry> {
        self.entries
            .iter()
            .find(|entry| entry.key.eq_ignore_ascii_case(key))
    }

    pub fn get_object_ignore_ascii_case(&self, key: &str) -> Option<&TextVdfSpanObject> {
        match &self.get_entry_ignore_ascii_case(key)?.value {
            TextVdfSpanValue::Object(object) => Some(object),
            TextVdfSpanValue::String { .. } => None,
        }
    }
}

/// Parses a complete text KeyValues document into its top-level entries.
pub fn parse_document(text: &str) -> Result<TextVdfObject, TextVdfError> {
    Ok(to_object(parse_document_spans(text)?))
}

/// Parses a document while retaining byte spans for targeted edits.
pub fn parse_document_spans(text: &str) -> Result<TextVdfSpanObject, TextVdfError> {
    let mut parser = Parser { text, position: 0 };

    if parser.peek_char() == Some('\u{feff}') {
        parser.bump_char();
    }

    let root = parser.parse_entries(0, false)?;
    parser.skip_trivia();
    if let Some(character) = parser.peek_char() {
        return Err(TextVdfError::UnexpectedCharacter {
            offset: parser.position,
            character,
        });
    }

    Ok(root)
}

fn to_object(span: TextVdfSpanObject) -> TextVdfObject {
    let mut object = TextVdfObject::default();
    for entry in span.entries {
        let value = match entry.value {
            TextVdfSpanValue::String { value, .. } => TextVdfValue::String(value),
            TextVdfSpanValue::Object(child) => TextVdfValue::Object(to_object(child)),
        };
        object.entries.push((entry.key, value));
    }
    object
}

struct Parser<'a> {
    text: &'a str,
    position: usize,
}

impl Parser<'_> {
    fn parse_entries(
        &mut self,
        depth: usize,
        braced: bool,
    ) -> Result<TextVdfSpanObject, TextVdfError> {
        if depth > MAX_DEPTH {
            return Err(TextVdfError::DepthLimit {
                offset: self.position,
            });
        }

        let mut start = 0;
        if braced {
            self.skip_trivia();
            start = self.position;
            match self.peek_char() {
                Some('{') => self.bump_char(),
                Some(character) => {
                    return Err(TextVdfError::UnexpectedCharacter {
                        offset: self.position,
                        character,
                    });
                }
                None => return Err(TextVdfError::UnexpectedEof),
            }
        } else {
            self.skip_trivia();
        }

        let mut entries = Vec::new();

        loop {
            self.skip_trivia();
            match self.peek_char() {
                None if braced => return Err(TextVdfError::UnexpectedEof),
                None => {
                    return Ok(TextVdfSpanObject {
                        start,
                        end: self.text.len(),
                        entries,
                    });
                }
                Some('}') if braced => {
                    let end = self.position + '}'.len_utf8();
                    self.bump_char();
                    return Ok(TextVdfSpanObject {
                        start,
                        end,
                        entries,
                    });
                }
                Some('}') => {
                    return Err(TextVdfError::UnexpectedCharacter {
                        offset: self.position,
                        character: '}',
                    });
                }
                Some(_) => {}
            }

            if entries.len() >= MAX_ENTRIES {
                return Err(TextVdfError::EntryLimit {
                    offset: self.position,
                });
            }

            let (key, key_start, key_end) = self.parse_token_with_span()?;
            self.skip_trivia();
            let value = match self.peek_char() {
                Some('{') => TextVdfSpanValue::Object(self.parse_entries(depth + 1, true)?),
                Some(_) => {
                    let (value, start, end) = self.parse_token_with_span()?;
                    TextVdfSpanValue::String { value, start, end }
                }
                None => return Err(TextVdfError::UnexpectedEof),
            };

            entries.push(TextVdfSpanEntry {
                key,
                key_start,
                key_end,
                value,
            });
        }
    }

    fn parse_token_with_span(&mut self) -> Result<(String, usize, usize), TextVdfError> {
        self.skip_trivia();
        let start = self.position;

        let value = match self.peek_char() {
            None => return Err(TextVdfError::UnexpectedEof),
            Some('"') => self.parse_quoted_string()?,
            Some(character @ ('{' | '}')) => {
                return Err(TextVdfError::UnexpectedCharacter {
                    offset: start,
                    character,
                });
            }
            Some(_) => self.parse_unquoted_token()?,
        };
        Ok((value, start, self.position))
    }

    fn parse_quoted_string(&mut self) -> Result<String, TextVdfError> {
        let start = self.position;
        self.bump_char();
        let mut value = String::new();

        loop {
            let Some(character) = self.peek_char() else {
                return Err(TextVdfError::UnterminatedString { offset: start });
            };
            self.bump_char();

            match character {
                '"' => return Ok(value),
                '\\' => {
                    let Some(escaped) = self.peek_char() else {
                        return Err(TextVdfError::UnterminatedString { offset: start });
                    };
                    self.bump_char();
                    value.push(match escaped {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        other => other,
                    });
                }
                other => value.push(other),
            }

            if value.len() > MAX_TOKEN_BYTES {
                return Err(TextVdfError::TokenTooLong { offset: start });
            }
        }
    }

    fn parse_unquoted_token(&mut self) -> Result<String, TextVdfError> {
        let start = self.position;
        let mut value = String::new();

        while let Some(character) = self.peek_char() {
            if character.is_whitespace() || matches!(character, '{' | '}' | '"') {
                break;
            }
            self.bump_char();
            value.push(character);
            if value.len() > MAX_TOKEN_BYTES {
                return Err(TextVdfError::TokenTooLong { offset: start });
            }
        }

        if value.is_empty() {
            let character = self.peek_char().unwrap_or('\0');
            return Err(TextVdfError::UnexpectedCharacter {
                offset: start,
                character,
            });
        }

        Ok(value)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek_char() {
                Some(character) if character.is_whitespace() => self.bump_char(),
                Some('/') if self.peek_next_char() == Some('/') => {
                    while let Some(character) = self.peek_char() {
                        self.bump_char();
                        if character == '\n' {
                            break;
                        }
                    }
                }
                _ => return,
            }
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.text[self.position..].chars().next()
    }

    fn peek_next_char(&self) -> Option<char> {
        let mut characters = self.text[self.position..].chars();
        characters.next();
        characters.next()
    }

    fn bump_char(&mut self) {
        if let Some(character) = self.peek_char() {
            self.position += character.len_utf8();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOGIN_USERS: &str = include_str!("../../tests/fixtures/steam/loginusers.vdf");

    #[test]
    fn parses_loginusers_fixture() {
        let root = parse_document(LOGIN_USERS).expect("fixture should parse");
        let users = root
            .get_object_ignore_ascii_case("users")
            .expect("users object");

        assert_eq!(users.entries().len(), 2);
        let first = users
            .get_object_ignore_ascii_case("76561197960265729")
            .expect("first user");
        assert_eq!(
            first.get_string_ignore_ascii_case("PersonaName"),
            Some("Fixture Player")
        );
    }

    #[test]
    fn handles_comments_escaped_strings_and_unquoted_values() {
        let root = parse_document(
            r#"
            // leading comment
            "key" "line\nwith \"quotes\""
            unquoted value
            "nested"
            {
                "escaped\\path" "ok"
            }
            "#,
        )
        .expect("document should parse");

        assert_eq!(
            root.get_string_ignore_ascii_case("key"),
            Some("line\nwith \"quotes\"")
        );
        assert_eq!(root.get_string_ignore_ascii_case("unquoted"), Some("value"));
        let nested = root
            .get_object_ignore_ascii_case("nested")
            .expect("nested object");
        assert_eq!(
            nested.get_string_ignore_ascii_case("escaped\\path"),
            Some("ok")
        );
    }

    #[test]
    fn rejects_malformed_text_without_panicking() {
        assert_eq!(parse_document("\"key\""), Err(TextVdfError::UnexpectedEof));
        assert_eq!(
            parse_document("\"unterminated"),
            Err(TextVdfError::UnterminatedString { offset: 0 })
        );
        assert_eq!(
            parse_document("\"key\" }"),
            Err(TextVdfError::UnexpectedCharacter {
                offset: 6,
                character: '}'
            })
        );
        assert!(matches!(
            parse_document("\"nested\" { \"key\" \"value\""),
            Err(TextVdfError::UnexpectedEof)
        ));
    }
}
