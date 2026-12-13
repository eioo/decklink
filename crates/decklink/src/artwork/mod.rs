//! Optional SteamGridDB artwork discovery.
//!
//! Networking and URL validation live in Rust. The webview receives only
//! validated metadata and never the API key. No Steam artwork is written in
//! this build.

pub mod client;
pub mod cover_cache;
pub mod credentials;
pub mod model;
pub mod steam_store;

pub use client::{ArtworkError, SteamGridDbClient};
pub use model::{
    ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider, CandidateArtwork,
};
pub use steam_store::{
    OfficialArtworkClient, SteamStoreClient, SteamStoreMatch, StoreError, official_artwork,
};
