//! Versioned persistence for local artwork choices.
//!
//! This document never contains a SteamGridDB API key and is not written into
//! Steam's userdata. Steam artwork writes are not implemented yet.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::artwork::model::CandidateArtwork;

use super::atomic::write_atomic;

pub const ARTWORK_SELECTIONS_VERSION: u32 = 1;
pub const ARTWORK_SELECTIONS_FILE_NAME: &str = "artwork-selections.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtworkSelectionDocument {
    version: u32,
    artwork: Vec<CandidateArtwork>,
}

#[derive(Debug)]
pub enum ArtworkSelectionError {
    Message(String),
}

impl fmt::Display for ArtworkSelectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for ArtworkSelectionError {}

pub fn load_candidate_artwork(path: &Path) -> Result<Vec<CandidateArtwork>, ArtworkSelectionError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ArtworkSelectionError::Message(format!(
                "Could not read artwork selections at {}: {error}",
                path.display()
            )));
        }
    };

    let document: ArtworkSelectionDocument = serde_json::from_slice(&bytes).map_err(|error| {
        ArtworkSelectionError::Message(format!(
            "Could not parse artwork selections at {}: {error}",
            path.display()
        ))
    })?;

    if document.version != ARTWORK_SELECTIONS_VERSION {
        return Err(ArtworkSelectionError::Message(format!(
            "Artwork selections at {} use unsupported version {}.",
            path.display(),
            document.version
        )));
    }

    let mut artwork = document.artwork;
    artwork.sort_by(|left, right| left.candidate_id.cmp(&right.candidate_id));
    Ok(artwork)
}

pub fn save_candidate_artwork(
    path: &Path,
    artwork: &[CandidateArtwork],
) -> Result<(), ArtworkSelectionError> {
    let document = ArtworkSelectionDocument {
        version: ARTWORK_SELECTIONS_VERSION,
        artwork: artwork.to_vec(),
    };
    let json = serde_json::to_vec_pretty(&document).map_err(|error| {
        ArtworkSelectionError::Message(format!("Could not encode artwork selections: {error}"))
    })?;

    write_atomic(path, &json).map_err(|error| {
        ArtworkSelectionError::Message(format!(
            "Could not save artwork selections at {}: {error}",
            path.display()
        ))
    })
}

pub fn upsert_candidate_artwork(artwork: &mut Vec<CandidateArtwork>, value: CandidateArtwork) {
    if let Some(existing) = artwork
        .iter_mut()
        .find(|candidate| candidate.candidate_id == value.candidate_id)
    {
        *existing = value;
    } else {
        artwork.push(value);
    }
    artwork.sort_by(|left, right| left.candidate_id.cmp(&right.candidate_id));
}

pub fn remove_candidate_artwork(artwork: &mut Vec<CandidateArtwork>, candidate_id: &str) -> bool {
    let original_len = artwork.len();
    artwork.retain(|candidate| candidate.candidate_id != candidate_id);
    artwork.len() != original_len
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::model::{
        ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider,
    };
    use tempfile::TempDir;

    fn artwork(candidate_id: &str) -> CandidateArtwork {
        CandidateArtwork {
            candidate_id: candidate_id.to_owned(),
            provider: ArtworkProvider::SteamGridDb,
            game: ArtworkGame {
                id: 42,
                name: "Aster".to_owned(),
                release_date: Some(1_600_000_000),
                types: vec!["steam".to_owned()],
                verified: true,
            },
            choices: vec![ArtworkChoice {
                category: ArtworkCategory::Portrait,
                asset: ArtworkAsset {
                    id: 7,
                    score: 10,
                    style: "alternate".to_owned(),
                    width: 600,
                    height: 900,
                    mime: "image/png".to_owned(),
                    url: "https://cdn2.steamgriddb.com/grid/example.png".to_owned(),
                    thumb_url: "https://cdn2.steamgriddb.com/thumb/example.png".to_owned(),
                    author: Some("Tester".to_owned()),
                },
            }],
        }
    }

    #[test]
    fn a_missing_document_is_an_empty_valid_state() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(ARTWORK_SELECTIONS_FILE_NAME);

        assert!(load_candidate_artwork(&path).expect("load").is_empty());
    }

    #[test]
    fn round_trips_and_upserts_artwork() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(ARTWORK_SELECTIONS_FILE_NAME);
        let mut values = vec![artwork("/b"), artwork("/a")];

        save_candidate_artwork(&path, &values).expect("save");
        let loaded = load_candidate_artwork(&path).expect("load");
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].candidate_id, "/a");
        assert_eq!(loaded[0].choices[0].category, ArtworkCategory::Portrait);

        upsert_candidate_artwork(&mut values, artwork("/a"));
        assert_eq!(values.len(), 2);

        assert!(remove_candidate_artwork(&mut values, "/a"));
        assert!(!remove_candidate_artwork(&mut values, "/a"));
    }

    #[test]
    fn rejects_corrupt_and_unsupported_documents() {
        let directory = TempDir::new().expect("temp directory");
        let path = directory.path().join(ARTWORK_SELECTIONS_FILE_NAME);

        fs::write(&path, b"not json").expect("corrupt document");
        assert!(load_candidate_artwork(&path).is_err());

        fs::write(&path, br#"{"version": 99, "artwork": []}"#).expect("unsupported version");
        assert!(matches!(
            load_candidate_artwork(&path),
            Err(ArtworkSelectionError::Message(message))
                if message.contains("unsupported version")
        ));
    }
}
