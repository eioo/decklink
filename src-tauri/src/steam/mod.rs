//! Steam integration primitives.
//!
//! M0 only contains a read-only binary KeyValues parser and the shortcut
//! AppID convention. No module in this crate writes to Steam userdata yet.

pub mod app_id;
pub mod binary_vdf;
pub mod compatibility;
pub mod files;
pub mod login_users;
pub mod shortcuts;
pub mod targets;
pub mod text_vdf;
