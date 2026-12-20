//! Local game discovery. Read-only by construction.

/// Installation id used for executables selected by hand rather than by a scan.
pub const MANUAL_INSTALLATION_ID: &str = "manual";

pub mod candidate;
pub mod duplicates;
pub mod executable;
pub mod finalize;
pub mod grouping;
pub mod identity;
pub mod installation_edit;
pub mod layout;
pub mod library;
pub mod manual;
pub mod merge;
pub mod metadata;
pub mod model;
pub mod roles;
pub mod scanner;
pub mod steam_validation;
pub mod text;
