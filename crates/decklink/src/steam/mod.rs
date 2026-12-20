//! Steam integration primitives.
//!
//! The offline modules read Steam userdata without writing. The `live` module
//! talks to a running Steam client through its local CEF debugger, with
//! validated read operations and explicit-confirmation writes that verify by
//! reading the result back.

pub mod app_id;
pub mod artwork_image;
pub mod binary_vdf;
pub mod compat_config;
pub mod compatibility;
pub mod files;
pub mod identity;
pub mod lifecycle;
pub mod live;
pub mod login_users;
pub mod offline_artwork;
pub mod offline_import;
pub mod shortcut_document;
pub mod shortcuts;
pub mod targets;
pub mod text_vdf;
