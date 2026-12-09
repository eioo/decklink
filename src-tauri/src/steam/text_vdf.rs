//! Bounded read-only parser for Steam's text KeyValues files.
//!
//! DeckLink only needs account labels from `loginusers.vdf` in M1, so this
//! parser implements the text grammar without any mutation or serialisation.
//! It rejects oversized input rather than guessing at truncation.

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

/// Parses a complete text KeyValues document into its top-level entries.
pub fn parse_document(text: &str) -> Result<TextVdfObject, TextVdfError> {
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

struct Parser<'a> {
    text: &'a str,
    position: usize,
}

impl Parser<'_> {
    fn parse_entries(&mut self, depth: usize, braced: bool) -> Result<TextVdfObject, TextVdfError> {
        if depth > MAX_DEPTH {
            return Err(TextVdfError::DepthLimit {
                offset: self.position,
            });
        }

        if braced {
            self.skip_trivia();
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

        let mut object = TextVdfObject::default();

        loop {
            self.skip_trivia();
            match self.peek_char() {
                None if braced => return Err(TextVdfError::UnexpectedEof),
                None => return Ok(object),
                Some('}') if braced => {
                    self.bump_char();
                    return Ok(object);
                }
                Some('}') => {
                    return Err(TextVdfError::UnexpectedCharacter {
                        offset: self.position,
                        character: '}',
                    });
                }
                Some(_) => {}
            }

            if object.entries.len() >= MAX_ENTRIES {
                return Err(TextVdfError::EntryLimit {
                    offset: self.position,
                });
            }

            let key = self.parse_token()?;
            self.skip_trivia();
            let value = match self.peek_char() {
                Some('{') => TextVdfValue::Object(self.parse_entries(depth + 1, true)?),
                Some(_) => TextVdfValue::String(self.parse_token()?),
                None => return Err(TextVdfError::UnexpectedEof),
            };

            object.entries.push((key, value));
        }
    }

    fn parse_token(&mut self) -> Result<String, TextVdfError> {
        self.skip_trivia();
        let offset = self.position;

        match self.peek_char() {
            None => Err(TextVdfError::UnexpectedEof),
            Some('"') => self.parse_quoted_string(),
            Some(character @ ('{' | '}')) => {
                Err(TextVdfError::UnexpectedCharacter { offset, character })
            }
            Some(_) => self.parse_unquoted_token(),
        }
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
